//! JOSM's "Tools" and "More tools" beyond the basic edits of `ops`: distribute, mirror, symmetry, circles
//! and arcs, moving or disconnecting nodes, multipolygons, intersections, splitting areas and ways,
//! extracting nodes, replacing geometry, terraces. Same contract as `ops`: work on an open `Edit`, return a
//! user-facing error when the selection does not fit. Positions are Mercator metres.

use crate::ops::{rel_member_replace, remap, ring, sel_nodes, sel_ways, R};
use crate::*;
use std::f64::consts::TAU;

fn pos(ds: &DataSet, n: u32) -> [f64; 2] {
    ds.nodes[n as usize].pos
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn lerp(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Nodes of the selection: selected nodes and the nodes of selected ways, once each.
fn all_nodes(ds: &DataSet, sel: &[Prim]) -> Vec<u32> {
    let mut out = sel_nodes(ds, sel);
    for w in sel_ways(ds, sel) {
        out.extend(ring(&ds.ways[w as usize]));
    }
    let mut seen = AHashSet::new();
    out.retain(|n| seen.insert(*n));
    out
}

/// Shift+B: spreads nodes evenly between the two ends (of an open way, or the two farthest selected nodes).
pub fn distribute(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let (ways, nodes) = (sel_ways(ds, sel), sel_nodes(ds, sel));
    let list: Vec<u32> = match (&ways[..], nodes.len()) {
        ([w], 0) if !ds.ways[*w as usize].is_closed() => ds.ways[*w as usize].nodes.clone(),
        ([], k) if k >= 3 => {
            let mut far = (0, 1, 0.0);
            for i in 0..k {
                for j in i + 1..k {
                    let d = dist(pos(ds, nodes[i]), pos(ds, nodes[j]));
                    if d > far.2 {
                        far = (i, j, d);
                    }
                }
            }
            let (a, b) = (pos(ds, nodes[far.0]), pos(ds, nodes[far.1]));
            let mut v: Vec<(f64, u32)> = nodes.iter().map(|&n| (seg_dist(pos(ds, n), a, b).1, n)).collect();
            v.sort_by(|x, y| x.0.total_cmp(&y.0));
            v.into_iter().map(|x| x.1).collect()
        }
        _ => return Err("Sélectionnez une way ouverte, ou au moins 3 nœuds".into()),
    };
    if list.len() < 3 {
        return Err("Il faut au moins 3 nœuds".into());
    }
    let (a, b, n) = (pos(e.ds(), list[0]), pos(e.ds(), *list.last().unwrap()), list.len() - 1);
    for (k, &id) in list.iter().enumerate().take(n).skip(1) {
        e.move_node(id, lerp(a, b, k as f64 / n as f64));
    }
    Ok(())
}

/// Shift+M: mirrors the selection left to right around its middle.
pub fn mirror(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = all_nodes(e.ds(), sel);
    if nodes.is_empty() {
        return Err("Rien à retourner".into());
    }
    let (lo, hi) = nodes.iter().map(|&n| pos(e.ds(), n)[0]).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x), a.1.max(x)));
    let c = (lo + hi) / 2.0;
    for n in nodes {
        let p = pos(e.ds(), n);
        e.move_node(n, [2.0 * c - p[0], p[1]]);
    }
    Ok(())
}

/// Alt+Shift+S: mirrors the selected ways across the line through the two selected (lone) nodes.
pub fn symmetry(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let axis = sel_nodes(ds, sel);
    let [a, b] = axis[..] else { return Err("Sélectionnez les objets et 2 nœuds qui forment l'axe".into()) };
    let (pa, pb) = (pos(ds, a), pos(ds, b));
    let mut nodes = all_nodes(ds, &sel.iter().copied().filter(|p| p.kind() != Kind::Node).collect::<Vec<_>>());
    nodes.retain(|&n| n != a && n != b);
    if nodes.is_empty() || dist(pa, pb) == 0.0 {
        return Err("Sélectionnez aussi les ways à refléter".into());
    }
    let (dx, dy) = ((pb[0] - pa[0]) / dist(pa, pb), (pb[1] - pa[1]) / dist(pa, pb));
    for n in nodes {
        let p = pos(e.ds(), n);
        let t = (p[0] - pa[0]) * dx + (p[1] - pa[1]) * dy;
        let f = [pa[0] + t * dx, pa[1] + t * dy];
        e.move_node(n, [2.0 * f[0] - p[0], 2.0 * f[1] - p[1]]);
    }
    Ok(())
}

