//! OSM data model: compact storage, spatial index, undoable edits.
//!
//! Primitives live in vectors and are addressed by `u32` index; an index never moves, deleted primitives stay
//! (flagged) until the layer is closed. Positions are Web Mercator metres (EPSG:3857).

mod formats;
mod xml;
pub mod ops;
pub mod tools;
pub mod validate;
mod sync;

pub use sync::{Counts, DiffEntry, MergeReport};

pub use formats::{read_file, read_geojson, read_pbf, PBF_WHOLE_MAX};
pub use xml::{read_osm, write_osm};

use ahash::{AHashMap, AHashSet};
use rstar::{primitives::GeomWithData, primitives::Rectangle, RTree, AABB};

pub type Sym = u32;

/// String interner: every key and value is stored once per data set.
#[derive(Default, Clone)]
pub struct Strings {
    list: Vec<Box<str>>,
    map: AHashMap<Box<str>, Sym>,
}

impl Strings {
    pub fn intern(&mut self, s: &str) -> Sym {
        if let Some(&i) = self.map.get(s) {
            return i;
        }
        let i = self.list.len() as Sym;
        self.list.push(s.into());
        self.map.insert(s.into(), i);
        i
    }
    pub fn get(&self, s: &str) -> Option<Sym> {
        self.map.get(s).copied()
    }
    pub fn str(&self, i: Sym) -> &str {
        &self.list[i as usize]
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Tags(pub Vec<(Sym, Sym)>);

impl Tags {
    pub fn get(&self, k: Sym) -> Option<Sym> {
        self.0.iter().find(|t| t.0 == k).map(|t| t.1)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Prim {
    Node(u32),
    Way(u32),
    Rel(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Kind {
    Node,
    Way,
    Rel,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Node => "node",
            Kind::Way => "way",
            Kind::Rel => "relation",
        }
    }
}

impl Prim {
    pub fn kind(self) -> Kind {
        match self {
            Prim::Node(_) => Kind::Node,
            Prim::Way(_) => Kind::Way,
            Prim::Rel(_) => Kind::Rel,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Meta {
    pub id: i64,
    pub version: u32,
    pub deleted: bool,
    pub modified: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub meta: Meta,
    pub pos: [f64; 2],
    pub tags: Tags,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub meta: Meta,
    pub nodes: Vec<u32>,
    pub tags: Tags,
}

impl Way {
    pub fn is_closed(&self) -> bool {
        self.nodes.len() > 2 && self.nodes.first() == self.nodes.last()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub kind: Kind,
    pub id: i64,
    pub role: Sym,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Relation {
    pub meta: Meta,
    pub members: Vec<Member>,
    pub tags: Tags,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Node(Node),
    Way(Way),
    Rel(Relation),
}

impl State {
    fn meta_mut(&mut self) -> &mut Meta {
        match self {
            State::Node(n) => &mut n.meta,
            State::Way(w) => &mut w.meta,
            State::Rel(r) => &mut r.meta,
        }
    }
}

struct Change {
    prim: Prim,
    before: State,
    after: State,
}

pub struct Command {
    pub name: String,
    changes: Vec<Change>,
}

impl Command {
    pub fn len(&self) -> usize {
        self.changes.len()
    }
}

type Entry = GeomWithData<Rectangle<[f64; 2]>, Prim>;

pub const R: f64 = 6378137.0;

pub fn to_merc(lat: f64, lon: f64) -> [f64; 2] {
    let lat = lat.clamp(-85.05112878, 85.05112878);
    [lon.to_radians() * R, ((lat.to_radians() / 2.0) + std::f64::consts::FRAC_PI_4).tan().ln() * R]
}

pub fn to_latlon(p: [f64; 2]) -> (f64, f64) {
    let lon = (p[0] / R).to_degrees();
    let lat = (2.0 * (p[1] / R).exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees();
    (lat, lon)
}

/// Mercator metres per real metre at this position (1/cos(lat)).
pub fn merc_scale(p: [f64; 2]) -> f64 {
    (p[1] / R).sinh().hypot(1.0)
}

#[derive(Default)]
pub struct DataSet {
    pub strings: Strings,
    pub nodes: Vec<Node>,
    pub ways: Vec<Way>,
    pub rels: Vec<Relation>,
    node_ids: AHashMap<i64, u32>,
    way_ids: AHashMap<i64, u32>,
    rel_ids: AHashMap<i64, u32>,
    next_id: i64,
    /// Downloaded areas, Mercator [minx, miny, maxx, maxy].
    pub bounds: Vec<[f64; 4]>,
    index: RTree<Entry>,
    way_env: Vec<Option<[f64; 4]>>,
    /// Number of live ways using each node (junctions have 2+).
    node_use: Vec<u16>,
    dirty: AHashSet<Prim>,
    pub undo_stack: Vec<Command>,
    pub redo_stack: Vec<Command>,
    /// Bumped on every change; lets the UI and autosave notice edits.
    pub version: u64,
    /// Refs to objects missing from the loaded file (their data is not there).
    pub missing_refs: usize,
    /// False when the file asked for upload="never" (or false).
    pub upload_allowed: bool,
    /// Bumped when the data set is rebuilt wholesale (load, big merge): caches start over.
    pub generation: u64,
    /// Bumped by each merge of downloaded data (validation results go stale).
    pub merges: u64,
}

impl DataSet {
    pub fn new() -> Self {
        DataSet { upload_allowed: true, ..Default::default() }
    }

    // ---------- reading ----------

    pub fn tag(&self, p: Prim, k: &str) -> Option<&str> {
        let k = self.strings.get(k)?;
        self.tags(p).get(k).map(|v| self.strings.str(v))
    }

    pub fn tags(&self, p: Prim) -> &Tags {
        match p {
            Prim::Node(i) => &self.nodes[i as usize].tags,
            Prim::Way(i) => &self.ways[i as usize].tags,
            Prim::Rel(i) => &self.rels[i as usize].tags,
        }
    }

    pub fn tag_pairs(&self, p: Prim) -> Vec<(String, String)> {
        self.tags(p).0.iter().map(|&(k, v)| (self.strings.str(k).to_string(), self.strings.str(v).to_string())).collect()
    }

    pub fn meta(&self, p: Prim) -> &Meta {
        match p {
            Prim::Node(i) => &self.nodes[i as usize].meta,
            Prim::Way(i) => &self.ways[i as usize].meta,
            Prim::Rel(i) => &self.rels[i as usize].meta,
        }
    }

    pub fn node_use(&self, n: u32) -> u16 {
        self.node_use[n as usize]
    }

    pub fn is_live(&self, p: Prim) -> bool {
        !self.meta(p).deleted
    }

    pub fn state(&self, p: Prim) -> State {
        match p {
            Prim::Node(i) => State::Node(self.nodes[i as usize].clone()),
            Prim::Way(i) => State::Way(self.ways[i as usize].clone()),
            Prim::Rel(i) => State::Rel(self.rels[i as usize].clone()),
        }
    }

    pub fn by_id(&self, kind: Kind, id: i64) -> Option<Prim> {
        match kind {
            Kind::Node => self.node_ids.get(&id).map(|&i| Prim::Node(i)),
            Kind::Way => self.way_ids.get(&id).map(|&i| Prim::Way(i)),
            Kind::Rel => self.rel_ids.get(&id).map(|&i| Prim::Rel(i)),
        }
    }

    pub fn live_prims(&self) -> impl Iterator<Item = Prim> + '_ {
        let n = self.nodes.iter().enumerate().filter(|x| !x.1.meta.deleted).map(|x| Prim::Node(x.0 as u32));
        let w = self.ways.iter().enumerate().filter(|x| !x.1.meta.deleted).map(|x| Prim::Way(x.0 as u32));
        let r = self.rels.iter().enumerate().filter(|x| !x.1.meta.deleted).map(|x| Prim::Rel(x.0 as u32));
        n.chain(w).chain(r)
    }

    pub fn is_modified(&self) -> bool {
        self.nodes.iter().any(|n| n.meta.modified && !(n.meta.id < 0 && n.meta.deleted))
            || self.ways.iter().any(|n| n.meta.modified && !(n.meta.id < 0 && n.meta.deleted))
            || self.rels.iter().any(|n| n.meta.modified && !(n.meta.id < 0 && n.meta.deleted))
    }

    pub fn way_bbox(&self, w: u32) -> Option<[f64; 4]> {
        bbox(self.ways[w as usize].nodes.iter().map(|&n| self.nodes[n as usize].pos))
    }

    pub fn prim_bbox(&self, p: Prim) -> Option<[f64; 4]> {
        match p {
            Prim::Node(n) => {
                let q = self.nodes[n as usize].pos;
                Some([q[0], q[1], q[0], q[1]])
            }
            Prim::Way(w) => self.way_bbox(w),
            Prim::Rel(r) => {
                let mut b: Option<[f64; 4]> = None;
                for m in &self.rels[r as usize].members {
                    if let Some(p) = self.by_id(m.kind, m.id).filter(|p| p.kind() != Kind::Rel) {
                        if let Some(x) = self.prim_bbox(p) {
                            b = Some(b.map_or(x, |b| union(b, x)));
                        }
                    }
                }
                b
            }
        }
    }

    /// Live ways that contain node `n` (found through the spatial index, no back references to maintain).
    pub fn parent_ways(&self, n: u32) -> Vec<u32> {
        let p = self.nodes[n as usize].pos;
        let mut out: Vec<u32> = self
            .index
            .locate_in_envelope_intersecting(AABB::from_point(p))
            .filter_map(|e| match e.data {
                Prim::Way(w) if self.ways[w as usize].nodes.contains(&n) => Some(w),
                _ => None,
            })
            .collect();
        out.sort_unstable();
        out
    }

    /// Live relations that have `p` as a member.
    pub fn parent_rels(&self, p: Prim) -> Vec<u32> {
        let (kind, id) = (p.kind(), self.meta(p).id);
        (0..self.rels.len() as u32)
            .filter(|&r| {
                let rel = &self.rels[r as usize];
                !rel.meta.deleted && rel.members.iter().any(|m| m.kind == kind && m.id == id)
            })
            .collect()
    }

    /// Primitives (nodes and ways) whose index box intersects `env` [minx,miny,maxx,maxy].
    pub fn query(&self, env: [f64; 4]) -> impl Iterator<Item = Prim> + '_ {
        self.index.locate_in_envelope_intersecting(AABB::from_corners([env[0], env[1]], [env[2], env[3]])).map(|e| e.data)
    }

    /// Primitives changed since the last call (for renderers and caches).
    pub fn take_dirty(&mut self) -> AHashSet<Prim> {
        std::mem::take(&mut self.dirty)
    }

    // ---------- building ----------

    pub(crate) fn intern_pairs<'a>(&mut self, it: impl Iterator<Item = (&'a str, &'a str)>) -> Tags {
        Tags(it.map(|(k, v)| (self.strings.intern(k), self.strings.intern(v))).collect())
    }

    fn new_id(&mut self) -> i64 {
        self.next_id -= 1;
        self.next_id
    }

    pub(crate) fn push_node(&mut self, n: Node) -> u32 {
        let i = self.nodes.len() as u32;
        self.next_id = self.next_id.min(n.meta.id);
        self.node_ids.insert(n.meta.id, i);
        self.nodes.push(n);
        self.node_use.push(0);
        i
    }

    pub(crate) fn push_way(&mut self, w: Way) -> u32 {
        let i = self.ways.len() as u32;
        self.next_id = self.next_id.min(w.meta.id);
        self.way_ids.insert(w.meta.id, i);
        self.ways.push(w);
        self.way_env.push(None);
        i
    }

    pub(crate) fn push_rel(&mut self, r: Relation) -> u32 {
        let i = self.rels.len() as u32;
        self.next_id = self.next_id.min(r.meta.id);
        self.rel_ids.insert(r.meta.id, i);
        self.rels.push(r);
        i
    }

    /// Rebuilds the spatial index from scratch (after loading).
    pub fn build_index(&mut self) {
        self.generation += 1;
        let mut entries = Vec::with_capacity(self.nodes.len() + self.ways.len());
        for (i, n) in self.nodes.iter().enumerate() {
            if !n.meta.deleted {
                entries.push(Entry::new(Rectangle::from_corners(n.pos, n.pos), Prim::Node(i as u32)));
            }
        }
        self.way_env = vec![None; self.ways.len()];
        for i in 0..self.ways.len() {
            if self.ways[i].meta.deleted {
                continue;
            }
            if let Some(b) = self.way_bbox(i as u32) {
                self.way_env[i] = Some(b);
                entries.push(Entry::new(Rectangle::from_corners([b[0], b[1]], [b[2], b[3]]), Prim::Way(i as u32)));
            }
        }
        self.index = RTree::bulk_load(entries);
        self.node_use = vec![0; self.nodes.len()];
        for w in self.ways.iter().filter(|w| !w.meta.deleted) {
            for &n in unique(&w.nodes) {
                self.node_use[n as usize] = self.node_use[n as usize].saturating_add(1);
            }
        }
        self.dirty.clear();
        self.version += 1;
    }

    fn reindex_way(&mut self, w: u32) {
        if let Some(b) = self.way_env[w as usize].take() {
            self.index.remove(&Entry::new(Rectangle::from_corners([b[0], b[1]], [b[2], b[3]]), Prim::Way(w)));
        }
        if !self.ways[w as usize].meta.deleted {
            if let Some(b) = self.way_bbox(w) {
                self.index.insert(Entry::new(Rectangle::from_corners([b[0], b[1]], [b[2], b[3]]), Prim::Way(w)));
                self.way_env[w as usize] = Some(b);
            }
        }
    }

    /// Writes a state and keeps the index and dirty set in step.
    fn put(&mut self, p: Prim, s: State) {
        self.version += 1;
        self.dirty.insert(p);
        match (p, s) {
            (Prim::Node(i), State::Node(n)) => {
                let old = &self.nodes[i as usize];
                let (old_pos, old_del) = (old.pos, old.meta.deleted);
                let moved = old_pos != n.pos || old_del != n.meta.deleted;
                let parents = if moved && !old_del { self.parent_ways(i) } else { Vec::new() };
                if moved && !old_del {
                    self.index.remove(&Entry::new(Rectangle::from_corners(old_pos, old_pos), p));
                }
                if moved && !n.meta.deleted {
                    self.index.insert(Entry::new(Rectangle::from_corners(n.pos, n.pos), p));
                }
                self.nodes[i as usize] = n;
                for w in parents {
                    self.reindex_way(w);
                    self.dirty.insert(Prim::Way(w));
                }
            }
            (Prim::Way(i), State::Way(w)) => {
                let old = std::mem::replace(&mut self.ways[i as usize], w);
                if !old.meta.deleted {
                    for &n in unique(&old.nodes) {
                        self.node_use[n as usize] = self.node_use[n as usize].saturating_sub(1);
                        self.dirty.insert(Prim::Node(n));
                    }
                }
                if !self.ways[i as usize].meta.deleted {
                    for &n in unique(&self.ways[i as usize].nodes) {
                        self.node_use[n as usize] = self.node_use[n as usize].saturating_add(1);
                        self.dirty.insert(Prim::Node(n));
                    }
                }
                self.reindex_way(i);
            }
            (Prim::Rel(i), State::Rel(r)) => self.rels[i as usize] = r,
            _ => unreachable!("state kind does not match primitive"),
        }
    }

    // ---------- editing ----------

    pub fn edit(&mut self) -> Edit<'_> {
        Edit { ds: self, before: Vec::new(), seen: AHashSet::new() }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn undo(&mut self) -> Option<String> {
        let cmd = self.undo_stack.pop()?;
        for c in cmd.changes.iter().rev() {
            self.put(c.prim, c.before.clone());
        }
        let name = cmd.name.clone();
        self.redo_stack.push(cmd);
        Some(name)
    }

    pub fn redo(&mut self) -> Option<String> {
        let cmd = self.redo_stack.pop()?;
        for c in &cmd.changes {
            self.put(c.prim, c.after.clone());
        }
        let name = cmd.name.clone();
        self.undo_stack.push(cmd);
        Some(name)
    }
}

/// One undoable change set. Every mutation goes through here; `commit` records it on the undo stack.
pub struct Edit<'a> {
    ds: &'a mut DataSet,
    before: Vec<(Prim, State)>,
    seen: AHashSet<Prim>,
}

impl Edit<'_> {
    pub fn ds(&self) -> &DataSet {
        self.ds
    }

    fn touch(&mut self, p: Prim) {
        if self.seen.insert(p) {
            self.before.push((p, self.ds.state(p)));
        }
    }

    /// Applies `f` to the state of `p` and flags it modified.
    pub fn update(&mut self, p: Prim, f: impl FnOnce(&mut State)) {
        self.touch(p);
        let mut s = self.ds.state(p);
        f(&mut s);
        s.meta_mut().modified = true;
        self.ds.put(p, s);
    }

    pub fn add_node(&mut self, pos: [f64; 2], tags: Tags) -> u32 {
        let id = self.ds.new_id();
        let i = self.ds.push_node(Node { meta: Meta { id, version: 0, deleted: true, modified: true }, pos, tags });
        self.update(Prim::Node(i), |s| s.meta_mut().deleted = false);
        i
    }

    pub fn add_way(&mut self, nodes: Vec<u32>, tags: Tags) -> u32 {
        let id = self.ds.new_id();
        let i = self.ds.push_way(Way { meta: Meta { id, version: 0, deleted: true, modified: true }, nodes, tags });
        self.update(Prim::Way(i), |s| s.meta_mut().deleted = false);
        i
    }

    pub fn add_rel(&mut self, members: Vec<Member>, tags: Tags) -> u32 {
        let id = self.ds.new_id();
        let i = self.ds.push_rel(Relation { meta: Meta { id, version: 0, deleted: true, modified: true }, members, tags });
        self.update(Prim::Rel(i), |s| s.meta_mut().deleted = false);
        i
    }

    pub fn move_node(&mut self, n: u32, pos: [f64; 2]) {
        self.update(Prim::Node(n), |s| {
            if let State::Node(n) = s {
                n.pos = pos
            }
        });
    }

    pub fn set_way_nodes(&mut self, w: u32, nodes: Vec<u32>) {
        self.update(Prim::Way(w), |s| {
            if let State::Way(w) = s {
                w.nodes = nodes
            }
        });
    }

    pub fn set_members(&mut self, r: u32, members: Vec<Member>) {
        self.update(Prim::Rel(r), |s| {
            if let State::Rel(r) = s {
                r.members = members
            }
        });
    }

    pub fn set_tags(&mut self, p: Prim, tags: Tags) {
        if *self.ds.tags(p) == tags {
            return;
        }
        self.update(p, |s| match s {
            State::Node(x) => x.tags = tags,
            State::Way(x) => x.tags = tags,
            State::Rel(x) => x.tags = tags,
        });
    }

    /// Sets (Some) or removes (None) one tag.
    pub fn set_tag(&mut self, p: Prim, k: &str, v: Option<&str>) {
        let k = self.ds.strings.intern(k);
        let mut t = self.ds.tags(p).clone();
        match (t.0.iter().position(|x| x.0 == k), v) {
            (Some(i), Some(v)) => t.0[i].1 = self.ds.strings.intern(v),
            (None, Some(v)) => t.0.push((k, self.ds.strings.intern(v))),
            (Some(i), None) => {
                t.0.remove(i);
            }
            (None, None) => {}
        }
        self.set_tags(p, t);
    }

    /// Interns one string (a member role).
    pub fn intern(&mut self, s: &str) -> Sym {
        self.ds.strings.intern(s)
    }

    pub fn intern_tags(&mut self, pairs: &[(String, String)]) -> Tags {
        Tags(pairs.iter().filter(|p| !p.0.is_empty()).map(|(k, v)| (self.ds.strings.intern(k), self.ds.strings.intern(v))).collect())
    }

    /// Flags `p` deleted. Callers remove references to it first (see `ops::delete`).
    pub fn delete(&mut self, p: Prim) {
        if self.ds.is_live(p) {
            self.update(p, |s| s.meta_mut().deleted = true);
        }
    }

    /// Undoes everything this edit did (an action that failed half-way leaves no trace).
    pub fn rollback(self) {
        for (p, s) in self.before.into_iter().rev() {
            self.ds.put(p, s);
        }
    }

    pub fn commit(self, name: &str) -> bool {
        self.commit_with(name, false)
    }

    /// `merge`: fold into the previous command of the same name (a drag that spans many frames).
    pub fn commit_with(self, name: &str, merge: bool) -> bool {
        let ds = self.ds;
        let mut changes: Vec<Change> = self
            .before
            .into_iter()
            .map(|(prim, before)| Change { prim, after: ds.state(prim), before })
            .filter(|c| c.before != c.after)
            .collect();
        if changes.is_empty() {
            return false;
        }
        ds.redo_stack.clear();
        if merge {
            if let Some(last) = ds.undo_stack.last_mut().filter(|c| c.name == name) {
                for c in changes.drain(..) {
                    match last.changes.iter_mut().find(|x| x.prim == c.prim) {
                        Some(x) => x.after = c.after,
                        None => last.changes.push(c),
                    }
                }
                return true;
            }
        }
        ds.undo_stack.push(Command { name: name.to_string(), changes });
        true
    }
}

/// Node list without the closing repeat (each node of a simple way once).
fn unique(nodes: &[u32]) -> &[u32] {
    if nodes.len() > 1 && nodes.first() == nodes.last() { &nodes[..nodes.len() - 1] } else { nodes }
}

/// Closed rings of multipolygon `r`, joined from its member ways by their ends: (nodes without the closing
/// repeat, outer). Open leftovers are dropped.
pub fn mp_rings(ds: &DataSet, r: u32) -> Vec<(Vec<u32>, bool)> {
    let mut parts: [Vec<Vec<u32>>; 2] = [Vec::new(), Vec::new()];
    for m in &ds.rels[r as usize].members {
        if m.kind != Kind::Way {
            continue;
        }
        let Some(Prim::Way(w)) = ds.by_id(Kind::Way, m.id) else { continue };
        let way = &ds.ways[w as usize];
        if way.meta.deleted || way.nodes.len() < 2 {
            continue;
        }
        let inner = ds.strings.str(m.role) == "inner";
        parts[inner as usize].push(way.nodes.clone());
    }
    let mut out = Vec::new();
    for (inner, mut ps) in parts.into_iter().enumerate() {
        while let Some(mut cur) = ps.pop() {
            loop {
                if cur.len() >= 4 && cur.first() == cur.last() {
                    cur.pop();
                    out.push((cur, inner == 0));
                    break;
                }
                let end = *cur.last().unwrap();
                let Some(j) = ps.iter().position(|p| p[0] == end || *p.last().unwrap() == end) else { break };
                let mut next = ps.swap_remove(j);
                if next[0] != end {
                    next.reverse();
                }
                cur.extend_from_slice(&next[1..]);
            }
        }
    }
    out
}

/// Even-odd point in polygon (ring without the closing repeat).
pub fn point_in_ring(p: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + n - 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
    }
    c
}

pub fn bbox(pts: impl Iterator<Item = [f64; 2]>) -> Option<[f64; 4]> {
    let mut b: Option<[f64; 4]> = None;
    for p in pts {
        b = Some(match b {
            None => [p[0], p[1], p[0], p[1]],
            Some(b) => [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])],
        });
    }
    b
}

pub fn union(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Distance from p to segment ab and the parameter t of the closest point.
pub fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> (f64, f64) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) };
    let (x, y) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    ((x * x + y * y).sqrt(), t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> DataSet {
        let mut ds = DataSet::new();
        let mut e = ds.edit();
        let a = e.add_node([0.0, 0.0], Tags::default());
        let b = e.add_node([10.0, 0.0], Tags::default());
        e.add_way(vec![a, b], Tags::default());
        e.commit("add");
        ds
    }

    #[test]
    fn undo_redo_and_index() {
        let mut ds = tiny();
        assert_eq!(ds.parent_ways(0), vec![0]);
        assert_eq!(ds.node_use(0), 1);
        let mut e = ds.edit();
        e.move_node(1, [100.0, 50.0]);
        e.commit("move");
        assert_eq!(ds.way_bbox(0), Some([0.0, 0.0, 100.0, 50.0]));
        assert_eq!(ds.query([90.0, 40.0, 110.0, 60.0]).count(), 2); // node + way
        ds.undo();
        assert_eq!(ds.nodes[1].pos, [10.0, 0.0]);
        assert_eq!(ds.query([90.0, 40.0, 110.0, 60.0]).count(), 0);
        ds.undo();
        assert!(ds.nodes.iter().all(|n| n.meta.deleted));
        assert_eq!(ds.node_use(0), 0);
        assert!(!ds.is_modified());
        ds.redo();
        ds.redo();
        assert_eq!(ds.nodes[1].pos, [100.0, 50.0]);
    }

    #[test]
    fn merge_drag() {
        let mut ds = tiny();
        for x in 1..5 {
            let mut e = ds.edit();
            e.move_node(0, [x as f64, 0.0]);
            e.commit_with("Move", true);
        }
        assert_eq!(ds.undo_stack.len(), 2);
        ds.undo();
        assert_eq!(ds.nodes[0].pos, [0.0, 0.0]);
    }

    #[test]
    fn merc_roundtrip() {
        let p = to_merc(43.6001514, 3.8964726);
        let (lat, lon) = to_latlon(p);
        assert!((lat - 43.6001514).abs() < 1e-9 && (lon - 3.8964726).abs() < 1e-9);
    }
}
