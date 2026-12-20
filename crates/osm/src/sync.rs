//! Server round trips: merging downloaded data, writing the osmChange to upload, applying the server's
//! answer (new ids and versions).

use crate::*;
use std::fmt::Write as _;

#[derive(Debug, Default, PartialEq)]
pub struct MergeReport {
    pub added: usize,
    pub updated: usize,
    /// Objects the server sent that we modified locally: ours are kept (the upload will tell if it conflicts).
    pub kept_mine: usize,
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Counts {
    pub create: usize,
    pub modify: usize,
    pub delete: usize,
}

impl Counts {
    pub fn total(&self) -> usize {
        self.create + self.modify + self.delete
    }
}

/// One line of the server's diffResult: `new` is None for a deletion.
#[derive(Debug, Clone, PartialEq)]
pub struct DiffEntry {
    pub kind: Kind,
    pub old_id: i64,
    pub new: Option<(i64, u32)>,
}

enum Op {
    Create,
    Modify,
    Delete,
}

fn op(m: &Meta) -> Option<Op> {
    match (m.id < 0, m.deleted, m.modified) {
        (true, false, _) => Some(Op::Create),
        (false, false, true) => Some(Op::Modify),
        (false, true, true) => Some(Op::Delete),
        _ => None,
    }
}

fn esc(s: &str) -> std::borrow::Cow<'_, str> {
    quick_xml::escape::escape(s)
}

impl DataSet {
    /// Adds what the server sent. Objects we changed locally are left alone; the others take the server's
    /// version. `force` replaces that one object even if we changed it (conflict resolved as "theirs").
    pub fn merge(&mut self, other: &DataSet, force: Option<(Kind, i64)>) -> MergeReport {
        let mut rep = MergeReport::default();
        let forced = |k: Kind, id: i64| force == Some((k, id));
        let tags = |s: &mut Strings, t: &Tags| Tags(t.0.iter().map(|&(k, v)| (s.intern(other.strings.str(k)), s.intern(other.strings.str(v)))).collect());
        // shortcut: past a quarter of the layer, one bulk index rebuild beats object-by-object updates (estimate)
        let bulk = (other.nodes.len() + other.ways.len()) * 4 > self.nodes.len() + self.ways.len();
        for n in other.nodes.iter().filter(|n| !n.meta.deleted) {
            let t = tags(&mut self.strings, &n.tags);
            let meta = Meta { modified: false, deleted: false, ..n.meta.clone() };
            let i = match self.node_ids.get(&n.meta.id).copied() {
                Some(i) if self.nodes[i as usize].meta.modified && !forced(Kind::Node, n.meta.id) => {
                    rep.kept_mine += 1;
                    continue;
                }
                Some(i) => {
                    rep.updated += 1;
                    i
                }
                None => {
                    rep.added += 1;
                    // pushed as deleted: `put` then indexes it like an undeleted node
                    self.push_node(Node { meta: Meta { deleted: true, ..meta.clone() }, pos: n.pos, tags: Tags::default() })
                }
            };
            self.merge_put(Prim::Node(i), State::Node(Node { meta, pos: n.pos, tags: t }), bulk);
        }
        for w in other.ways.iter().filter(|w| !w.meta.deleted) {
            let t = tags(&mut self.strings, &w.tags);
            let nodes: Vec<u32> = w.nodes.iter().filter_map(|&n| self.node_ids.get(&other.nodes[n as usize].meta.id).copied()).collect();
            let meta = Meta { modified: false, deleted: false, ..w.meta.clone() };
            let i = match self.way_ids.get(&w.meta.id).copied() {
                Some(i) if self.ways[i as usize].meta.modified && !forced(Kind::Way, w.meta.id) => {
                    rep.kept_mine += 1;
                    continue;
                }
                Some(i) => {
                    rep.updated += 1;
                    i
                }
                None => {
                    rep.added += 1;
                    self.push_way(Way { meta: Meta { deleted: true, ..meta.clone() }, nodes: Vec::new(), tags: Tags::default() })
                }
            };
            self.merge_put(Prim::Way(i), State::Way(Way { meta, nodes, tags: t }), bulk);
        }
        for r in other.rels.iter().filter(|r| !r.meta.deleted) {
            let t = tags(&mut self.strings, &r.tags);
            let members: Vec<Member> = r.members.iter().map(|m| Member { kind: m.kind, id: m.id, role: self.strings.intern(other.strings.str(m.role)) }).collect();
            let meta = Meta { modified: false, deleted: false, ..r.meta.clone() };
            match self.rel_ids.get(&r.meta.id).copied() {
                Some(i) if self.rels[i as usize].meta.modified && !forced(Kind::Rel, r.meta.id) => rep.kept_mine += 1,
                Some(i) => {
                    self.merge_put(Prim::Rel(i), State::Rel(Relation { meta, members, tags: t }), bulk);
                    rep.updated += 1;
                }
                None => {
                    let i = self.push_rel(Relation { meta, members, tags: t });
                    self.dirty.insert(Prim::Rel(i));
                    rep.added += 1;
                }
            }
        }
        self.bounds.extend_from_slice(&other.bounds);
        self.merges += 1;
        if bulk {
            self.build_index();
        } else {
            self.version += 1;
        }
        rep
    }