/// Centre of the circle through 3 points.
fn circumcenter(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-12 {
        return None;
    }
    let (a2, b2, c2) = (a[0] * a[0] + a[1] * a[1], b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
    Some([(a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d, (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d])
}

/// Shift+O: a new round closed way of 16 nodes through 2 selected nodes (a diameter) or 3 (the circle through them).
pub fn create_circle(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let nodes = sel_nodes(ds, sel);
    let pts: Vec<[f64; 2]> = nodes.iter().map(|&n| pos(ds, n)).collect();
    let c = match pts[..] {
        [a, b] => lerp(a, b, 0.5),
        [a, b, c] => circumcenter(a, b, c).ok_or("Les 3 nœuds sont alignés")?,
        _ => return Err("Sélectionnez 2 nœuds (diamètre) ou 3 nœuds".into()),
    };
    let r = dist(c, pts[0]);
    let angle = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]).rem_euclid(TAU);
    let mut ring: Vec<(f64, u32)> = nodes.iter().zip(&pts).map(|(&n, &p)| (angle(p), n)).collect();
    let step = TAU / 16.0;
    let base = ring[0].0;
    for k in 0..16 {
        let a = (base + k as f64 * step).rem_euclid(TAU);
        let near = ring.iter().any(|(b, _)| {
            let d = (a - b).abs();
            d.min(TAU - d) < step / 2.0
        });
        if !near {
            let n = e.add_node([c[0] + r * a.cos(), c[1] + r * a.sin()], Tags::default());
            ring.push((a, n));
        }
    }
    ring.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut list: Vec<u32> = ring.into_iter().map(|x| x.1).collect();
    list.push(list[0]);
    e.add_way(list, Tags::default());
    Ok(())
}

/// Shift+C: arc of a circle through 3 selected nodes, in the order they were selected (a node every
/// 15° or less). Replaces the a–b–c run of a way that has it, else draws a new way.
pub fn circle_arc(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let [a, b, c] = nodes[..] else { return Err("Sélectionnez 3 nœuds".into()) };
    let (pa, pb, pc) = (pos(e.ds(), a), pos(e.ds(), b), pos(e.ds(), c));
    let o = circumcenter(pa, pb, pc).ok_or("Les 3 nœuds sont alignés")?;
    let r = dist(o, pa);
    let ang = |p: [f64; 2]| (p[1] - o[1]).atan2(p[0] - o[0]);
    let (ta, tb, tc) = (ang(pa), ang(pb), ang(pc));
    // counter-clockwise from a, does b come before c?
    let (db, dc) = ((tb - ta).rem_euclid(TAU), (tc - ta).rem_euclid(TAU));
    let sweep = |from: f64, to: f64, ccw: bool| if ccw { (to - from).rem_euclid(TAU) } else { -(from - to).rem_euclid(TAU) };
    let ccw = db < dc;
    let mut path = vec![a];
    for (from, to, end) in [(ta, tb, b), (tb, tc, c)] {
        let s = sweep(from, to, ccw);
        let k = (s.abs() / 15f64.to_radians()).ceil().max(1.0) as usize;
        for i in 1..k {
            let t = from + s * i as f64 / k as f64;
            path.push(e.add_node([o[0] + r * t.cos(), o[1] + r * t.sin()], Tags::default()));
        }
        path.push(end);
    }
    let ways = e.ds().parent_ways(b);
    for w in ways {
        let list = e.ds().ways[w as usize].nodes.clone();
        for i in 1..list.len().saturating_sub(1) {
            let run = (list[i - 1], list[i], list[i + 1]);
            if run.1 == b && (run == (a, b, c) || run == (c, b, a)) {
                let mut arc = path.clone();
                if run.0 == c {
                    arc.reverse();
                }
                let mut out = list[..i - 1].to_vec();
                out.extend(arc);
                out.extend_from_slice(&list[i + 2..]);
                e.set_way_nodes(w, out);
                return Ok(());
            }
        }
    }
    e.add_way(path, Tags::default());
    Ok(())
}

/// N: moves each selected node to the nearest point of a selected way (or of the nearest way within `tol`),
/// without joining it.
pub fn move_onto_way(e: &mut Edit, sel: &[Prim], tol: f64) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let chosen = sel_ways(e.ds(), sel);
    if nodes.is_empty() {
        return Err("Sélectionnez un nœud (et la way)".into());
    }
    let mut moved = false;
    for n in nodes {
        let ds = e.ds();
        let p = pos(ds, n);
        let cands: Vec<u32> = if chosen.is_empty() {
            ds.query([p[0] - tol, p[1] - tol, p[0] + tol, p[1] + tol]).filter_map(|x| if let Prim::Way(w) = x { Some(w) } else { None }).filter(|&w| !ds.ways[w as usize].nodes.contains(&n)).collect()
        } else {
            chosen.clone()
        };
        let mut best: Option<(f64, [f64; 2])> = None;
        for w in cands {
            for s in ds.ways[w as usize].nodes.windows(2) {
                if s.contains(&n) {
                    continue;
                }
                let (a, b) = (pos(ds, s[0]), pos(ds, s[1]));
                let (d, t) = seg_dist(p, a, b);
                if best.is_none_or(|x| d < x.0) {
                    best = Some((d, lerp(a, b, t)));
                }
            }
        }
        if let Some((d, q)) = best.filter(|b| !chosen.is_empty() || b.0 <= tol) {
            let _ = d;
            e.move_node(n, q);
            moved = true;
        }
    }
    if moved { Ok(()) } else { Err("Aucune way assez proche".into()) }
}

