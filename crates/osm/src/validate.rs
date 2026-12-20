//! Data checks, before upload and on demand (PLAN 1.6): duplicate nodes, untagged ways and lonely nodes, areas
//! that do not close, self-intersecting ways, buildings that cross each other or a road, road ends that stop
//! just short of another road. Distances are real metres (Mercator metres divided by `merc_scale`).

use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Severity {
    Error,
    Warning,
}

/// What was found; also the group title in the results panel.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Code {
    UnclosedArea,
    DuplicateNodes,
    SelfIntersection,
    CrossingBuildings,
    HighwayThroughBuilding,
    UnconnectedEnd,
    UntaggedWay,
    LonelyNode,
}

impl Code {
    pub fn title(self) -> &'static str {
        match self {
            Code::UnclosedArea => "Surface non fermée",
            Code::DuplicateNodes => "Nœuds en double",
            Code::SelfIntersection => "Way qui se recoupe",
            Code::CrossingBuildings => "Bâtiments qui se croisent",
            Code::HighwayThroughBuilding => "Route qui traverse un bâtiment",
            Code::UnconnectedEnd => "Extrémité de route proche d'une autre route",
            Code::UntaggedWay => "Way sans tag",
            Code::LonelyNode => "Nœud isolé sans tag",
        }
    }

    pub fn severity(self) -> Severity {
        match self {
            Code::UnclosedArea | Code::DuplicateNodes => Severity::Error,
            _ => Severity::Warning,
        }
    }
}

/// A one-click correction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fix {
    /// Merge the issue's nodes into one (ops::merge_nodes).
    MergeNodes,
    /// Delete the issue's objects (ops::delete).
    Delete,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub code: Code,
    pub message: String,
    pub prims: Vec<Prim>,
    pub fix: Option<Fix>,
}

impl Issue {
    pub fn severity(&self) -> Severity {
        self.code.severity()
    }
}

/// End of a road this close (real metres) to another road, unconnected: probably meant to join it.
pub const UNCONNECTED_M: f64 = 3.0;
/// Nodes closer than this (real metres) are duplicates.
pub const DUPLICATE_M: f64 = 0.01;

/// What an upload sends that can be checked: created and modified objects, the ways of moved nodes and the
/// nodes of changed ways.
pub fn changed_scope(ds: &DataSet) -> AHashSet<Prim> {
    let mut s = AHashSet::new();
    let fresh = |m: &Meta| !m.deleted && (m.modified || m.id < 0);
    for (i, n) in ds.nodes.iter().enumerate() {
        if fresh(&n.meta) {
            s.insert(Prim::Node(i as u32));
            for w in ds.parent_ways(i as u32) {
                s.insert(Prim::Way(w));
            }
        }
    }
    for (i, w) in ds.ways.iter().enumerate() {
        if fresh(&w.meta) {
            s.insert(Prim::Way(i as u32));
            // its nodes go with it: a duplicate node on a changed way is sent too
            s.extend(w.nodes.iter().map(|&n| Prim::Node(n)));
        }
    }
    for (i, r) in ds.rels.iter().enumerate() {
        if fresh(&r.meta) {
            s.insert(Prim::Rel(i as u32));
        }
    }
    s
}

/// Runs every check. With `only`, checks the objects in it (and reports what they are involved in).
pub fn validate(ds: &DataSet, only: Option<&AHashSet<Prim>>) -> Vec<Issue> {
    let wanted = |p: Prim| ds.is_live(p) && only.is_none_or(|s| s.contains(&p));
    let ways: Vec<u32> = (0..ds.ways.len() as u32).filter(|&w| wanted(Prim::Way(w))).collect();
    let nodes: Vec<u32> = (0..ds.nodes.len() as u32).filter(|&n| wanted(Prim::Node(n))).collect();
    // ways that belong to a relation (multipolygon parts are not unclosed areas, members are not "untagged")
    let mut members: AHashSet<i64> = AHashSet::new();
    for r in ds.rels.iter().filter(|r| !r.meta.deleted) {
        members.extend(r.members.iter().filter(|m| m.kind == Kind::Way).map(|m| m.id));
    }
    let mut out = Vec::new();
    duplicate_nodes(ds, &nodes, &mut out);
    for &n in &nodes {
        let node = &ds.nodes[n as usize];
        if meaningful(ds, &node.tags) == 0 && ds.node_use(n) == 0 && ds.parent_rels(Prim::Node(n)).is_empty() {
            out.push(Issue { code: Code::LonelyNode, message: format!("nœud {}", node.meta.id), prims: vec![Prim::Node(n)], fix: Some(Fix::Delete) });
        }
    }
    for &w in &ways {
        let way = &ds.ways[w as usize];
        let id = way.meta.id;
        if meaningful(ds, &way.tags) == 0 && !members.contains(&id) {
            out.push(Issue { code: Code::UntaggedWay, message: format!("way {id}"), prims: vec![Prim::Way(w)], fix: None });
        }
        if !way.is_closed() && is_area(ds, Prim::Way(w)) && !members.contains(&id) {
            out.push(Issue { code: Code::UnclosedArea, message: format!("way {id} ({})", label(ds, Prim::Way(w))), prims: vec![Prim::Way(w)], fix: None });
        }
        if let Some(at) = self_crossing(ds, w) {
            out.push(Issue { code: Code::SelfIntersection, message: format!("way {id} ({})", label(ds, Prim::Way(w))), prims: vec![Prim::Way(w), at], fix: None });
        }
    }
    crossings(ds, &ways, &mut out);
    unconnected(ds, &ways, &mut out);
    out.sort_by(|a, b| (a.severity(), a.code).cmp(&(b.severity(), b.code)));
    out
}

