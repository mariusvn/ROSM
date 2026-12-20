//! Other files rosm opens: `.osm.pbf`, compressed `.osm` (gzip, bzip2, xz) and GeoJSON.

use crate::*;
use anyhow::{anyhow, bail, Context, Result};
use std::io::{BufReader, Read};
use std::path::Path;

/// Larger `.pbf` files are only read inside an area (a regional extract holds tens of millions of nodes).
pub const PBF_WHOLE_MAX: u64 = 64 << 20;
/// Most decompressed XML read into memory.
const XML_MAX: u64 = 3 << 30;

/// Opens any supported file. `area` (WGS84 `[minlon, minlat, maxlon, maxlat]`) limits what is read from
/// a large `.pbf`; other formats are always read whole.
pub fn read_file(path: &Path, area: Option<[f64; 4]>) -> Result<DataSet> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.ends_with(".pbf") {
        let size = std::fs::metadata(path)?.len();
        let area = match (size > PBF_WHOLE_MAX, area) {
            (false, _) => None,
            (true, Some(a)) => Some(a),
            (true, None) => bail!(
                "fichier de {} Mo, trop gros pour être chargé en entier : zoomez sur la zone voulue (0,25 degré² au plus) puis rouvrez-le, seule la zone affichée sera chargée",
                size >> 20
            ),
        };
        return read_pbf(path, area);
    }
    let file = std::fs::File::open(path)?;
    let mut r: Box<dyn Read> = if name.ends_with(".gz") {
        Box::new(flate2::read::MultiGzDecoder::new(BufReader::new(file)))
    } else if name.ends_with(".bz2") {
        Box::new(bzip2::read::MultiBzDecoder::new(BufReader::new(file)))
    } else if name.ends_with(".xz") {
        let mut out = Vec::new();
        lzma_rs::xz_decompress(&mut BufReader::new(file), &mut out).map_err(|e| anyhow!("xz : {e:?}"))?;
        Box::new(std::io::Cursor::new(out))
    } else {
        Box::new(file)
    };
    let mut text = String::new();
    r.by_ref().take(XML_MAX + 1).read_to_string(&mut text).context("lecture")?;
    if text.len() as u64 > XML_MAX {
        bail!("plus de {} Go une fois décompressé", XML_MAX >> 30);
    }
    if name.ends_with(".geojson") || name.ends_with(".json") || text.trim_start().starts_with('{') {
        return read_geojson(&text);
    }
    read_osm(&text)
}

// ---------------- PBF ----------------

type PTags = Vec<(String, String)>;

fn cat<T>(mut a: Vec<T>, mut b: Vec<T>) -> Vec<T> {
    if a.len() < b.len() {
        std::mem::swap(&mut a, &mut b);
    }
    a.append(&mut b);
    a
}

fn owned<'a>(it: impl Iterator<Item = (&'a str, &'a str)>) -> PTags {
    it.map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// Reads a `.osm.pbf`. With an area: nodes inside it, every way that uses one of them (made complete by a