/// Alt+J: takes the selected node(s) out of the selected ways (all their ways if none is selected).
pub fn disconnect(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let chosen = sel_ways(e.ds(), sel);
    if nodes.is_empty() {
        return Err("Sélectionnez le nœud à détacher".into());
    }
    let mut done = false;
    for n in nodes {
        let ways: Vec<u32> = e.ds().parent_ways(n).into_iter().filter(|w| chosen.is_empty() || chosen.contains(w)).collect();
        for w in ways {
            let list = remap(&e.ds().ways[w as usize], |x| (x != n).then_some(x)).ok_or("La way n'aurait plus assez de nœuds")?;
            e.set_way_nodes(w, list);
            done = true;
        }
    }
    if done { Ok(()) } else { Err("Le nœud n'appartient à aucune de ces ways".into()) }
}

/// Joins ways end to end into closed rings: (ways of the ring, its nodes without the closing repeat).
/// None when some way is left over or a ring does not close.
fn chain_rings(ds: &DataSet, ways: &[u32]) -> Option<Vec<(Vec<u32>, Vec<u32>)>> {
    let mut left: Vec<u32> = ways.to_vec();
    let mut out = Vec::new();
    while let Some(w) = left.pop() {
        let mut nodes = ds.ways[w as usize].nodes.clone();
        let mut members = vec![w];
        while nodes.len() < 4 || nodes.first() != nodes.last() {
            let end = *nodes.last()?;
            let j = left.iter().position(|&x| {
                let n = &ds.ways[x as usize].nodes;
                n[0] == end || *n.last().unwrap() == end
            })?;
            let x = left.swap_remove(j);
            let mut next = ds.ways[x as usize].nodes.clone();
            if next[0] != end {
                next.reverse();
            }
            nodes.extend_from_slice(&next[1..]);
            members.push(x);
        }
        nodes.pop();
        out.push((members, nodes));
    }
    Some(out)
}

/// Ctrl+B: a multipolygon from the selected ways (closed, or joining into rings). A ring inside another is
/// "inner". When every outer way has the same tags, they move to the relation.
pub fn create_multipolygon(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let ways = sel_ways(ds, sel);
    if ways.is_empty() {
        return Err("Sélectionnez les ways qui forment le multipolygone".into());
    }
    let rings = chain_rings(ds, &ways).ok_or("Les ways ne forment pas d'anneaux fermés")?;
    let geo: Vec<Vec<[f64; 2]>> = rings.iter().map(|r| r.1.iter().map(|&n| pos(ds, n)).collect()).collect();
    let inner: Vec<bool> = (0..rings.len()).map(|i| (0..rings.len()).filter(|&j| j != i && point_in_ring(geo[i][0], &geo[j])).count() % 2 == 1).collect();
    let outer_ways: Vec<u32> = rings.iter().zip(&inner).filter(|x| !x.1).flat_map(|x| x.0 .0.clone()).collect();
    let first = ds.ways[outer_ways[0] as usize].tags.clone();
    let shared = !first.is_empty() && outer_ways.iter().all(|&w| ds.ways[w as usize].tags == first);
    let mut members = Vec::new();
    for ((ws, _), &inn) in rings.iter().zip(&inner) {
        for &w in ws {
            members.push((ds.ways[w as usize].meta.id, inn));
        }
    }
    let mut tags = if shared { first.0.iter().map(|&(k, v)| (ds.strings.str(k).to_string(), ds.strings.str(v).to_string())).collect() } else { Vec::new() };
    tags.retain(|(k, _)| k != "type");
    tags.insert(0, ("type".into(), "multipolygon".into()));
    let ms: Vec<Member> = members.into_iter().map(|(id, inn)| Member { kind: Kind::Way, id, role: e.intern(if inn { "inner" } else { "outer" }) }).collect();
    let tags = e.intern_tags(&tags);
    if shared {
        for &w in &outer_ways {
            e.set_tags(Prim::Way(w), Tags::default());
        }
    }
    e.add_rel(ms, tags);
    Ok(())
}