/// Number of tags that say what an object is (not source, note, created_by…).
fn meaningful(ds: &DataSet, t: &Tags) -> usize {
    t.0.iter().filter(|&&(k, _)| !matches!(ds.strings.str(k), "source" | "created_by" | "note" | "fixme" | "FIXME" | "comment")).count()
}

/// Short description: its name, else its main tag.
fn label(ds: &DataSet, p: Prim) -> String {
    if let Some(n) = ds.tag(p, "name") {
        return n.to_string();
    }
    for k in ["building", "highway", "landuse", "natural", "leisure", "amenity", "waterway", "railway", "barrier"] {
        if let Some(v) = ds.tag(p, k) {
            return format!("{k}={v}");
        }
    }
    "sans nom".into()
}

/// Tags that describe a surface, so the way must be closed.
pub fn is_area(ds: &DataSet, p: Prim) -> bool {
    let t = |k| ds.tag(p, k);
    if t("area") == Some("no") {
        return false;
    }
    t("area") == Some("yes")
        || t("building").is_some_and(|v| v != "no")
        || t("building:part").is_some_and(|v| v != "no")
        || t("landuse").is_some()
        || matches!(t("natural"), Some("water" | "wood" | "scrub" | "heath" | "grassland" | "wetland" | "sand" | "beach" | "bare_rock" | "scree" | "glacier" | "mud" | "shingle"))
        || matches!(t("leisure"), Some("park" | "pitch" | "garden" | "playground" | "sports_centre" | "stadium" | "swimming_pool" | "golf_course" | "nature_reserve"))
        || matches!(t("amenity"), Some("parking" | "school" | "university" | "college" | "hospital" | "grave_yard"))
}

fn metres(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]) / merc_scale(a)
}

fn duplicate_nodes(ds: &DataSet, nodes: &[u32], out: &mut Vec<Issue>) {
    let mut seen: AHashSet<u32> = AHashSet::new();
    for &n in nodes {
        if seen.contains(&n) {
            continue;
        }
        let p = ds.nodes[n as usize].pos;
        let e = DUPLICATE_M * merc_scale(p);
        let mut group: Vec<u32> = ds
            .query([p[0] - e, p[1] - e, p[0] + e, p[1] + e])
            .filter_map(|q| if let Prim::Node(m) = q { Some(m) } else { None })
            .filter(|&m| ds.is_live(Prim::Node(m)) && metres(p, ds.nodes[m as usize].pos) <= DUPLICATE_M)
            .collect();
        // lonely nodes are not in the spatial index: look for them too when the scope has them
        if !group.contains(&n) {
            group.push(n);
        }
        group.sort_unstable();
        group.dedup();
        if group.len() > 1 {
            seen.extend(group.iter().copied());
            let ids: Vec<String> = group.iter().map(|&m| ds.nodes[m as usize].meta.id.to_string()).collect();
            out.push(Issue { code: Code::DuplicateNodes, message: format!("nœuds {}", ids.join(", ")), prims: group.into_iter().map(Prim::Node).collect(), fix: Some(Fix::MergeNodes) });
        }
    }
}