    /// Writes a downloaded state: through `put` (index, node use and dirty set kept in step), or as is
    /// when `build_index` follows.
    fn merge_put(&mut self, p: Prim, s: State, bulk: bool) {
        if !bulk {
            return self.put(p, s);
        }
        match (p, s) {
            (Prim::Node(i), State::Node(n)) => self.nodes[i as usize] = n,
            (Prim::Way(i), State::Way(w)) => self.ways[i as usize] = w,
            (Prim::Rel(i), State::Rel(r)) => self.rels[i as usize] = r,
            _ => unreachable!("state kind does not match primitive"),
        }
    }

    /// Conflict resolved as "mine": our content, the server's version number (not undoable, like a download).
    pub fn set_version(&mut self, p: Prim, version: u32) {
        match p {
            Prim::Node(i) => self.nodes[i as usize].meta.version = version,
            Prim::Way(i) => self.ways[i as usize].meta.version = version,
            Prim::Rel(i) => self.rels[i as usize].meta.version = version,
        }
        self.version += 1;
    }

    /// Problems the API would reject (or that would break data), checked before any upload.
    pub fn upload_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let long = |s: &str| s.chars().count() > 255;
        let check_tags = |out: &mut Vec<String>, what: String, t: &Tags| {
            for &(k, v) in &t.0 {
                let (k, v) = (self.strings.str(k), self.strings.str(v));
                if k.trim().is_empty() {
                    out.push(format!("{what} : clé de tag vide"));
                } else if long(k) || long(v) {
                    out.push(format!("{what} : tag « {k} » de plus de 255 caractères"));
                }
            }
        };
        for n in self.nodes.iter().filter(|n| op(&n.meta).is_some() && !n.meta.deleted) {
            check_tags(&mut out, format!("nœud {}", n.meta.id), &n.tags);
        }
        for w in self.ways.iter().filter(|w| op(&w.meta).is_some() && !w.meta.deleted) {
            let what = format!("way {}", w.meta.id);
            if w.nodes.len() < 2 {
                out.push(format!("{what} : moins de 2 nœuds"));
            }
            if w.nodes.len() > 2000 {
                out.push(format!("{what} : plus de 2000 nœuds (limite de l'API)"));
            }
            if w.nodes.windows(2).any(|p| p[0] == p[1]) {
                out.push(format!("{what} : un nœud répété deux fois de suite"));
            }
            if let Some(&n) = w.nodes.iter().find(|&&n| self.nodes[n as usize].meta.deleted) {
                out.push(format!("{what} : utilise le nœud supprimé {}", self.nodes[n as usize].meta.id));
            }
            check_tags(&mut out, what, &w.tags);
        }
        for r in self.rels.iter().filter(|r| op(&r.meta).is_some() && !r.meta.deleted) {
            let what = format!("relation {}", r.meta.id);
            for m in &r.members {
                if self.by_id(m.kind, m.id).is_some_and(|p| self.meta(p).deleted) {
                    out.push(format!("{what} : membre {} {} supprimé", m.kind.name(), m.id));
                }
            }
            check_tags(&mut out, what, &r.tags);
        }
        // a deleted object still used by a live way or relation we have
        for (i, n) in self.nodes.iter().enumerate() {
            if n.meta.deleted && n.meta.modified && n.meta.id > 0 && self.node_use(i as u32) > 0 {
                out.push(format!("nœud {} : supprimé mais encore utilisé par une way", n.meta.id));
            }
        }
        out
    }

    /// One line per object an upload would send: "créer nœud -1", "modifier way 12"…
    pub fn change_list(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut add = |kind: &str, m: &Meta| match op(m) {
            Some(Op::Create) => out.push(format!("créer {kind} {}", m.id)),
            Some(Op::Modify) => out.push(format!("modifier {kind} {} (v{})", m.id, m.version)),
            Some(Op::Delete) => out.push(format!("supprimer {kind} {} (v{})", m.id, m.version)),
            None => {}
        };
        self.nodes.iter().for_each(|n| add("nœud", &n.meta));
        self.ways.iter().for_each(|w| add("way", &w.meta));
        self.rels.iter().for_each(|r| add("relation", &r.meta));
        out
    }

    /// What an upload would send.
    pub fn changes(&self) -> Counts {
        let mut c = Counts::default();
        let metas = self.nodes.iter().map(|x| &x.meta).chain(self.ways.iter().map(|x| &x.meta)).chain(self.rels.iter().map(|x| &x.meta));
        for m in metas {
            match op(m) {
                Some(Op::Create) => c.create += 1,
                Some(Op::Modify) => c.modify += 1,
                Some(Op::Delete) => c.delete += 1,
                None => {}
            }
        }
        c
    }

    /// The osmChange document for `changeset`: creations (nodes, ways, relations), modifications, then
    /// deletions in reverse order (relations, ways, nodes) so nothing is deleted while still used.
    pub fn write_osc(&self, changeset: u64) -> String {
        let mut o = String::from("<?xml version='1.0' encoding='UTF-8'?>\n<osmChange version='0.6' generator='rosm'>\n");
        let tags = |o: &mut String, t: &Tags| {
            for &(k, v) in &t.0 {
                let _ = writeln!(o, "    <tag k='{}' v='{}' />", esc(self.strings.str(k)), esc(self.strings.str(v)));
            }
        };
        let head = |o: &mut String, kind: &str, m: &Meta| {
            let _ = write!(o, "  <{kind} id='{}' changeset='{changeset}'", m.id);
            if m.id > 0 {
                let _ = write!(o, " version='{}'", m.version);
            }
        };
        let node = |o: &mut String, n: &Node| {
            head(o, "node", &n.meta);
            let (lat, lon) = to_latlon(n.pos);
            let _ = write!(o, " lat='{lat:.7}' lon='{lon:.7}'");
            if n.tags.is_empty() {
                o.push_str(" />\n");
            } else {
                o.push_str(">\n");
                tags(o, &n.tags);
                o.push_str("  </node>\n");
            }
        };
        let way = |o: &mut String, w: &Way| {
            head(o, "way", &w.meta);
            o.push_str(">\n");
            for &n in &w.nodes {
                let _ = writeln!(o, "    <nd ref='{}' />", self.nodes[n as usize].meta.id);
            }
            tags(o, &w.tags);
            o.push_str("  </way>\n");
        };
        let rel = |o: &mut String, r: &Relation| {
            head(o, "relation", &r.meta);
            o.push_str(">\n");
            for m in &r.members {
                let _ = writeln!(o, "    <member type='{}' ref='{}' role='{}' />", m.kind.name(), m.id, esc(self.strings.str(m.role)));
            }
            tags(o, &r.tags);
            o.push_str("  </relation>\n");
        };
        let is = |m: &Meta, want: &Op| matches!((op(m), want), (Some(Op::Create), Op::Create) | (Some(Op::Modify), Op::Modify) | (Some(Op::Delete), Op::Delete));
        // newest relations have the most negative ids: create the older ones first, they may be members
        let mut new_rels: Vec<&Relation> = self.rels.iter().filter(|r| is(&r.meta, &Op::Create)).collect();
        new_rels.sort_by_key(|r| std::cmp::Reverse(r.meta.id));
        for (section, want) in [("create", Op::Create), ("modify", Op::Modify)] {
            let _ = writeln!(o, " <{section}>");
            self.nodes.iter().filter(|n| is(&n.meta, &want)).for_each(|n| node(&mut o, n));
            self.ways.iter().filter(|w| is(&w.meta, &want)).for_each(|w| way(&mut o, w));
            match want {
                Op::Create => new_rels.iter().for_each(|r| rel(&mut o, r)),
                _ => self.rels.iter().filter(|r| is(&r.meta, &want)).for_each(|r| rel(&mut o, r)),
            }
            let _ = writeln!(o, " </{section}>");
        }
        // deletions without body, as JOSM writes them: id, version and changeset are all the API needs
        o.push_str(" <delete>\n");
        for r in self.rels.iter().filter(|r| is(&r.meta, &Op::Delete)) {
            head(&mut o, "relation", &r.meta);
            o.push_str(" />\n");
        }
        for w in self.ways.iter().filter(|w| is(&w.meta, &Op::Delete)) {
            head(&mut o, "way", &w.meta);
            o.push_str(" />\n");
        }
        for n in self.nodes.iter().filter(|n| is(&n.meta, &Op::Delete)) {
            head(&mut o, "node", &n.meta);
            let (lat, lon) = to_latlon(n.pos);
            let _ = writeln!(o, " lat='{lat:.7}' lon='{lon:.7}' />");
        }
        o.push_str(" </delete>\n</osmChange>\n");
        o
    }

    /// Takes the server's answer to an upload: new ids for created objects, new versions, nothing left
    /// to upload. The undo history is dropped (it refers to the old ids).
    pub fn apply_diff(&mut self, diff: &[DiffEntry]) -> Result<(), String> {
        // check everything first: never apply half an answer
        let sent = self.changes().total();
        if diff.len() != sent {
            return Err(format!("le serveur a répondu pour {} objets, {sent} envoyés", diff.len()));
        }
        for d in diff {
            let p = self.by_id(d.kind, d.old_id).ok_or_else(|| format!("{} {} inconnu", d.kind.name(), d.old_id))?;
            let m = self.meta(p);
            if op(m).is_none() || (d.new.is_none()) != m.deleted {
                return Err(format!("{} {} ne correspond pas à ce qui a été envoyé", d.kind.name(), d.old_id));
            }
        }
        let mut renamed: AHashMap<(Kind, i64), i64> = AHashMap::new();
        for d in diff {
            let p = self.by_id(d.kind, d.old_id).ok_or_else(|| format!("réponse du serveur : {} {} inconnu", d.kind.name(), d.old_id))?;
            let meta = match p {
                Prim::Node(i) => &mut self.nodes[i as usize].meta,
                Prim::Way(i) => &mut self.ways[i as usize].meta,
                Prim::Rel(i) => &mut self.rels[i as usize].meta,
            };
            meta.modified = false;
            if let Some((id, version)) = d.new {
                meta.version = version;
                if id != d.old_id {
                    meta.id = id;
                    let (map, i) = match p {
                        Prim::Node(i) => (&mut self.node_ids, i),
                        Prim::Way(i) => (&mut self.way_ids, i),
                        Prim::Rel(i) => (&mut self.rel_ids, i),
                    };
                    map.remove(&d.old_id);
                    map.insert(id, i);
                    renamed.insert((d.kind, d.old_id), id);
                }
            }
        }
        if !renamed.is_empty() {
            for r in &mut self.rels {
                for m in &mut r.members {
                    if let Some(&id) = renamed.get(&(m.kind, m.id)) {
                        m.id = id;
                    }
                }
            }
        }
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.version += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_and_diff_roundtrip() {
        let mut ds = read_osm("<osm><node id='1' version='2' lat='1' lon='1'/><node id='2' version='1' lat='1' lon='2'/>\
            <way id='10' version='3'><nd ref='1'/><nd ref='2'/></way></osm>").unwrap();
        let role = ds.strings.intern("");
        let mut e = ds.edit();
        let n = e.add_node([300000.0, 100000.0], Tags::default());
        let mut list = e.ds().ways[0].nodes.clone();
        list.push(n);
        e.set_way_nodes(0, list);
        let r = e.add_rel(vec![Member { kind: Kind::Node, id: -1, role }], Tags::default());
        e.commit("edit");
        assert_eq!(ds.changes(), Counts { create: 2, modify: 1, delete: 0 });
        let osc = ds.write_osc(42);
        assert!(osc.contains("<node id='-1' changeset='42'") && osc.contains("<way id='10' changeset='42' version='3'>"), "{osc}");
        assert!(osc.contains("<nd ref='-1' />") && osc.contains("<member type='node' ref='-1'"));
        // deletions carry no body
        let mut del = read_osm("<osm><node id='1' version='2' lat='1' lon='1'/><node id='2' version='1' lat='1' lon='2'/>\
            <way id='10' version='3'><nd ref='1'/><nd ref='2'/><tag k='a' v='b'/></way></osm>").unwrap();
        let mut e = del.edit();
        crate::ops::delete(&mut e, &[Prim::Way(0)]).unwrap();
        e.commit("del");
        let osc = del.write_osc(7);
        assert!(osc.contains("<way id='10' changeset='7' version='3' />") && !osc.contains("<nd ") && !osc.contains("<tag "), "{osc}");
        assert!(osc.contains("<node id='1' changeset='7' version='2' lat="), "{osc}");
        ds.apply_diff(&[
            DiffEntry { kind: Kind::Node, old_id: -1, new: Some((500, 1)) },
            DiffEntry { kind: Kind::Way, old_id: 10, new: Some((10, 4)) },
            DiffEntry { kind: Kind::Rel, old_id: -2, new: Some((77, 1)) },
        ])
        .unwrap();
        assert_eq!(ds.changes(), Counts::default());
        assert_eq!(ds.by_id(Kind::Node, 500), Some(Prim::Node(n)));
        assert_eq!(ds.rels[r as usize].members[0].id, 500);
        assert_eq!(ds.ways[0].meta.version, 4);
        assert!(!ds.can_undo());
    }

    #[test]
    fn diff_must_match_what_was_sent() {
        let mut ds = read_osm("<osm><node id='1' version='1' lat='1' lon='1'/></osm>").unwrap();
        let mut e = ds.edit();
        e.move_node(0, [5.0, 5.0]);
        e.commit("m");
        // wrong count or unknown object: nothing applied
        assert!(ds.apply_diff(&[]).is_err());
        assert!(ds.apply_diff(&[DiffEntry { kind: Kind::Node, old_id: 2, new: Some((2, 2)) }]).is_err());
        assert!(ds.apply_diff(&[DiffEntry { kind: Kind::Node, old_id: 1, new: None }]).is_err());
        assert_eq!(ds.changes().modify, 1);
        ds.apply_diff(&[DiffEntry { kind: Kind::Node, old_id: 1, new: Some((1, 2)) }]).unwrap();
        assert_eq!(ds.changes().total(), 0);
    }

    #[test]
    fn upload_problems_found() {
        let mut ds = read_osm("<osm><node id='1' version='1' lat='1' lon='1'/><node id='2' version='1' lat='1' lon='2'/>\
            <way id='10' version='1'><nd ref='1'/><nd ref='2'/></way></osm>").unwrap();
        assert!(ds.upload_problems().is_empty());
        let mut e = ds.edit();
        e.delete(Prim::Node(0)); // without removing it from the way
        e.set_tag(Prim::Way(0), "name", Some(&"x".repeat(300)));
        e.commit("bad");
        let p = ds.upload_problems();
        assert!(p.iter().any(|x| x.contains("supprimé")) && p.iter().any(|x| x.contains("255")), "{p:?}");
    }

    #[test]
    fn merge_keeps_local_edits() {
        let mut ds = read_osm("<osm><node id='1' version='1' lat='1' lon='1'/><node id='2' version='1' lat='2' lon='2'/></osm>").unwrap();
        let mut e = ds.edit();
        e.set_tag(Prim::Node(0), "name", Some("mine"));
        e.commit("t");
        let server = read_osm("<osm><node id='1' version='2' lat='1' lon='1'><tag k='name' v='theirs'/></node>\
            <node id='2' version='2' lat='3' lon='3'/><node id='3' version='1' lat='4' lon='4'/></osm>").unwrap();
        let rep = ds.merge(&server, None);
        assert_eq!(rep, MergeReport { added: 1, updated: 1, kept_mine: 1 });
        assert_eq!(ds.tag(Prim::Node(0), "name"), Some("mine"));
        assert_eq!(ds.nodes[1].meta.version, 2);
        ds.merge(&server, Some((Kind::Node, 1)));
        assert_eq!(ds.tag(Prim::Node(0), "name"), Some("theirs"));
        assert!(!ds.nodes[0].meta.modified);
    }

    #[test]
    fn small_merge_updates_the_index() {
        // a layer much bigger than the download, so the merge takes the incremental path
        let mut text = String::from("<osm>");
        for i in 1..=40 {
            text += &format!("<node id='{i}' version='1' lat='{}' lon='1'/>", i as f64 * 0.01);
        }
        text += "<way id='100' version='1'><nd ref='1'/><nd ref='2'/></way></osm>";
        let mut ds = read_osm(&text).unwrap();
        let generation = ds.generation;
        let near = |ds: &DataSet, lat: f64, lon: f64| {
            let p = to_merc(lat, lon);
            ds.query([p[0] - 1.0, p[1] - 1.0, p[0] + 1.0, p[1] + 1.0]).collect::<Vec<_>>()
        };
        // node 3 moves, node 41 and way 101 (using it) are new
        let server = read_osm("<osm><node id='3' version='2' lat='5' lon='5'/><node id='41' version='1' lat='6' lon='6'/>\
            <way id='101' version='1'><nd ref='3'/><nd ref='41'/></way></osm>").unwrap();
        ds.merge(&server, None);
        assert_eq!(ds.generation, generation, "no wholesale rebuild");
        let n3 = ds.by_id(Kind::Node, 3).unwrap();
        assert!(near(&ds, 5.0, 5.0).contains(&n3));
        assert!(!near(&ds, 0.03, 1.0).contains(&n3));
        let Prim::Node(n41) = ds.by_id(Kind::Node, 41).unwrap() else { panic!() };
        assert_eq!(ds.node_use(n41), 1);
        let w = ds.by_id(Kind::Way, 101).unwrap();
        assert!(near(&ds, 6.0, 6.0).contains(&w));
        assert_eq!(ds.merges, 1);
    }
}