/// Ctrl+Shift+B: adds the selected ways to the selected multipolygon ("inner" inside one of its outer rings).
pub fn update_multipolygon(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let rels: Vec<u32> = sel.iter().filter_map(|p| if let Prim::Rel(r) = *p { Some(r) } else { None }).filter(|&r| ds.tag(Prim::Rel(r), "type") == Some("multipolygon")).collect();
    let [r] = rels[..] else { return Err("Sélectionnez un multipolygone et les ways à y ajouter".into()) };
    let rel = ds.rels[r as usize].clone();
    let outers: Vec<u32> = rel.members.iter().filter(|m| m.kind == Kind::Way && ds.strings.str(m.role) != "inner").filter_map(|m| if let Some(Prim::Way(w)) = ds.by_id(Kind::Way, m.id) { Some(w) } else { None }).collect();
    let rings: Vec<Vec<[f64; 2]>> = chain_rings(ds, &outers).unwrap_or_default().into_iter().map(|x| x.1.iter().map(|&n| pos(ds, n)).collect()).collect();
    let new: Vec<(i64, bool)> = sel_ways(ds, sel)
        .into_iter()
        .filter(|&w| !rel.members.iter().any(|m| m.kind == Kind::Way && m.id == ds.ways[w as usize].meta.id))
        .map(|w| (ds.ways[w as usize].meta.id, rings.iter().any(|g| point_in_ring(pos(ds, ds.ways[w as usize].nodes[0]), g))))
        .collect();
    if new.is_empty() {
        return Err("Aucune nouvelle way à ajouter".into());
    }
    let mut ms = rel.members.clone();
    for (id, inn) in new {
        ms.push(Member { kind: Kind::Way, id, role: e.intern(if inn { "inner" } else { "outer" }) });
    }
    e.set_members(r, ms);
    Ok(())
}

/// Intersection point of segments ab and cd as (t on ab, u on cd), both strictly inside.
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<(f64, f64)> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-12 {
        return None;
    }
    let (qx, qy) = (c[0] - a[0], c[1] - a[1]);
    let (t, u) = ((qx * s[1] - qy * s[0]) / den, (qx * r[1] - qy * r[0]) / den);
    let eps = 1e-9;
    (t > eps && t < 1.0 - eps && u > eps && u < 1.0 - eps).then_some((t, u))
}

/// Shift+I: a shared node wherever the selected ways cross.
pub fn add_intersections(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let ways = sel_ways(ds, sel);
    // (way, segment index, a, b)
    let segs: Vec<(u32, usize, [f64; 2], [f64; 2])> = ways.iter().flat_map(|&w| ds.ways[w as usize].nodes.windows(2).enumerate().map(move |(i, s)| (w, i, pos(ds, s[0]), pos(ds, s[1]))).collect::<Vec<_>>()).collect();
    let mut hits: Vec<([f64; 2], (u32, usize, f64), (u32, usize, f64))> = Vec::new();
    for i in 0..segs.len() {
        for j in i + 1..segs.len() {
            let (s, o) = (&segs[i], &segs[j]);
            if s.0 == o.0 && s.1.abs_diff(o.1) <= 1 {
                continue;
            }
            if let Some((t, u)) = cross(s.2, s.3, o.2, o.3) {
                hits.push((lerp(s.2, s.3, t), (s.0, s.1, t), (o.0, o.1, u)));
            }
        }
    }
    if hits.is_empty() {
        return Err("Les ways sélectionnées ne se croisent pas".into());
    }
    // per way: (segment, position along it, node)
    let mut ins: AHashMap<u32, Vec<(usize, f64, u32)>> = AHashMap::new();
    for (p, a, b) in hits {
        let n = e.add_node(p, Tags::default());
        ins.entry(a.0).or_default().push((a.1, a.2, n));
        ins.entry(b.0).or_default().push((b.1, b.2, n));
    }
    for (w, mut v) in ins {
        v.sort_by(|x, y| (x.0, x.1).partial_cmp(&(y.0, y.1)).unwrap());
        let old = e.ds().ways[w as usize].nodes.clone();
        let mut out = Vec::with_capacity(old.len() + v.len());
        for (i, &n) in old.iter().enumerate() {
            out.push(n);
            out.extend(v.iter().filter(|x| x.0 == i).map(|x| x.2));
        }
        e.set_way_nodes(w, out);
    }
    Ok(())
}

