//! .osm XML (API 0.6 / JOSM flavour: `action` attributes, negative ids for new objects).

use crate::*;
use anyhow::{bail, Context, Result};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::fmt::Write as _;

fn attrs<'a>(e: &'a BytesStart<'a>, mut f: impl FnMut(&str, std::borrow::Cow<'a, str>)) -> Result<()> {
    for a in e.attributes() {
        let a = a?;
        f(a.key.as_ref(), a.normalized_value(quick_xml::XmlVersion::Implicit1_0)?);
    }
    Ok(())
}

enum Cur {
    None,
    Node(u32),
    Way(u32),
    Rel(u32),
}

pub fn read_osm(text: &str) -> Result<DataSet> {
    let mut ds = DataSet::new();
    let mut r = Reader::from_str(text);
    let mut cur = Cur::None;
    // Way node refs are resolved at the end: nodes may come after the ways that use them.
    let mut refs: Vec<Vec<i64>> = Vec::new();
    loop {
        let ev = r.read_event().with_context(|| format!("XML error at byte {}", r.buffer_position()))?;
        let (e, empty) = match &ev {
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::End(e) => {
                if matches!(e.name().as_ref(), "node" | "way" | "relation") {
                    cur = Cur::None;
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        match e.name().as_ref() {
            "osm" => attrs(e, |k, v| {
                if k == "upload" && (v == "never" || v == "false") {
                    ds.upload_allowed = false;
                }
            })?,
            "bounds" => {
                let (mut a, mut b, mut c, mut d) = (0.0, 0.0, 0.0, 0.0);
                attrs(e, |k, v| {
                    let x = v.parse().unwrap_or(0.0);
                    match k {
                        "minlat" => a = x,
                        "minlon" => b = x,
                        "maxlat" => c = x,
                        "maxlon" => d = x,
                        _ => {}
                    }
                })?;
                let (p, q) = (to_merc(a, b), to_merc(c, d));
                ds.bounds.push([p[0], p[1], q[0], q[1]]);
            }
            name @ ("node" | "way" | "relation") => {
                let mut meta = Meta { id: 0, version: 0, deleted: false, modified: false };
                let (mut lat, mut lon) = (f64::NAN, f64::NAN);
                let mut visible = true;
                attrs(e, |k, v| match k {
                    "id" => meta.id = v.parse().unwrap_or(0),
                    "version" => meta.version = v.parse().unwrap_or(0),
                    "lat" => lat = v.parse().unwrap_or(f64::NAN),
                    "lon" => lon = v.parse().unwrap_or(f64::NAN),
                    "visible" => visible = v != "false",
                    "action" => match &*v {
                        "modify" => meta.modified = true,
                        "delete" => {
                            meta.modified = true;
                            meta.deleted = true
                        }
                        _ => {}
                    },
                    _ => {}
                })?;
                if meta.id == 0 {
                    bail!("{} without id at byte {}", name, r.buffer_position());
                }
                if !visible {
                    continue; // history leftovers: not editable data
                }
                cur = match name {
                    "node" => {
                        if lat.is_nan() || lon.is_nan() {
                            bail!("node {} without coordinates", meta.id);
                        }
                        Cur::Node(ds.push_node(Node { meta, pos: to_merc(lat, lon), tags: Tags::default() }))
                    }
                    "way" => {
                        refs.push(Vec::new());
                        Cur::Way(ds.push_way(Way { meta, nodes: Vec::new(), tags: Tags::default() }))
                    }
                    _ => Cur::Rel(ds.push_rel(Relation { meta, members: Vec::new(), tags: Tags::default() })),
                };
                if empty {
                    cur = Cur::None;
                }
            }
            "tag" => {
                let (mut k, mut v) = (None, None);
                attrs(e, |a, x| match a {
                    "k" => k = Some(x),
                    "v" => v = Some(x),
                    _ => {}
                })?;
                let (Some(k), Some(v)) = (k, v) else { continue };
                let t = (ds.strings.intern(&k), ds.strings.intern(&v));
                match cur {
                    Cur::Node(i) => ds.nodes[i as usize].tags.0.push(t),
                    Cur::Way(i) => ds.ways[i as usize].tags.0.push(t),
                    Cur::Rel(i) => ds.rels[i as usize].tags.0.push(t),
                    Cur::None => {}
                }
            }
            "nd" => {
                if let Cur::Way(_) = cur {
                    attrs(e, |k, v| {
                        if k == "ref" {
                            refs.last_mut().unwrap().push(v.parse().unwrap_or(0));
                        }
                    })?;
                }
            }
            "member" => {
                if let Cur::Rel(i) = cur {
                    let (mut kind, mut id, mut role) = (None, 0i64, String::new());
                    attrs(e, |k, v| match k {
                        "type" => {
                            kind = match &*v {
                                "node" => Some(Kind::Node),
                                "way" => Some(Kind::Way),
                                "relation" => Some(Kind::Rel),
                                _ => None,
                            }
                        }
                        "ref" => id = v.parse().unwrap_or(0),
                        "role" => role = v.into_owned(),
                        _ => {}
                    })?;
                    if let Some(kind) = kind {
                        let role = ds.strings.intern(&role);
                        ds.rels[i as usize].members.push(Member { kind, id, role });
                    }
                }
            }
            _ => {}
        }
    }
    resolve_refs(&mut ds, refs);
    Ok(ds)
}

/// Gives way `i` the nodes of `refs[i]` (ids), counts the missing ones, then builds the index.
pub(crate) fn resolve_refs(ds: &mut DataSet, refs: Vec<Vec<i64>>) {
    for (w, ids) in refs.into_iter().enumerate() {
        let mut nodes = Vec::with_capacity(ids.len());
        for id in ids {
            match ds.node_ids.get(&id) {
                Some(&n) => nodes.push(n),
                None => ds.missing_refs += 1,
            }
        }
        ds.ways[w].nodes = nodes;
    }
    // a way missing some of its nodes would be uploaded cut short
    ds.upload_allowed &= ds.missing_refs == 0;
    ds.build_index();
}

fn esc(s: &str) -> std::borrow::Cow<'_, str> {
    quick_xml::escape::escape(s)
}

/// Writes the data set the way JOSM does, so JOSM can open it and upload it.
pub fn write_osm(ds: &DataSet) -> String {
    let mut o = String::with_capacity(ds.nodes.len() * 120);
    o.push_str("<?xml version='1.0' encoding='UTF-8'?>\n");
    let _ = writeln!(o, "<osm version='0.6' generator='rosm'{}>", if ds.upload_allowed { "" } else { " upload='never'" });
    for b in &ds.bounds {
        let ((a, c), (d, e)) = (to_latlon([b[0], b[1]]), to_latlon([b[2], b[3]]));
        let _ = writeln!(o, "  <bounds minlat='{a:.7}' minlon='{c:.7}' maxlat='{d:.7}' maxlon='{e:.7}' origin='rosm' />");
    }
    let head = |o: &mut String, kind: &str, m: &Meta| {
        let _ = write!(o, "  <{kind} id='{}'", m.id);
        if m.deleted {
            o.push_str(" action='delete'");
        } else if m.modified {
            o.push_str(" action='modify'");
        }
        o.push_str(" visible='true'");
        if m.id > 0 {
            let _ = write!(o, " version='{}'", m.version);
        }
    };
    // created then deleted (never existed), or deletion already uploaded
    let skip = |m: &Meta| m.deleted && (m.id < 0 || !m.modified);
    let tags = |o: &mut String, t: &Tags| {
        for &(k, v) in &t.0 {
            let _ = writeln!(o, "    <tag k='{}' v='{}' />", esc(ds.strings.str(k)), esc(ds.strings.str(v)));
        }
    };
    for n in ds.nodes.iter().filter(|n| !skip(&n.meta)) {
        head(&mut o, "node", &n.meta);
        let (lat, lon) = to_latlon(n.pos);
        let _ = write!(o, " lat='{lat:.7}' lon='{lon:.7}'");
        if n.tags.is_empty() {
            o.push_str(" />\n");
        } else {
            o.push_str(">\n");
            tags(&mut o, &n.tags);
            o.push_str("  </node>\n");
        }
    }
    for w in ds.ways.iter().filter(|w| !skip(&w.meta)) {
        head(&mut o, "way", &w.meta);
        o.push_str(">\n");
        for &n in &w.nodes {
            let _ = writeln!(o, "    <nd ref='{}' />", ds.nodes[n as usize].meta.id);
        }
        tags(&mut o, &w.tags);
        o.push_str("  </way>\n");
    }
    for r in ds.rels.iter().filter(|r| !skip(&r.meta)) {
        head(&mut o, "relation", &r.meta);
        o.push_str(">\n");
        for m in &r.members {
            let role = esc(ds.strings.str(m.role));
            let _ = writeln!(o, "    <member type='{}' ref='{}' role='{}' />", m.kind.name(), m.id, role);
        }
        tags(&mut o, &r.tags);
        o.push_str("  </relation>\n");
    }
    o.push_str("</osm>\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_nodes_block_upload() {
        let cut = read_osm("<osm><node id='1' version='1' lat='1' lon='1'/><way id='5' version='1'><nd ref='1'/><nd ref='2'/></way></osm>").unwrap();
        assert_eq!(cut.missing_refs, 1);
        assert!(!cut.upload_allowed);
        assert!(write_osm(&cut).contains("upload='never'"));
        let whole = read_osm("<osm><node id='1' version='1' lat='1' lon='1'/><node id='2' version='1' lat='1' lon='2'/><way id='5' version='1'><nd ref='1'/><nd ref='2'/></way></osm>").unwrap();
        assert!(whole.upload_allowed);
    }

    #[test]
    fn sample_roundtrip() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/sample.osm");
        let text = std::fs::read_to_string(path).unwrap();
        let ds = read_osm(&text).unwrap();
        assert!(ds.nodes.len() > 1000 && ds.ways.len() > 100);
        let again = read_osm(&write_osm(&ds)).unwrap();
        assert_eq!(again.nodes.len(), ds.nodes.len());
        assert_eq!(again.ways.len(), ds.ways.len());
        assert_eq!(again.rels.len(), ds.rels.len());
        for (a, b) in ds.nodes.iter().zip(&again.nodes) {
            let (p, q) = (to_latlon(a.pos), to_latlon(b.pos));
            assert!((p.0 - q.0).abs() < 1e-7 && (p.1 - q.1).abs() < 1e-7);
            assert_eq!(a.tags.0.len(), b.tags.0.len());
        }
        assert_eq!(write_osm(&again), write_osm(&ds));
    }

    #[test]
    fn actions_and_escaping() {
        let x = "<osm version='0.6'><node id='-3' action='modify' lat='1' lon='2'><tag k='name' v='a &amp; &apos;b&apos; &lt;c&gt;'/></node>\
                 <node id='5' version='2' action='delete' lat='1' lon='2'/></osm>";
        let ds = read_osm(x).unwrap();
        assert_eq!(ds.tag(Prim::Node(0), "name"), Some("a & 'b' <c>"));
        assert!(ds.nodes[1].meta.deleted);
        let out = write_osm(&ds);
        assert!(out.contains("action='delete'") && out.contains("version='2'"));
        assert_eq!(read_osm(&out).unwrap().tag(Prim::Node(0), "name"), Some("a & 'b' <c>"));
    }
}