/// last pass over the nodes), and relations with a member among those. Without: everything.
/// Each pass decodes the file's blocks on all cores.
pub fn read_pbf(path: &Path, area: Option<[f64; 4]>) -> Result<DataSet> {
    use osmpbf::{Element, ElementReader, RelMemberType};
    let inside = |lat: f64, lon: f64| area.is_none_or(|a| lon >= a[0] && lat >= a[1] && lon <= a[2] && lat <= a[3]);
    type PNode = (i64, f64, f64, Option<i32>, PTags);
    let node = |e: &Element, keep: &dyn Fn(i64, f64, f64) -> bool| -> Option<PNode> {
        match e {
            Element::Node(n) if keep(n.id(), n.lat(), n.lon()) => Some((n.id(), n.lat(), n.lon(), n.info().version(), owned(n.tags()))),
            Element::DenseNode(n) if keep(n.id(), n.lat(), n.lon()) => Some((n.id(), n.lat(), n.lon(), n.info().map(|i| i.version()), owned(n.tags()))),
            _ => None,
        }
    };
    // pass 1: nodes
    let nodes: Vec<PNode> = ElementReader::from_path(path)?.par_map_reduce(|e| node(&e, &|_, lat, lon| inside(lat, lon)).into_iter().collect(), Vec::new, cat)?;
    let kept: AHashSet<i64> = if area.is_some() { nodes.iter().map(|n| n.0).collect() } else { AHashSet::new() };
    // pass 2: ways using a kept node, relations (filtered below, once all kept ways are known)
    enum P {
        Way(i64, Option<i32>, Vec<i64>, PTags),
        Rel(i64, Option<i32>, Vec<(Kind, i64, String)>, PTags),
    }
    let others: Vec<P> = ElementReader::from_path(path)?.par_map_reduce(
        |e| match e {
            Element::Way(w) => {
                let refs: Vec<i64> = w.refs().collect();
                if area.is_some() && !refs.iter().any(|id| kept.contains(id)) {
                    return Vec::new();
                }
                vec![P::Way(w.id(), w.info().version(), refs, owned(w.tags()))]
            }
            Element::Relation(r) => {
                let members = r
                    .members()
                    .map(|m| {
                        let kind = match m.member_type {
                            RelMemberType::Node => Kind::Node,
                            RelMemberType::Way => Kind::Way,
                            RelMemberType::Relation => Kind::Rel,
                        };
                        (kind, m.member_id, m.role().unwrap_or("").to_string())
                    })
                    .collect();
                vec![P::Rel(r.id(), r.info().version(), members, owned(r.tags()))]
            }
            _ => Vec::new(),
        },
        Vec::new,
        cat,
    )?;
    // pass 3: nodes of the kept ways that lie outside the area
    let mut wanted: AHashSet<i64> = AHashSet::new();
    if area.is_some() {
        for p in &others {
            if let P::Way(_, _, refs, _) = p {
                wanted.extend(refs.iter().filter(|id| !kept.contains(id)));
            }
        }
    }
    let outside: Vec<PNode> = if wanted.is_empty() { Vec::new() } else { ElementReader::from_path(path)?.par_map_reduce(|e| node(&e, &|id, _, _| wanted.contains(&id)).into_iter().collect(), Vec::new, cat)? };

    let mut ds = DataSet::new();
    let mut no_version = false;
    let mut meta = |id: i64, version: Option<i32>| {
        let version = version.filter(|&v| v > 0).map(|v| v as u32);
        no_version |= version.is_none();
        Meta { id, version: version.unwrap_or(0), deleted: false, modified: false }
    };
    for (id, lat, lon, v, tags) in nodes.into_iter().chain(outside) {
        let tags = ds.intern_pairs(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        ds.push_node(Node { meta: meta(id, v), pos: to_merc(lat, lon), tags });
    }
    let mut refs = Vec::new();
    let mut rels = Vec::new();
    for p in others {
        match p {
            P::Way(id, v, r, tags) => {
                let tags = ds.intern_pairs(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
                ds.push_way(Way { meta: meta(id, v), nodes: Vec::new(), tags });
                refs.push(r);
            }
            P::Rel(id, v, members, tags) => rels.push((id, v, members, tags)),
        }
    }
    for (id, v, members, tags) in rels {
        let known = |(k, id, _): &(Kind, i64, String)| match k {
            Kind::Node => ds.node_ids.contains_key(id),
            Kind::Way => ds.way_ids.contains_key(id),
            Kind::Rel => false,
        };
        if area.is_some() && !members.iter().any(known) {
            continue;
        }
        let members = members.into_iter().map(|(kind, id, role)| Member { kind, id, role: ds.strings.intern(&role) }).collect();
        let tags = ds.intern_pairs(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        ds.push_rel(Relation { meta: meta(id, v), members, tags });
    }
    if let Some(a) = area {
        let (p, q) = (to_merc(a[1], a[0]), to_merc(a[3], a[2]));
        ds.bounds.push([p[0], p[1], q[0], q[1]]);
    }
    // without versions an upload would be refused or overwrite other people's work
    ds.upload_allowed = !no_version;
    crate::xml::resolve_refs(&mut ds, refs);
    Ok(ds)
}

// ---------------- GeoJSON ----------------

/// GeoJSON (RFC 7946, WGS84) as new objects: points → nodes, lines → ways, polygons → closed ways, or
/// multipolygon relations when they have holes or several parts. Properties become tags. The layer is
/// marked "do not upload": imported data goes to OSM only by copying what was checked into an OSM layer.
pub fn read_geojson(text: &str) -> Result<DataSet> {
    use serde_json::Value;
    let v: Value = serde_json::from_str(text).context("JSON")?;
    if let Some(name) = v.pointer("/crs/properties/name").and_then(Value::as_str) {
        if !(name.contains("CRS84") || name.ends_with(":4326") || name.ends_with("::4326")) {
            bail!("projection {name} non prise en charge : seules les coordonnées WGS84 (EPSG:4326) sont lues");
        }
    }
    let mut ds = DataSet::new();
    ds.upload_allowed = false;
    let mut features: Vec<(&Value, Option<&Value>)> = Vec::new();
    collect(&v, None, &mut features)?;
    for (geom, props) in features {
        let tags: Vec<(String, String)> = props
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| match v {
                        Value::Null => None,
                        Value::String(s) => Some((k.clone(), s.clone())),
                        Value::Number(_) | Value::Bool(_) => Some((k.clone(), v.to_string())),
                        _ => Some((k.clone(), v.to_string())),
                    })
                    .filter(|(k, v)| !k.is_empty() && !v.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        geometry(&mut ds, geom, &tags)?;
    }
    if ds.nodes.is_empty() {
        bail!("aucune géométrie trouvée");
    }
    let n = ds.ways.len();
    crate::xml::resolve_refs(&mut ds, vec![]);
    debug_assert_eq!(n, ds.ways.len());
    Ok(ds)
}

fn collect<'a>(v: &'a serde_json::Value, props: Option<&'a serde_json::Value>, out: &mut Vec<(&'a serde_json::Value, Option<&'a serde_json::Value>)>) -> Result<()> {
    match v.get("type").and_then(|t| t.as_str()) {
        Some("FeatureCollection") => {
            for f in v.get("features").and_then(|f| f.as_array()).ok_or_else(|| anyhow!("FeatureCollection sans features"))? {
                collect(f, None, out)?;
            }
        }
        Some("Feature") => {
            if let Some(g) = v.get("geometry").filter(|g| !g.is_null()) {
                collect(g, v.get("properties"), out)?;
            }
        }
        Some("GeometryCollection") => {
            for g in v.get("geometries").and_then(|f| f.as_array()).into_iter().flatten() {
                collect(g, props, out)?;
            }
        }
        Some(_) => out.push((v, props)),
        None => bail!("objet GeoJSON sans type"),
    }
    Ok(())
}

fn point(c: &serde_json::Value) -> Result<[f64; 2]> {
    let a = c.as_array().ok_or_else(|| anyhow!("coordonnée invalide"))?;
    let (lon, lat) = (a.first().and_then(|x| x.as_f64()), a.get(1).and_then(|x| x.as_f64()));
    match (lon, lat) {
        (Some(lon), Some(lat)) if (-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat) => Ok(to_merc(lat, lon)),
        _ => bail!("coordonnée hors WGS84 : {c} (le fichier est peut-être dans une autre projection)"),
    }
}

fn new_meta(ds: &mut DataSet) -> Meta {
    Meta { id: ds.new_id(), version: 0, deleted: false, modified: true }
}

fn add_node(ds: &mut DataSet, pos: [f64; 2], tags: &[(String, String)]) -> u32 {
    let meta = new_meta(ds);
    let tags = ds.intern_pairs(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    ds.push_node(Node { meta, pos, tags })
}

/// A line or ring of nodes; a ring reuses its first node to close.
fn add_way(ds: &mut DataSet, coords: &serde_json::Value, tags: &[(String, String)]) -> Result<u32> {
    let pts = coords.as_array().ok_or_else(|| anyhow!("ligne invalide"))?.iter().map(point).collect::<Result<Vec<_>>>()?;
    if pts.len() < 2 {
        bail!("ligne de moins de 2 points");
    }
    let closed = pts.len() > 3 && pts.first() == pts.last();
    let mut nodes: Vec<u32> = pts[..pts.len() - usize::from(closed)].iter().map(|&p| add_node(ds, p, &[])).collect();
    nodes.dedup_by(|a, b| ds.nodes[*a as usize].pos == ds.nodes[*b as usize].pos);
    if closed {
        nodes.push(nodes[0]);
    }
    let meta = new_meta(ds);
    let tags = ds.intern_pairs(tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let i = ds.push_way(Way { meta, nodes, tags });
    Ok(i)
}

fn geometry(ds: &mut DataSet, g: &serde_json::Value, tags: &[(String, String)]) -> Result<()> {
    let c = g.get("coordinates").ok_or_else(|| anyhow!("géométrie sans coordonnées"))?;
    let arr = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
    match g.get("type").and_then(|t| t.as_str()).unwrap_or("") {
        "Point" => {
            add_node(ds, point(c)?, tags);
        }
        "MultiPoint" => {
            for p in arr(c) {
                add_node(ds, point(&p)?, tags);
            }
        }
        "LineString" => {
            add_way(ds, c, tags)?;
        }
        "MultiLineString" => {
            for l in arr(c) {
                add_way(ds, &l, tags)?;
            }
        }
        "Polygon" if arr(c).len() == 1 => {
            add_way(ds, &arr(c)[0], tags)?;
        }
        t @ ("Polygon" | "MultiPolygon") => {
            let polys = if t == "Polygon" { vec![c.clone()] } else { arr(c) };
            let mut members = Vec::new();
            for poly in polys {
                for (k, ring) in arr(&poly).iter().enumerate() {
                    let w = add_way(ds, ring, &[])?;
                    let role = ds.strings.intern(if k == 0 { "outer" } else { "inner" });
                    members.push(Member { kind: Kind::Way, id: ds.ways[w as usize].meta.id, role });
                }
            }
            let mut all: Vec<(String, String)> = vec![("type".into(), "multipolygon".into())];
            all.extend(tags.iter().filter(|(k, _)| k != "type").cloned());
            let meta = new_meta(ds);
            let tags = ds.intern_pairs(all.iter().map(|(k, v)| (k.as_str(), v.as_str())));
            ds.push_rel(Relation { meta, members, tags });
        }
        other => bail!("géométrie {other} non prise en charge"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geojson_features() {
        let ds = read_geojson(
            r#"{"type":"FeatureCollection","features":[
            {"type":"Feature","properties":{"name":"A","n":3,"x":null},"geometry":{"type":"Point","coordinates":[3.87,43.61]}},
            {"type":"Feature","properties":{"highway":"path"},"geometry":{"type":"LineString","coordinates":[[3.87,43.61],[3.88,43.62]]}},
            {"type":"Feature","properties":{"building":"yes"},"geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,0]]]}},
            {"type":"Feature","properties":{"landuse":"grass"},"geometry":{"type":"Polygon","coordinates":[[[0,0],[4,0],[4,4],[0,4],[0,0]],[[1,1],[2,1],[2,2],[1,1]]]}}
            ]}"#,
        )
        .unwrap();
        assert!(!ds.upload_allowed);
        assert_eq!(ds.ways.len(), 4);
        assert_eq!(ds.rels.len(), 1);
        let p = Prim::Node(0);
        assert_eq!(ds.tag(p, "name"), Some("A"));
        assert_eq!(ds.tag(p, "n"), Some("3"));
        assert_eq!(ds.tag(p, "x"), None);
        // the triangle is a closed way of 3 distinct nodes
        let tri = &ds.ways[1];
        assert!(tri.is_closed() && tri.nodes.len() == 4);
        assert_eq!(ds.tag(Prim::Rel(0), "type"), Some("multipolygon"));
        assert_eq!(ds.tag(Prim::Rel(0), "landuse"), Some("grass"));
        assert!(ds.meta(Prim::Way(0)).id < 0 && ds.meta(Prim::Way(0)).modified);
        assert!(read_geojson(r#"{"type":"Point","coordinates":[700000,6200000]}"#).is_err());
    }
}