/// Alt+X: cuts a closed way in two, along a selected way joining two of its nodes, or straight between two
/// selected nodes of it. Both parts keep the tags; an untagged cutting way is used up.
pub fn split_object(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let ways = sel_ways(ds, sel);
    let area: Vec<u32> = ways.iter().copied().filter(|&w| ds.ways[w as usize].is_closed()).collect();
    let [w] = area[..] else { return Err("Sélectionnez une way fermée, et la way qui la coupe (ou 2 de ses nœuds)".into()) };
    let ring_nodes = ring(&ds.ways[w as usize]).to_vec();
    let cutters: Vec<u32> = ways.iter().copied().filter(|&x| x != w).collect();
    let (p, q, middle, used): (u32, u32, Vec<u32>, Option<u32>) = match (&cutters[..], &sel_nodes(ds, sel)[..]) {
        ([c], _) => {
            let n = &ds.ways[*c as usize].nodes;
            let (p, q) = (n[0], *n.last().unwrap());
            if !ring_nodes.contains(&p) || !ring_nodes.contains(&q) || p == q {
                return Err("La way qui coupe doit commencer et finir sur le contour".into());
            }
            (p, q, n[1..n.len() - 1].to_vec(), Some(*c))
        }
        ([], [p, q]) if ring_nodes.contains(p) && ring_nodes.contains(q) => (*p, *q, Vec::new(), None),
        _ => return Err("Sélectionnez une way fermée, et la way qui la coupe (ou 2 de ses nœuds)".into()),
    };
    let (i, j) = (ring_nodes.iter().position(|&x| x == p).unwrap(), ring_nodes.iter().position(|&x| x == q).unwrap());
    let len = ring_nodes.len();
    let walk = |from: usize, to: usize| -> Vec<u32> {
        let mut v = vec![ring_nodes[from]];
        let mut k = from;
        while k != to {
            k = (k + 1) % len;
            v.push(ring_nodes[k]);
        }
        v
    };
    // part one: p → q along the outline, back to p along the cut; part two: q → p, then p → q along the cut
    let mut one = walk(i, j);
    one.extend(middle.iter().rev());
    one.push(p);
    let mut two = walk(j, i);
    two.extend(middle.iter());
    two.push(q);
    if one.len() < 4 || two.len() < 4 {
        return Err("Les deux nœuds sont voisins : rien à couper".into());
    }
    let tags = ds.ways[w as usize].tags.clone();
    let wid = ds.ways[w as usize].meta.id;
    let rels = ds.parent_rels(Prim::Way(w));
    let (keep, other) = if one.len() >= two.len() { (one, two) } else { (two, one) };
    e.set_way_nodes(w, keep);
    let nw = e.add_way(other, tags);
    let nid = e.ds().ways[nw as usize].meta.id;
    for r in rels {
        let mut ms = e.ds().rels[r as usize].members.clone();
        if let Some(m) = ms.iter().find(|m| m.kind == Kind::Way && m.id == wid).cloned() {
            ms.push(Member { kind: Kind::Way, id: nid, role: m.role });
            e.set_members(r, ms);
        }
    }
    if let Some(c) = used.filter(|&c| e.ds().ways[c as usize].tags.is_empty()) {
        e.delete(Prim::Way(c));
    }
    Ok(())
}

/// Ctrl+Alt+Shift+P: splits every way that passes through the selected node(s).
pub fn split_adjacent(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let mut done = false;
    for n in nodes {
        for w in e.ds().parent_ways(n) {
            let way = &e.ds().ways[w as usize];
            if way.is_closed() || way.nodes.first() == Some(&n) || way.nodes.last() == Some(&n) {
                continue;
            }
            done |= crate::ops::split(e, &[Prim::Node(n), Prim::Way(w)]).is_ok();
        }
    }
    if done { Ok(()) } else { Err("Aucune way ne passe par ce nœud (hors extrémités)".into()) }
}

/// Alt+Shift+J: takes the selected node out of its ways, leaving a plain node in its place. The node keeps
/// its tags and history.
pub fn extract_node(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let mut done = false;
    for n in nodes {
        let ways = e.ds().parent_ways(n);
        if ways.is_empty() {
            continue;
        }
        let copy = e.add_node(pos(e.ds(), n), Tags::default());
        for w in ways {
            let list = e.ds().ways[w as usize].nodes.iter().map(|&x| if x == n { copy } else { x }).collect();
            e.set_way_nodes(w, list);
        }
        done = true;
    }
    if done { Ok(()) } else { Err("Sélectionnez un nœud qui fait partie d'une way".into()) }
}