/// Intersection of segments ab and cd strictly inside both (shared ends do not count).
pub fn segments_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<[f64; 2]> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-12 {
        return None;
    }
    let (qx, qy) = (c[0] - a[0], c[1] - a[1]);
    let (t, u) = ((qx * s[1] - qy * s[0]) / den, (qx * r[1] - qy * r[0]) / den);
    let eps = 1e-9;
    (t > eps && t < 1.0 - eps && u > eps && u < 1.0 - eps).then(|| [a[0] + r[0] * t, a[1] + r[1] * t])
}

/// A way crossing itself: two of its segments cross, or it passes twice through a node (other than closing).
/// Returns the node where it happens, or the first node of the crossing segment.
fn self_crossing(ds: &DataSet, w: u32) -> Option<Prim> {
    let nodes = &ds.ways[w as usize].nodes;
    let n = nodes.len();
    if n < 4 || n > 4000 {
        return None;
    }
    let inner = if ds.ways[w as usize].is_closed() { &nodes[..n - 1] } else { &nodes[..] };
    let mut seen = AHashSet::new();
    for &x in inner {
        if !seen.insert(x) {
            return Some(Prim::Node(x));
        }
    }
    let pos = |i: usize| ds.nodes[nodes[i] as usize].pos;
    for i in 0..n - 1 {
        for j in i + 2..n - 1 {
            if segments_cross(pos(i), pos(i + 1), pos(j), pos(j + 1)).is_some() {
                return Some(Prim::Node(nodes[i]));
            }
        }
    }
    None
}

