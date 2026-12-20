//! .osm XML (API 0.6 / JOSM flavour: `action` attributes, negative ids for new objects).

use crate::*;
use anyhow::{bail, Context, Result};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::fmt::Write as _;

fn for_each_attribute<'a>(element: &'a BytesStart<'a>, mut visit: impl FnMut(&str, std::borrow::Cow<'a, str>)) -> Result<()> {
    for attribute in element.attributes() {
        let attribute = attribute?;
        visit(attribute.key.as_ref(), attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0)?);
    }
    Ok(())
}

/// The primitive whose child elements (`tag`, `nd`, `member`) are being read.
enum OpenPrimitive {
    None,
    Node(u32),
    Way(u32),
    Rel(u32),
}

pub fn read_osm(text: &str) -> Result<DataSet> {
    let mut ds = DataSet::new();
    let mut reader = Reader::from_str(text);
    let mut open_primitive = OpenPrimitive::None;
    // Way node refs are resolved at the end: nodes may come after the ways that use them.
    let mut node_refs_per_way: Vec<Vec<i64>> = Vec::new();
    loop {
        let event = reader
            .read_event()
            .with_context(|| i18n::tr!("XML error at byte {position}", position = reader.buffer_position()))?;
        let (element, is_empty_element) = match &event {
            Event::Start(element) => (element, false),
            Event::Empty(element) => (element, true),
            Event::End(element) => {
                if matches!(element.name().as_ref(), "node" | "way" | "relation") {
                    open_primitive = OpenPrimitive::None;
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        match element.name().as_ref() {
            "osm" => for_each_attribute(element, |key, value| {
                if key == "upload" && (value == "never" || value == "false") {
                    ds.upload_allowed = false;
                }
            })?,
            "bounds" => {
                let (mut min_lat, mut min_lon, mut max_lat, mut max_lon) = (0.0, 0.0, 0.0, 0.0);
                for_each_attribute(element, |key, value| {
                    let degrees = value.parse().unwrap_or(0.0);
                    match key {
                        "minlat" => min_lat = degrees,
                        "minlon" => min_lon = degrees,
                        "maxlat" => max_lat = degrees,
                        "maxlon" => max_lon = degrees,
                        _ => {}
                    }
                })?;
                let (min_corner, max_corner) = (to_merc(min_lat, min_lon), to_merc(max_lat, max_lon));
                ds.bounds.push([min_corner[0], min_corner[1], max_corner[0], max_corner[1]]);
            }
            element_name @ ("node" | "way" | "relation") => {
                let mut meta = Meta { id: 0, version: 0, deleted: false, modified: false };
                let (mut lat, mut lon) = (f64::NAN, f64::NAN);
                let mut visible = true;
                for_each_attribute(element, |key, value| match key {
                    "id" => meta.id = value.parse().unwrap_or(0),
                    "version" => meta.version = value.parse().unwrap_or(0),
                    "lat" => lat = value.parse().unwrap_or(f64::NAN),
                    "lon" => lon = value.parse().unwrap_or(f64::NAN),
                    "visible" => visible = value != "false",
                    "action" => match &*value {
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
                    bail!(i18n::tr!("{element} without id at byte {position}", element = element_name, position = reader.buffer_position()));
                }
                if !visible {
                    continue; // history leftovers: not editable data
                }
                open_primitive = match element_name {
                    "node" => {
                        if lat.is_nan() || lon.is_nan() {
                            bail!(i18n::tr!("node {id} without coordinates", id = meta.id));
                        }
                        OpenPrimitive::Node(ds.push_node(Node { meta, pos: to_merc(lat, lon), tags: Tags::default() }))
                    }
                    "way" => {
                        node_refs_per_way.push(Vec::new());
                        OpenPrimitive::Way(ds.push_way(Way { meta, nodes: Vec::new(), tags: Tags::default() }))
                    }
                    _ => OpenPrimitive::Rel(ds.push_rel(Relation { meta, members: Vec::new(), tags: Tags::default() })),
                };
                if is_empty_element {
                    open_primitive = OpenPrimitive::None;
                }
            }
            "tag" => {
                let (mut tag_key, mut tag_value) = (None, None);
                for_each_attribute(element, |attribute, value| match attribute {
                    "k" => tag_key = Some(value),
                    "v" => tag_value = Some(value),
                    _ => {}
                })?;
                let (Some(tag_key), Some(tag_value)) = (tag_key, tag_value) else { continue };
                let tag = (ds.strings.intern(&tag_key), ds.strings.intern(&tag_value));
                match open_primitive {
                    OpenPrimitive::Node(i) => ds.nodes[i as usize].tags.0.push(tag),
                    OpenPrimitive::Way(i) => ds.ways[i as usize].tags.0.push(tag),
                    OpenPrimitive::Rel(i) => ds.rels[i as usize].tags.0.push(tag),
                    OpenPrimitive::None => {}
                }
            }
            "nd" => {
                if let OpenPrimitive::Way(_) = open_primitive {
                    for_each_attribute(element, |key, value| {
                        if key == "ref" {
                            node_refs_per_way.last_mut().unwrap().push(value.parse().unwrap_or(0));
                        }
                    })?;
                }
            }
            "member" => {
                if let OpenPrimitive::Rel(i) = open_primitive {
                    let (mut kind, mut id, mut role) = (None, 0i64, String::new());
                    for_each_attribute(element, |key, value| match key {
                        "type" => {
                            kind = match &*value {
                                "node" => Some(Kind::Node),
                                "way" => Some(Kind::Way),
                                "relation" => Some(Kind::Rel),
                                _ => None,
                            }
                        }
                        "ref" => id = value.parse().unwrap_or(0),
                        "role" => role = value.into_owned(),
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
    resolve_refs(&mut ds, node_refs_per_way);
    Ok(ds)
}

/// Gives way `i` the nodes of `node_refs_per_way[i]` (ids), counts the missing ones, then builds the index.
pub(crate) fn resolve_refs(ds: &mut DataSet, node_refs_per_way: Vec<Vec<i64>>) {
    for (way_index, node_ids) in node_refs_per_way.into_iter().enumerate() {
        let mut nodes = Vec::with_capacity(node_ids.len());
        for id in node_ids {
            match ds.node_ids.get(&id) {
                Some(&node) => nodes.push(node),
                None => ds.missing_refs += 1,
            }
        }
        ds.ways[way_index].nodes = nodes;
    }
    // a way missing some of its nodes would be uploaded cut short
    ds.upload_allowed &= ds.missing_refs == 0;
    ds.build_index();
}

fn escape_xml(text: &str) -> std::borrow::Cow<'_, str> {
    quick_xml::escape::escape(text)
}

/// Writes the data set the way JOSM does, so JOSM can open it and upload it.
pub fn write_osm(ds: &DataSet) -> String {
    let mut xml = String::with_capacity(ds.nodes.len() * 120);
    xml.push_str("<?xml version='1.0' encoding='UTF-8'?>\n");
    let _ = writeln!(xml, "<osm version='0.6' generator='rosm'{}>", if ds.upload_allowed { "" } else { " upload='never'" });
    for bounds in &ds.bounds {
        let ((min_lat, min_lon), (max_lat, max_lon)) = (to_latlon([bounds[0], bounds[1]]), to_latlon([bounds[2], bounds[3]]));
        let _ = writeln!(xml, "  <bounds minlat='{min_lat:.7}' minlon='{min_lon:.7}' maxlat='{max_lat:.7}' maxlon='{max_lon:.7}' origin='rosm' />");
    }
    let write_open_tag = |xml: &mut String, kind: &str, meta: &Meta| {
        let _ = write!(xml, "  <{kind} id='{}'", meta.id);
        if meta.deleted {
            xml.push_str(" action='delete'");
        } else if meta.modified {
            xml.push_str(" action='modify'");
        }
        xml.push_str(" visible='true'");
        if meta.id > 0 {
            let _ = write!(xml, " version='{}'", meta.version);
        }
    };
    // created then deleted (never existed), or deletion already uploaded
    let is_skipped = |meta: &Meta| meta.deleted && (meta.id < 0 || !meta.modified);
    let write_tags = |xml: &mut String, tags: &Tags| {
        for &(k, v) in &tags.0 {
            let _ = writeln!(xml, "    <tag k='{}' v='{}' />", escape_xml(ds.strings.str(k)), escape_xml(ds.strings.str(v)));
        }
    };
    for node in ds.nodes.iter().filter(|node| !is_skipped(&node.meta)) {
        write_open_tag(&mut xml, "node", &node.meta);
        let (lat, lon) = to_latlon(node.pos);
        let _ = write!(xml, " lat='{lat:.7}' lon='{lon:.7}'");
        if node.tags.is_empty() {
            xml.push_str(" />\n");
        } else {
            xml.push_str(">\n");
            write_tags(&mut xml, &node.tags);
            xml.push_str("  </node>\n");
        }
    }
    for way in ds.ways.iter().filter(|way| !is_skipped(&way.meta)) {
        write_open_tag(&mut xml, "way", &way.meta);
        xml.push_str(">\n");
        for &node in &way.nodes {
            let _ = writeln!(xml, "    <nd ref='{}' />", ds.nodes[node as usize].meta.id);
        }
        write_tags(&mut xml, &way.tags);
        xml.push_str("  </way>\n");
    }
    for rel in ds.rels.iter().filter(|rel| !is_skipped(&rel.meta)) {
        write_open_tag(&mut xml, "relation", &rel.meta);
        xml.push_str(">\n");
        for member in &rel.members {
            let role = escape_xml(ds.strings.str(member.role));
            let _ = writeln!(xml, "    <member type='{}' ref='{}' role='{}' />", member.kind.name(), member.id, role);
        }
        write_tags(&mut xml, &rel.tags);
        xml.push_str("  </relation>\n");
    }
    xml.push_str("</osm>\n");
    xml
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
            let (before, after) = (to_latlon(a.pos), to_latlon(b.pos));
            assert!((before.0 - after.0).abs() < 1e-7 && (before.1 - after.1).abs() < 1e-7);
            assert_eq!(a.tags.0.len(), b.tags.0.len());
        }
        assert_eq!(write_osm(&again), write_osm(&ds));
    }

    #[test]
    fn actions_and_escaping() {
        let xml = "<osm version='0.6'><node id='-3' action='modify' lat='1' lon='2'><tag k='name' v='a &amp; &apos;b&apos; &lt;c&gt;'/></node>\
                 <node id='5' version='2' action='delete' lat='1' lon='2'/></osm>";
        let ds = read_osm(xml).unwrap();
        assert_eq!(ds.tag(Prim::Node(0), "name"), Some("a & 'b' <c>"));
        assert!(ds.nodes[1].meta.deleted);
        let out = write_osm(&ds);
        assert!(out.contains("action='delete'") && out.contains("version='2'"));
        assert_eq!(read_osm(&out).unwrap().tag(Prim::Node(0), "name"), Some("a & 'b' <c>"));
    }
}