/// Ctrl+Shift+G: the older object (existing on OSM) takes the geometry of the newer one, which is
/// removed, so the history stays on the old id. Tags of the new one are added.
pub fn replace_geometry(e: &mut Edit, sel: &[Prim]) -> R {
    let [a, b] = sel[..] else { return Err("Sélectionnez l'ancien et le nouvel objet".into()) };
    if a.kind() != b.kind() || a.kind() == Kind::Rel {
        return Err("Sélectionnez 2 ways, ou 2 nœuds".into());
    }
    let ds = e.ds();
    let older = |p: Prim| {
        let id = ds.meta(p).id;
        (id < 0, id.abs())
    };
    let (old, new) = if older(a) <= older(b) { (a, b) } else { (b, a) };
    let mut tags: Vec<(String, String)> = ds.tag_pairs(old);
    for (k, v) in ds.tag_pairs(new) {
        if !tags.iter().any(|t| t.0 == k) {
            tags.push((k, v));
        }
    }
    let tags = e.intern_tags(&tags);
    match (old, new) {
        (Prim::Way(o), Prim::Way(n)) => {
            let before: Vec<u32> = e.ds().ways[o as usize].nodes.clone();
            let after = e.ds().ways[n as usize].nodes.clone();
            e.set_way_nodes(o, after.clone());
            e.set_tags(old, tags);
            rel_member_replace(e, new, Some(old));
            e.delete(new);
            for x in before {
                let ds = e.ds();
                if !after.contains(&x) && ds.node_use(x) == 0 && ds.nodes[x as usize].tags.is_empty() && ds.parent_rels(Prim::Node(x)).is_empty() {
                    e.delete(Prim::Node(x));
                }
            }
        }
        (Prim::Node(o), Prim::Node(n)) => {
            e.move_node(o, pos(e.ds(), n));
            e.set_tags(old, tags);
            for w in e.ds().parent_ways(n) {
                let list = e.ds().ways[w as usize].nodes.iter().map(|&x| if x == n { o } else { x }).collect();
                e.set_way_nodes(w, list);
            }
            rel_member_replace(e, new, Some(old));
            e.delete(new);
        }
        _ => unreachable!(),
    }
    Ok(())
}