fn layer(ds: &DataSet, p: Prim) -> i32 {
    ds.tag(p, "layer").and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

/// Some segment of way a crosses some segment of way b.
fn ways_cross(ds: &DataSet, a: u32, b: u32) -> bool {
    let pos = |n: u32| ds.nodes[n as usize].pos;
    let (na, nb) = (&ds.ways[a as usize].nodes, &ds.ways[b as usize].nodes);
    for s in na.windows(2) {
        for t in nb.windows(2) {
            if segments_cross(pos(s[0]), pos(s[1]), pos(t[0]), pos(t[1])).is_some() {
                return true;
            }
        }
    }
    false
}

fn is_building(ds: &DataSet, w: u32) -> bool {
    ds.tag(Prim::Way(w), "building").is_some_and(|v| v != "no")
}

/// A road that may cross a building: on the ground, not in a tunnel, not covered, not indoors.
fn open_road(ds: &DataSet, w: u32) -> bool {
    let p = Prim::Way(w);
    ds.tag(p, "highway").is_some()
        && ds.tag(p, "tunnel").is_none_or(|v| v == "no")
        && ds.tag(p, "covered").is_none_or(|v| v == "no")
        && ds.tag(p, "indoor").is_none_or(|v| v == "no")
        && ds.tag(p, "area") != Some("yes")
}

fn crossings(ds: &DataSet, ways: &[u32], out: &mut Vec<Issue>) {
    let mut pairs: AHashSet<(u32, u32)> = AHashSet::new();
    for &w in ways {
        let (building, road) = (is_building(ds, w), open_road(ds, w));
        if !building && !road {
            continue;
        }
        let Some(b) = ds.way_bbox(w) else { continue };
        let others: Vec<u32> = ds.query(b).filter_map(|q| if let Prim::Way(o) = q { Some(o) } else { None }).filter(|&o| o != w && ds.is_live(Prim::Way(o))).collect();
        for o in others {
            let key = (w.min(o), w.max(o));
            if pairs.contains(&key) || layer(ds, Prim::Way(w)) != layer(ds, Prim::Way(o)) {
                continue;
            }
            let code = match (building, road, is_building(ds, o), open_road(ds, o)) {
                (true, _, true, _) => Code::CrossingBuildings,
                (true, _, _, true) | (_, true, true, _) => Code::HighwayThroughBuilding,
                _ => continue,
            };
            if ways_cross(ds, w, o) {
                pairs.insert(key);
                let (m, n) = (ds.ways[w as usize].meta.id, ds.ways[o as usize].meta.id);
                out.push(Issue { code, message: format!("ways {m} et {n}"), prims: vec![Prim::Way(w), Prim::Way(o)], fix: None });
            }
        }
    }
}

fn unconnected(ds: &DataSet, ways: &[u32], out: &mut Vec<Issue>) {
    for &w in ways {
        let way = &ds.ways[w as usize];
        if way.is_closed() || !open_road(ds, w) || way.nodes.len() < 2 {
            continue;
        }
        for &end in [way.nodes[0], *way.nodes.last().unwrap()].iter() {
            let p = Prim::Node(end);
            if ds.node_use(end) > 1 || ds.tag(p, "noexit") == Some("yes") || ds.tag(p, "entrance").is_some() || ds.tag(p, "barrier").is_some() {
                continue;
            }
            let at = ds.nodes[end as usize].pos;
            let e = UNCONNECTED_M * merc_scale(at);
            let near = ds.query([at[0] - e, at[1] - e, at[0] + e, at[1] + e]).filter_map(|q| if let Prim::Way(o) = q { Some(o) } else { None }).find(|&o| {
                o != w
                    && ds.is_live(Prim::Way(o))
                    && ds.tag(Prim::Way(o), "highway").is_some()
                    && !ds.ways[o as usize].nodes.contains(&end)
                    && ds.ways[o as usize].nodes.windows(2).any(|s| {
                        let (d, _) = seg_dist(at, ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
                        d / merc_scale(at) <= UNCONNECTED_M
                    })
            });
            if let Some(o) = near {
                let (m, n) = (way.meta.id, ds.ways[o as usize].meta.id);
                out.push(Issue { code: Code::UnconnectedEnd, message: format!("way {m}, à moins de {UNCONNECTED_M} m de la way {n}"), prims: vec![p, Prim::Way(w), Prim::Way(o)], fix: None });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ds(xml: &str) -> DataSet {
        read_osm(&format!("<osm>{xml}</osm>")).unwrap()
    }
    fn nd(id: i64, lat: f64, lon: f64) -> String {
        format!("<node id='{id}' version='1' lat='{lat}' lon='{lon}'/>")
    }
    fn way(id: i64, refs: &[i64], tags: &str) -> String {
        let nds: String = refs.iter().map(|r| format!("<nd ref='{r}'/>")).collect();
        format!("<way id='{id}' version='1'>{nds}{tags}</way>")
    }
    fn codes(d: &DataSet) -> Vec<Code> {
        let mut c: Vec<Code> = validate(d, None).iter().map(|i| i.code).collect();
        c.sort();
        c.dedup();
        c
    }

    #[test]
    fn finds_each_problem() {
        let b = "<tag k='building' v='yes'/>";
        let d = ds(&format!(
            "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
            // two overlapping buildings
            nd(1, 0.0, 0.0), nd(2, 0.0, 0.001), nd(3, 0.001, 0.001), nd(4, 0.001, 0.0),
            nd(5, 0.0005, 0.0005), nd(6, 0.0005, 0.0015), nd(7, 0.0015, 0.0015), nd(8, 0.0015, 0.0005),
            way(10, &[1, 2, 3, 4, 1], b), way(11, &[5, 6, 7, 8, 5], b),
            // an unclosed landuse, an untagged way, a lonely node, a duplicate of node 1
            nd(20, 0.01, 0.0), nd(21, 0.01, 0.001), nd(22, 0.011, 0.001),
            way(30, &[20, 21, 22], "<tag k='landuse' v='grass'/>"),
            nd(40, 0.02, 0.0),
            nd(41, 0.0, 0.0)
        ));
        let c = codes(&d);
        assert!(c.contains(&Code::CrossingBuildings), "{c:?}");
        assert!(c.contains(&Code::UnclosedArea), "{c:?}");
        assert!(c.contains(&Code::LonelyNode), "{c:?}");
        assert!(c.contains(&Code::DuplicateNodes), "{c:?}");
    }

    #[test]
    fn road_end_near_road() {
        let h = "<tag k='highway' v='residential'/>";
        // a road ending 1 m short of another (1e-5 deg of latitude ≈ 1.1 m)
        let d = ds(&format!("{}{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.0, 0.001), nd(3, 0.00001, 0.0005), nd(4, 0.001, 0.0005), way(10, &[1, 2], h), way(11, &[3, 4], h)));
        assert!(codes(&d).contains(&Code::UnconnectedEnd));
        // a self-crossing road (a bow tie)
        let d = ds(&format!("{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.001, 0.001), nd(3, 0.0, 0.001), nd(4, 0.001, 0.0), way(10, &[1, 2, 3, 4], h)));
        assert!(codes(&d).contains(&Code::SelfIntersection));
    }

    #[test]
    fn scope_limits_to_changes() {
        let d = ds(&format!("{}{}", nd(1, 0.0, 0.0), nd(2, 0.01, 0.0)));
        assert_eq!(validate(&d, None).len(), 2);
        assert!(validate(&d, Some(&changed_scope(&d))).is_empty());
    }
}