/// Corners of a rectangle on base a→b reaching the line through c (Draw buildings).
pub fn building_corners(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> [[f64; 2]; 4] {
    let l = dist(a, b).max(1e-9);
    let n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    let d = (c[0] - a[0]) * n[0] + (c[1] - a[1]) * n[1];
    [a, b, [b[0] + n[0] * d, b[1] + n[1] * d], [a[0] + n[0] * d, a[1] + n[1] * d]]
}

/// Shift+T: cuts a 4-cornered building in `parts` houses along its long sides. With `numbers`
/// (first, step), each house gets addr:housenumber; `street` sets addr:street.
pub fn terrace(e: &mut Edit, sel: &[Prim], parts: usize, numbers: Option<(i64, i64)>, street: Option<&str>) -> R {
    let ways = sel_ways(e.ds(), sel);
    let [w] = ways[..] else { return Err("Sélectionnez un bâtiment".into()) };
    let way = e.ds().ways[w as usize].clone();
    let r = ring(&way).to_vec();
    if !way.is_closed() || r.len() != 4 {
        return Err("Le bâtiment doit avoir exactement 4 coins".into());
    }
    if parts < 2 {
        return Err("Au moins 2 maisons".into());
    }
    let p: Vec<[f64; 2]> = r.iter().map(|&n| pos(e.ds(), n)).collect();
    // long sides: 0→1 and 3→2, or 1→2 and 0→3
    let (s0, s1, t0, t1) = if dist(p[0], p[1]) + dist(p[2], p[3]) >= dist(p[1], p[2]) + dist(p[3], p[0]) { (0, 1, 3, 2) } else { (1, 2, 0, 3) };
    let mut side_a = vec![r[s0]];
    let mut side_b = vec![r[t0]];
    for k in 1..parts {
        let f = k as f64 / parts as f64;
        side_a.push(e.add_node(lerp(p[s0], p[s1], f), Tags::default()));
        side_b.push(e.add_node(lerp(p[t0], p[t1], f), Tags::default()));
    }
    side_a.push(r[s1]);
    side_b.push(r[t1]);
    let base: Vec<(String, String)> = e.ds().tag_pairs(Prim::Way(w)).into_iter().filter(|(k, _)| k != "addr:housenumber").collect();
    for k in 0..parts {
        let nodes = vec![side_a[k], side_a[k + 1], side_b[k + 1], side_b[k], side_a[k]];
        let mut tags = base.clone();
        if let Some((first, step)) = numbers {
            tags.push(("addr:housenumber".into(), (first + step * k as i64).to_string()));
        }
        if let Some(s) = street.filter(|s| !s.trim().is_empty()) {
            tags.retain(|t| t.0 != "addr:street");
            tags.push(("addr:street".into(), s.trim().into()));
        }
        let tags = e.intern_tags(&tags);
        if k == 0 {
            e.set_way_nodes(w, nodes);
            e.set_tags(Prim::Way(w), tags);
        } else {
            e.add_way(nodes, tags);
        }
    }
    Ok(())
}

/// Ctrl+Alt+Shift+V: reverses the house numbers of the selected houses along the row.
pub fn reverse_terrace(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let mut houses: Vec<(u32, [f64; 2], String)> = sel_ways(ds, sel)
        .into_iter()
        .filter_map(|w| {
            let num = ds.tag(Prim::Way(w), "addr:housenumber")?.to_string();
            let r = ring(&ds.ways[w as usize]);
            let c = r.iter().fold([0.0, 0.0], |a, &n| [a[0] + pos(ds, n)[0] / r.len() as f64, a[1] + pos(ds, n)[1] / r.len() as f64]);
            Some((w, c, num))
        })
        .collect();
    if houses.len() < 2 {
        return Err("Sélectionnez au moins 2 maisons numérotées".into());
    }
    let (x0, x1) = houses.iter().fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h.1[0]), a.1.max(h.1[0])));
    let (y0, y1) = houses.iter().fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h.1[1]), a.1.max(h.1[1])));
    let along_x = x1 - x0 >= y1 - y0;
    houses.sort_by(|a, b| if along_x { a.1[0].total_cmp(&b.1[0]) } else { a.1[1].total_cmp(&b.1[1]) });
    let nums: Vec<String> = houses.iter().rev().map(|h| h.2.clone()).collect();
    for (h, n) in houses.iter().zip(nums) {
        e.set_tag(Prim::Way(h.0), "addr:housenumber", Some(&n));
    }
    Ok(())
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
    fn run(d: &mut DataSet, sel: &[Prim], f: impl FnOnce(&mut Edit, &[Prim]) -> R) {
        let mut e = d.edit();
        f(&mut e, sel).unwrap();
        e.commit("t");
    }
    fn way_of(d: &DataSet, id: i64) -> u32 {
        let Some(Prim::Way(w)) = d.by_id(Kind::Way, id) else { panic!() };
        w
    }

    #[test]
    fn distribute_spreads_evenly() {
        let mut d = ds(&format!("{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.0, 0.001), nd(3, 0.0, 0.0025), nd(4, 0.0, 0.003)) );
        let sel: Vec<Prim> = (0..4).map(Prim::Node).collect();
        run(&mut d, &sel, distribute);
        let xs: Vec<f64> = (0..4).map(|i| d.nodes[i].pos[0]).collect();
        assert!(((xs[1] - xs[0]) - (xs[3] - xs[2])).abs() < 1e-6 && ((xs[2] - xs[1]) - (xs[1] - xs[0])).abs() < 1e-6, "{xs:?}");
    }

    #[test]
    fn symmetry_reflects_across_axis() {
        let mut d = ds(&format!("{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.001, 0.0), nd(3, 0.0, 0.001), nd(4, 0.001, 0.001), way(10, &[3, 4], "")));
        let x0 = d.nodes[0].pos[0];
        let before = d.nodes[2].pos[0];
        run(&mut d, &[Prim::Node(0), Prim::Node(1), Prim::Way(0)], symmetry);
        assert!((d.nodes[2].pos[0] - (2.0 * x0 - before)).abs() < 1e-6);
    }

    #[test]
    fn multipolygon_with_hole() {
        let mut d = ds(&format!(
            "{}{}{}{}{}{}{}{}{}{}",
            nd(1, 0.0, 0.0), nd(2, 0.0, 0.01), nd(3, 0.01, 0.01), nd(4, 0.01, 0.0),
            nd(5, 0.004, 0.004), nd(6, 0.004, 0.006), nd(7, 0.006, 0.006),
            way(10, &[1, 2, 3], "<tag k='landuse' v='grass'/>"), way(11, &[3, 4, 1], "<tag k='landuse' v='grass'/>"), way(12, &[5, 6, 7, 5], "")
        ));
        run(&mut d, &[Prim::Way(0), Prim::Way(1), Prim::Way(2)], create_multipolygon);
        let r = Prim::Rel(0);
        assert_eq!(d.tag(r, "type"), Some("multipolygon"));
        assert_eq!(d.tag(r, "landuse"), Some("grass"));
        assert!(d.tags(Prim::Way(0)).is_empty());
        let roles: Vec<&str> = d.rels[0].members.iter().map(|m| d.strings.str(m.role)).collect();
        assert_eq!(roles.iter().filter(|r| **r == "inner").count(), 1, "{roles:?}");
    }

    #[test]
    fn crossing_ways_get_a_node() {
        let mut d = ds(&format!("{}{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.01, 0.01), nd(3, 0.0, 0.01), nd(4, 0.01, 0.0), way(10, &[1, 2], ""), way(11, &[3, 4], "")));
        run(&mut d, &[Prim::Way(0), Prim::Way(1)], add_intersections);
        assert_eq!(d.ways[0].nodes.len(), 3);
        assert_eq!(d.ways[0].nodes[1], d.ways[1].nodes[1]);
    }

    #[test]
    fn split_area_between_two_nodes() {
        let mut d = ds(&format!(
            "{}{}{}{}{}{}{}",
            nd(1, 0.0, 0.0), nd(2, 0.0, 0.01), nd(3, 0.0, 0.02), nd(4, 0.01, 0.02), nd(5, 0.01, 0.01), nd(6, 0.01, 0.0),
            way(10, &[1, 2, 3, 4, 5, 6, 1], "<tag k='building' v='yes'/>")
        ));
        run(&mut d, &[Prim::Way(0), Prim::Node(1), Prim::Node(4)], split_object);
        assert_eq!(d.ways.len(), 2);
        assert!(d.ways.iter().all(|w| w.is_closed() && w.nodes.len() == 5));
        assert_eq!(d.tag(Prim::Way(1), "building"), Some("yes"));
    }

    #[test]
    fn terrace_and_reverse() {
        let mut d = ds(&format!("{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.0, 0.003), nd(3, 0.001, 0.003), nd(4, 0.001, 0.0), way(10, &[1, 2, 3, 4, 1], "<tag k='building' v='house'/>")));
        run(&mut d, &[Prim::Way(0)], |e, s| terrace(e, s, 3, Some((2, 2)), Some("Rue A")));
        assert_eq!(d.ways.len(), 3);
        let nums: Vec<&str> = (0..3).map(|w| d.tag(Prim::Way(w), "addr:housenumber").unwrap()).collect();
        assert_eq!(nums, ["2", "4", "6"]);
        run(&mut d, &[Prim::Way(0), Prim::Way(1), Prim::Way(2)], reverse_terrace);
        assert_eq!(d.tag(Prim::Way(0), "addr:housenumber"), Some("6"));
        assert_eq!(d.tag(Prim::Way(2), "addr:street"), Some("Rue A"));
    }

    #[test]
    fn replace_keeps_old_id() {
        let mut d = ds(&format!("{}{}{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.0, 0.001), nd(3, 0.001, 0.0), nd(4, 0.001, 0.001), way(10, &[1, 2], "<tag k='highway' v='path'/>"), way(-5, &[3, 4], "<tag k='surface' v='dirt'/>")));
        let new = way_of(&d, -5);
        run(&mut d, &[Prim::Way(0), Prim::Way(new)], replace_geometry);
        let w = way_of(&d, 10);
        assert_eq!(d.ways[w as usize].nodes, vec![2, 3]);
        assert_eq!(d.tag(Prim::Way(w), "surface"), Some("dirt"));
        assert!(!d.is_live(Prim::Way(new)) && !d.is_live(Prim::Node(0)));
    }

    #[test]
    fn extract_and_disconnect() {
        let mut d = ds(&format!("{}{}{}{}", nd(1, 0.0, 0.0), nd(2, 0.0, 0.001), nd(3, 0.0, 0.002), way(10, &[1, 2, 3], "")));
        run(&mut d, &[Prim::Node(1)], extract_node);
        assert!(!d.ways[0].nodes.contains(&1) && d.ways[0].nodes.len() == 3);
        let mid = d.ways[0].nodes[1];
        run(&mut d, &[Prim::Node(mid)], disconnect);
        assert_eq!(d.ways[0].nodes, vec![0, 2]);
    }
}
