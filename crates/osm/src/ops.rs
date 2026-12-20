//! Editing actions. Each takes an open `Edit` (the caller commits it, one undo step per action) and returns
//! a user-facing error when the selection does not fit.

use crate::*;
use std::f64::consts::TAU;

pub type R = Result<(), String>;

pub(crate) fn ring(w: &Way) -> &[u32] {
    if w.is_closed() { &w.nodes[..w.nodes.len() - 1] } else { &w.nodes }
}

pub(crate) fn sel_ways(ds: &DataSet, sel: &[Prim]) -> Vec<u32> {
    sel.iter().filter_map(|p| if let Prim::Way(w) = *p { Some(w) } else { None }).filter(|&w| !ds.ways[w as usize].meta.deleted).collect()
}

pub(crate) fn sel_nodes(ds: &DataSet, sel: &[Prim]) -> Vec<u32> {
    sel.iter().filter_map(|p| if let Prim::Node(n) = *p { Some(n) } else { None }).filter(|&n| !ds.nodes[n as usize].meta.deleted).collect()
}

/// Way node list after replacing nodes with `map` (None = remove), dropping consecutive repeats.
/// Returns None when the way no longer has 2 distinct nodes.
pub(crate) fn remap(w: &Way, map: impl Fn(u32) -> Option<u32>) -> Option<Vec<u32>> {
    let closed = w.is_closed();
    let mut out: Vec<u32> = Vec::with_capacity(w.nodes.len());
    for &n in ring(w) {
        if let Some(m) = map(n) {
            if out.last() != Some(&m) {
                out.push(m);
            }
        }
    }
    if closed {
        while out.len() > 1 && out.first() == out.last() {
            out.pop();
        }
        if out.len() >= 3 {
            out.push(out[0]);
        }
    }
    (out.len() >= 2).then_some(out)
}

pub(crate) fn rel_member_replace(e: &mut Edit, from: Prim, to: Option<Prim>) {
    let rels = e.ds().parent_rels(from);
    rel_member_replace_in(e, from, to, &rels);
}

/// `rel_member_replace` limited to `rels`, the relations known to hold `from` (see `member_index`).
fn rel_member_replace_in(e: &mut Edit, from: Prim, to: Option<Prim>, rels: &[u32]) {
    let (kind, id) = (from.kind(), e.ds().meta(from).id);
    let to_id = to.map(|t| e.ds().meta(t).id);
    for &r in rels {
        let rel = &e.ds().rels[r as usize];
        if rel.meta.deleted || !rel.members.iter().any(|m| m.kind == kind && m.id == id) {
            continue;
        }
        let mut ms = rel.members.clone();
        let has_to = to_id.is_some_and(|t| ms.iter().any(|m| m.kind == kind && m.id == t));
        match to_id {
            Some(t) if !has_to => ms.iter_mut().filter(|m| m.kind == kind && m.id == id).for_each(|m| m.id = t),
            _ => ms.retain(|m| !(m.kind == kind && m.id == id)),
        }
        if ms.is_empty() {
            e.delete(Prim::Rel(r));
        } else {
            e.set_members(r, ms);
        }
    }
}

/// Member (kind, id) -> live relations holding it, built once instead of scanning every relation per object.
fn member_index(ds: &DataSet) -> AHashMap<(Kind, i64), Vec<u32>> {
    let mut idx: AHashMap<(Kind, i64), Vec<u32>> = AHashMap::new();
    for (r, rel) in ds.rels.iter().enumerate().filter(|(_, r)| !r.meta.deleted) {
        for m in &rel.members {
            let v = idx.entry((m.kind, m.id)).or_default();
            if v.last() != Some(&(r as u32)) {
                v.push(r as u32);
            }
        }
    }
    idx
}

/// Deletes the selection and what only it used: untagged nodes of deleted ways, ways left with
/// fewer than 2 nodes, empty relations. Removes deleted members from relations.
pub fn delete(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let mut gone: AHashSet<Prim> = sel.iter().copied().filter(|&p| ds.is_live(p)).collect();
    if gone.is_empty() {
        return Err("Rien à supprimer".into());
    }
    let idx = member_index(ds);
    let none: Vec<u32> = Vec::new();
    let rels_of = |ds: &DataSet, p: Prim| idx.get(&(p.kind(), ds.meta(p).id)).unwrap_or(&none);
    let in_rel = |ds: &DataSet, p: Prim| rels_of(ds, p).iter().any(|&r| !ds.rels[r as usize].meta.deleted);
    for w in sel_ways(ds, sel) {
        for &n in &ds.ways[w as usize].nodes {
            let p = Prim::Node(n);
            if ds.tags(p).is_empty() && ds.parent_ways(n).iter().all(|x| gone.contains(&Prim::Way(*x))) && !in_rel(ds, p) {
                gone.insert(p);
            }
        }
    }
    let nodes: Vec<u32> = gone.iter().filter_map(|p| if let Prim::Node(n) = *p { Some(n) } else { None }).collect();
    let mut touched: AHashSet<u32> = AHashSet::new();
    for &n in &nodes {
        touched.extend(e.ds().parent_ways(n).into_iter().filter(|w| !gone.contains(&Prim::Way(*w))));
    }
    for w in touched {
        match remap(&e.ds().ways[w as usize], |n| (!gone.contains(&Prim::Node(n))).then_some(n)) {
            Some(nodes) => e.set_way_nodes(w, nodes),
            None => {
                let rest: Vec<u32> = e.ds().ways[w as usize].nodes.clone();
                gone.insert(Prim::Way(w));
                let rels = rels_of(e.ds(), Prim::Way(w)).clone();
                rel_member_replace_in(e, Prim::Way(w), None, &rels);
                e.delete(Prim::Way(w));
                for n in rest {
                    let p = Prim::Node(n);
                    if !gone.contains(&p) && e.ds().tags(p).is_empty() && e.ds().parent_ways(n).is_empty() && !in_rel(e.ds(), p) {
                        gone.insert(p);
                    }
                }
            }
        }
    }
    let mut order: Vec<Prim> = gone.into_iter().collect();
    order.sort(); // nodes, then ways, then relations
    for &p in order.iter().rev() {
        if e.ds().is_live(p) {
            let rels = rels_of(e.ds(), p).clone();
            rel_member_replace_in(e, p, None, &rels);
            e.delete(p);
        }
    }
    Ok(())
}

fn rot(p: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

/// Q: makes every corner of each selected way a right angle (or straight).
pub fn orthogonalize(e: &mut Edit, sel: &[Prim]) -> R {
    let ways = sel_ways(e.ds(), sel);
    if ways.is_empty() {
        return Err("Sélectionnez une ou plusieurs ways".into());
    }
    for w in ways {
        let way = e.ds().ways[w as usize].clone();
        let closed = way.is_closed();
        let ids = ring(&way).to_vec();
        let n = ids.len();
        if n < 3 {
            return Err("Une way à orthogonaliser a besoin d'au moins 3 nœuds".into());
        }
        let pts: Vec<[f64; 2]> = ids.iter().map(|&i| e.ds().nodes[i as usize].pos).collect();
        let c = pts.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n as f64, a[1] + p[1] / n as f64]);
        let m = if closed { n } else { n - 1 };
        let edge = |q: &[[f64; 2]], i: usize| (q[i], q[(i + 1) % n]);
        let (mut sx, mut sy) = (0.0, 0.0);
        for i in 0..m {
            let (a, b) = edge(&pts, i);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let (l, ang) = (dx.hypot(dy), dy.atan2(dx));
            sx += l * (4.0 * ang).cos();
            sy += l * (4.0 * ang).sin();
        }
        let th = sy.atan2(sx) / 4.0;
        let mut q: Vec<[f64; 2]> = pts.iter().map(|p| rot([p[0] - c[0], p[1] - c[1]], -th)).collect();
        let horiz: Vec<bool> = (0..m).map(|i| {
            let (a, b) = edge(&q, i);
            (b[0] - a[0]).abs() >= (b[1] - a[1]).abs()
        }).collect();
        let start = if closed {
            match (0..m).find(|&i| horiz[i] != horiz[(i + m - 1) % m]) {
                Some(s) => s,
                None => return Err("La way est déjà droite".into()),
            }
        } else {
            0
        };
        // runs of consecutive edges of the same direction: (horizontal?, edges)
        let mut runs: Vec<(bool, Vec<usize>)> = Vec::new();
        for k in 0..m {
            let i = (start + k) % m;
            match runs.last_mut() {
                Some(r) if r.0 == horiz[i] => r.1.push(i),
                _ => runs.push((horiz[i], vec![i])),
            }
        }
        let mut fix_x: Vec<Option<f64>> = vec![None; n];
        let mut fix_y: Vec<Option<f64>> = vec![None; n];
        for (h, edges) in &runs {
            let (mut sum, mut tot) = (0.0, 0.0);
            for &i in edges {
                let (a, b) = edge(&q, i);
                let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
                let v = if *h { (a[1] + b[1]) / 2.0 } else { (a[0] + b[0]) / 2.0 };
                sum += v * l;
                tot += l;
            }
            let v = sum / tot;
            for &i in edges {
                for j in [i, (i + 1) % n] {
                    if *h { fix_y[j] = Some(v) } else { fix_x[j] = Some(v) }
                }
            }
        }
        for j in 0..n {
            if let Some(x) = fix_x[j] {
                q[j][0] = x;
            }
            if let Some(y) = fix_y[j] {
                q[j][1] = y;
            }
        }
        for (j, &id) in ids.iter().enumerate() {
            let p = rot(q[j], th);
            e.move_node(id, [p[0] + c[0], p[1] + c[1]]);
        }
    }
    Ok(())
}

/// O: places the nodes of a closed way evenly on a circle.
pub fn circle(e: &mut Edit, sel: &[Prim]) -> R {
    let ways = sel_ways(e.ds(), sel);
    let [w] = ways[..] else { return Err("Sélectionnez une way fermée".into()) };
    let way = e.ds().ways[w as usize].clone();
    if !way.is_closed() {
        return Err("Sélectionnez une way fermée".into());
    }
    let ids = ring(&way).to_vec();
    let pts: Vec<[f64; 2]> = ids.iter().map(|&i| e.ds().nodes[i as usize].pos).collect();
    let n = pts.len();
    let (mut a2, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        let cr = p[0] * q[1] - q[0] * p[1];
        a2 += cr;
        cx += (p[0] + q[0]) * cr;
        cy += (p[1] + q[1]) * cr;
    }
    let c = if a2.abs() < 1e-9 { pts.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n as f64, a[1] + p[1] / n as f64]) } else { [cx / (3.0 * a2), cy / (3.0 * a2)] };
    let r = pts.iter().map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).sum::<f64>() / n as f64;
    let a0 = (pts[0][1] - c[1]).atan2(pts[0][0] - c[0]);
    let dir = if a2 >= 0.0 { 1.0 } else { -1.0 };
    for (i, &id) in ids.iter().enumerate() {
        let a = a0 + dir * TAU * i as f64 / n as f64;
        e.move_node(id, [c[0] + r * a.cos(), c[1] + r * a.sin()]);
    }
    Ok(())
}

/// L: puts the selected nodes (or the nodes of the selected way) on the line through the two farthest ones.
pub fn align_line(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let mut ids = sel_nodes(ds, sel);
    if ids.len() < 3 {
        if let [w] = sel_ways(ds, sel)[..] {
            ids = ring(&ds.ways[w as usize]).to_vec();
        }
    }
    if ids.len() < 3 {
        return Err("Sélectionnez au moins 3 nœuds ou une way".into());
    }
    let pts: Vec<[f64; 2]> = ids.iter().map(|&i| ds.nodes[i as usize].pos).collect();
    let (mut best, mut ab) = (-1.0, (0, 1));
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            let d = (pts[i][0] - pts[j][0]).hypot(pts[i][1] - pts[j][1]);
            if d > best {
                best = d;
                ab = (i, j);
            }
        }
    }
    let (a, b) = (pts[ab.0], pts[ab.1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    if l2 == 0.0 {
        return Err("Les nœuds sont confondus".into());
    }
    for (k, &id) in ids.iter().enumerate() {
        let p = pts[k];
        let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2;
        e.move_node(id, [a[0] + t * dx, a[1] + t * dy]);
    }
    Ok(())
}

/// R: reverses the node order of the selected ways.
pub fn reverse(e: &mut Edit, sel: &[Prim]) -> R {
    let ways = sel_ways(e.ds(), sel);
    if ways.is_empty() {
        return Err("Sélectionnez une ou plusieurs ways".into());
    }
    for w in ways {
        let mut nodes = e.ds().ways[w as usize].nodes.clone();
        nodes.reverse();
        e.set_way_nodes(w, nodes);
    }
    Ok(())
}

/// P: splits a way at the selected node(s). Each new part gets the tags and the relation memberships.
pub fn split(e: &mut Edit, sel: &[Prim]) -> R {
    let ds = e.ds();
    let nodes = sel_nodes(ds, sel);
    if nodes.is_empty() {
        return Err("Sélectionnez le ou les nœuds où couper".into());
    }
    let chosen = sel_ways(ds, sel);
    let mut cands: Vec<u32> = nodes.iter().flat_map(|&n| ds.parent_ways(n)).filter(|w| chosen.is_empty() || chosen.contains(w)).collect();
    cands.sort_unstable();
    cands.dedup();
    cands.retain(|&w| {
        let way = &ds.ways[w as usize];
        let interior = |n: &u32| if way.is_closed() { way.nodes.contains(n) } else { way.nodes[1..way.nodes.len() - 1].contains(n) };
        let k = nodes.iter().filter(|n| interior(n)).count();
        if way.is_closed() { k >= 2 } else { k >= 1 }
    });
    let w = match cands[..] {
        [w] => w,
        [] => return Err("Aucune way à couper à ce(s) nœud(s) (une way fermée demande 2 nœuds)".into()),
        _ => return Err("Plusieurs ways passent par ce nœud : sélectionnez aussi la way à couper".into()),
    };
    let way = ds.ways[w as usize].clone();
    let mut list = way.nodes.clone();
    if way.is_closed() {
        let s = list.iter().position(|n| nodes.contains(n)).unwrap();
        list.pop();
        list.rotate_left(s);
        list.push(list[0]);
    }
    let mut parts: Vec<Vec<u32>> = vec![vec![list[0]]];
    for (i, &n) in list.iter().enumerate().skip(1) {
        parts.last_mut().unwrap().push(n);
        if i + 1 < list.len() && nodes.contains(&n) {
            parts.push(vec![n]);
        }
    }
    let keep = (0..parts.len()).max_by_key(|&i| parts[i].len()).unwrap();
    let rels = e.ds().parent_rels(Prim::Way(w));
    let wid = way.meta.id;
    let mut new_ids = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if i == keep {
            e.set_way_nodes(w, p.clone());
        } else {
            let nw = e.add_way(p.clone(), way.tags.clone());
            new_ids.push(e.ds().ways[nw as usize].meta.id);
        }
    }
    for r in rels {
        let mut ms = Vec::new();
        for m in &e.ds().rels[r as usize].members {
            ms.push(m.clone());
            if m.kind == Kind::Way && m.id == wid {
                ms.extend(new_ids.iter().map(|&id| Member { kind: Kind::Way, id, role: m.role }));
            }
        }
        e.set_members(r, ms);
    }
    Ok(())
}

/// Union of the tags of `prims`; differing values are joined with ';' (as JOSM proposes).
pub fn merged_tags(e: &mut Edit, prims: &[Prim]) -> Tags {
    let mut out: Vec<(Sym, Vec<Sym>)> = Vec::new();
    for &p in prims {
        for &(k, v) in &e.ds().tags(p).0 {
            match out.iter_mut().find(|x| x.0 == k) {
                Some(x) if !x.1.contains(&v) => x.1.push(v),
                Some(_) => {}
                None => out.push((k, vec![v])),
            }
        }
    }
    let pairs: Vec<(Sym, Sym)> = out
        .into_iter()
        .map(|(k, vs)| {
            if vs.len() == 1 {
                (k, vs[0])
            } else {
                let joined = vs.iter().map(|&v| e.ds().strings.str(v)).collect::<Vec<_>>().join(";");
                (k, e.ds.strings.intern(&joined))
            }
        })
        .collect();
    Tags(pairs)
}

fn oldest(ds: &DataSet, ps: &[Prim]) -> Prim {
    *ps.iter().filter(|p| ds.meta(**p).id > 0).min_by_key(|p| ds.meta(**p).id).unwrap_or(&ps[0])
}

/// C: joins ways that share end nodes into one (kept on the oldest way).
pub fn combine(e: &mut Edit, sel: &[Prim]) -> R {
    let ways = sel_ways(e.ds(), sel);
    if ways.len() < 2 {
        return Err("Sélectionnez au moins 2 ways".into());
    }
    let ds = e.ds();
    let mut rest: Vec<u32> = ways[1..].to_vec();
    let mut chain = ds.ways[ways[0] as usize].nodes.clone();
    while !rest.is_empty() {
        let found = rest.iter().enumerate().find_map(|(i, &w)| {
            let n = &ds.ways[w as usize].nodes;
            let (f, l) = (n[0], *n.last().unwrap());
            let (cf, cl) = (chain[0], *chain.last().unwrap());
            if f == cl {
                Some((i, n[1..].to_vec(), true))
            } else if l == cl {
                Some((i, n[..n.len() - 1].iter().rev().copied().collect(), true))
            } else if l == cf {
                Some((i, n[..n.len() - 1].to_vec(), false))
            } else if f == cf {
                Some((i, n[1..].iter().rev().copied().collect(), false))
            } else {
                None
            }
        });
        let Some((i, part, at_end)) = found else { return Err("Ces ways ne se suivent pas (extrémités non communes)".into()) };
        if at_end {
            chain.extend(part);
        } else {
            let mut c = part;
            c.extend(chain);
            chain = c;
        }
        rest.remove(i);
    }
    let prims: Vec<Prim> = ways.iter().map(|&w| Prim::Way(w)).collect();
    let target = oldest(e.ds(), &prims);
    let tags = merged_tags(e, &prims);
    let Prim::Way(t) = target else { unreachable!() };
    e.set_way_nodes(t, chain);
    e.set_tags(target, tags);
    for p in prims.into_iter().filter(|&p| p != target) {
        rel_member_replace(e, p, Some(target));
        e.delete(p);
    }
    Ok(())
}

/// M: merges the selected nodes into the oldest one, placed at the last selected node.
pub fn merge_nodes(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    if nodes.len() < 2 {
        return Err("Sélectionnez au moins 2 nœuds".into());
    }
    let prims: Vec<Prim> = nodes.iter().map(|&n| Prim::Node(n)).collect();
    let target = oldest(e.ds(), &prims);
    let Prim::Node(t) = target else { unreachable!() };
    let pos = e.ds().nodes[*nodes.last().unwrap() as usize].pos;
    let tags = merged_tags(e, &prims);
    let mut ways: Vec<u32> = nodes.iter().flat_map(|&n| e.ds().parent_ways(n)).collect();
    ways.sort_unstable();
    ways.dedup();
    for w in ways {
        match remap(&e.ds().ways[w as usize], |n| Some(if nodes.contains(&n) { t } else { n })) {
            Some(list) => e.set_way_nodes(w, list),
            None => {
                rel_member_replace(e, Prim::Way(w), None);
                e.delete(Prim::Way(w));
            }
        }
    }
    e.move_node(t, pos);
    e.set_tags(target, tags);
    for p in prims.into_iter().filter(|&p| p != target) {
        rel_member_replace(e, p, Some(target));
        e.delete(p);
    }
    Ok(())
}

/// J: inserts each selected node into the way segments passing within `tol` (Mercator metres).
pub fn join_node_to_way(e: &mut Edit, sel: &[Prim], tol: f64) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    if nodes.is_empty() {
        return Err("Sélectionnez un nœud".into());
    }
    let mut done = false;
    for n in nodes {
        let p = e.ds().nodes[n as usize].pos;
        let cands: Vec<u32> = e.ds().query([p[0] - tol, p[1] - tol, p[0] + tol, p[1] + tol]).filter_map(|x| if let Prim::Way(w) = x { Some(w) } else { None }).collect();
        for w in cands {
            let way = &e.ds().ways[w as usize];
            let mut list = way.nodes.clone();
            let mut i = 0;
            let mut changed = false;
            while i + 1 < list.len() {
                let (a, b) = (list[i], list[i + 1]);
                if a != n && b != n {
                    let (d, t) = seg_dist(p, e.ds().nodes[a as usize].pos, e.ds().nodes[b as usize].pos);
                    if d <= tol && t > 0.0 && t < 1.0 {
                        list.insert(i + 1, n);
                        changed = true;
                        i += 1;
                    }
                }
                i += 1;
            }
            if changed {
                e.set_way_nodes(w, list);
                done = true;
            }
        }
    }
    if done { Ok(()) } else { Err("Aucune way assez proche du nœud".into()) }
}

/// G: gives each way but the first its own copy of the selected node(s).
pub fn unglue(e: &mut Edit, sel: &[Prim]) -> R {
    let nodes = sel_nodes(e.ds(), sel);
    let mut done = false;
    for n in nodes {
        let ways = e.ds().parent_ways(n);
        let pos = e.ds().nodes[n as usize].pos;
        for &w in ways.iter().skip(1) {
            let copy = e.add_node(pos, Tags::default());
            let list = e.ds().ways[w as usize].nodes.iter().map(|&x| if x == n { copy } else { x }).collect();
            e.set_way_nodes(w, list);
            done = true;
        }
    }
    if done { Ok(()) } else { Err("Sélectionnez un nœud partagé par plusieurs ways".into()) }
}

fn dp(pts: &[[f64; 2]], keep: &mut [bool], a: usize, b: usize, tol: f64) {
    if b <= a + 1 {
        return;
    }
    let (mut far, mut dmax) = (a, -1.0);
    for i in a + 1..b {
        let d = seg_dist(pts[i], pts[a], pts[b]).0;
        if d > dmax {
            dmax = d;
            far = i;
        }
    }
    if dmax > tol || keep[far] {
        keep[far] = true;
        dp(pts, keep, a, far, tol);
        dp(pts, keep, far, b, tol);
    }
}

/// Shift+Y: removes nodes that deviate less than `metres` from the simplified line (Douglas–Peucker).
/// Tagged nodes and junctions are kept.
pub fn simplify(e: &mut Edit, sel: &[Prim], metres: f64) -> R {
    let ways = sel_ways(e.ds(), sel);
    if ways.is_empty() {
        return Err("Sélectionnez une ou plusieurs ways".into());
    }
    let mut removed: Vec<u32> = Vec::new();
    for w in ways {
        let way = e.ds().ways[w as usize].clone();
        let list = &way.nodes;
        if list.len() < 3 {
            continue;
        }
        let pts: Vec<[f64; 2]> = list.iter().map(|&n| e.ds().nodes[n as usize].pos).collect();
        let tol = metres * merc_scale(pts[0]);
        let mut keep: Vec<bool> = list.iter().map(|&n| !e.ds().nodes[n as usize].tags.is_empty() || e.ds().node_use(n) > 1).collect();
        let last = list.len() - 1;
        keep[0] = true;
        keep[last] = true;
        if way.is_closed() {
            // second anchor: the node farthest from the first, so the ring cannot collapse
            let far = (1..last).max_by(|&i, &j| {
                let d = |k: usize| (pts[k][0] - pts[0][0]).hypot(pts[k][1] - pts[0][1]);
                d(i).total_cmp(&d(j))
            }).unwrap();
            keep[far] = true;
            dp(&pts, &mut keep, 0, far, tol);
            dp(&pts, &mut keep, far, last, tol);
        } else {
            dp(&pts, &mut keep, 0, last, tol);
        }
        let new: Vec<u32> = list.iter().zip(&keep).filter(|x| *x.1).map(|x| *x.0).collect();
        if new.len() < list.len() {
            removed.extend(list.iter().zip(&keep).filter(|x| !*x.1).map(|x| *x.0));
            e.set_way_nodes(w, new);
        }
    }
    if removed.is_empty() {
        return Err("Rien à simplifier".into());
    }
    for n in removed {
        if e.ds().parent_ways(n).is_empty() && e.ds().parent_rels(Prim::Node(n)).is_empty() {
            e.delete(Prim::Node(n));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(ds: &mut DataSet, pts: &[[f64; 2]]) -> u32 {
        let mut e = ds.edit();
        let mut ids: Vec<u32> = pts.iter().map(|&p| e.add_node(p, Tags::default())).collect();
        ids.push(ids[0]);
        let w = e.add_way(ids, Tags::default());
        e.commit("add");
        w
    }

    fn line(ds: &mut DataSet, pts: &[[f64; 2]]) -> u32 {
        let mut e = ds.edit();
        let ids: Vec<u32> = pts.iter().map(|&p| e.add_node(p, Tags::default())).collect();
        let w = e.add_way(ids, Tags::default());
        e.commit("add");
        w
    }

    fn run(ds: &mut DataSet, f: impl FnOnce(&mut Edit) -> R) -> R {
        let mut e = ds.edit();
        let r = f(&mut e);
        e.commit("op");
        r
    }

    #[test]
    fn delete_removes_members_and_empty_relations() {
        let mut ds = DataSet::new();
        let a = line(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let b = line(&mut ds, &[[0.0, 1.0], [1.0, 1.0]]);
        let (ia, ib) = (ds.ways[a as usize].meta.id, ds.ways[b as usize].meta.id);
        let mut e = ds.edit();
        let role = e.intern("outer");
        let both = e.add_rel(vec![Member { kind: Kind::Way, id: ia, role }, Member { kind: Kind::Way, id: ib, role }], Tags::default());
        let only_a = e.add_rel(vec![Member { kind: Kind::Way, id: ia, role }], Tags::default());
        e.commit("rels");
        run(&mut ds, |e| delete(e, &[Prim::Way(a)])).unwrap();
        assert_eq!(ds.rels[both as usize].members.iter().map(|m| m.id).collect::<Vec<_>>(), vec![ib]);
        assert!(ds.rels[only_a as usize].meta.deleted);
        assert!(ds.ways[a as usize].meta.deleted && !ds.ways[b as usize].meta.deleted);
        // the deleted way's untagged nodes go with it
        assert!(ds.nodes.iter().filter(|n| n.meta.deleted).count() == 2);
    }

    #[test]
    fn orthogonalize_makes_right_angles() {
        let mut ds = DataSet::new();
        let w = square(&mut ds, &[[0.0, 0.0], [10.0, 0.5], [10.3, 9.0], [-0.4, 10.0]]);
        run(&mut ds, |e| orthogonalize(e, &[Prim::Way(w)])).unwrap();
        let p: Vec<[f64; 2]> = ds.ways[w as usize].nodes[..4].iter().map(|&n| ds.nodes[n as usize].pos).collect();
        for i in 0..4 {
            let (a, b, c) = (p[i], p[(i + 1) % 4], p[(i + 2) % 4]);
            let dot = (a[0] - b[0]) * (c[0] - b[0]) + (a[1] - b[1]) * (c[1] - b[1]);
            assert!(dot.abs() < 1e-6, "corner {i} not square: {dot}");
        }
    }

    #[test]
    fn split_and_combine_roundtrip() {
        let mut ds = DataSet::new();
        let w = line(&mut ds, &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]]);
        let mid = ds.ways[w as usize].nodes[2];
        run(&mut ds, |e| split(e, &[Prim::Node(mid)])).unwrap();
        let live: Vec<u32> = (0..ds.ways.len() as u32).filter(|&i| ds.is_live(Prim::Way(i))).collect();
        assert_eq!(live.len(), 2);
        assert_eq!(ds.ways[w as usize].nodes.len(), 3);
        run(&mut ds, |e| combine(e, &[Prim::Way(live[1]), Prim::Way(live[0])])).unwrap();
        let live: Vec<u32> = (0..ds.ways.len() as u32).filter(|&i| ds.is_live(Prim::Way(i))).collect();
        assert_eq!(live.len(), 1);
        assert_eq!(ds.ways[live[0] as usize].nodes.len(), 4);
    }

    #[test]
    fn delete_way_takes_its_orphan_nodes() {
        let mut ds = DataSet::new();
        let a = line(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let shared = ds.ways[a as usize].nodes[1];
        let mut e = ds.edit();
        let c = e.add_node([2.0, 0.0], Tags::default());
        let b = e.add_way(vec![shared, c], Tags::default());
        e.commit("add");
        run(&mut ds, |e| delete(e, &[Prim::Way(a)])).unwrap();
        assert!(!ds.is_live(Prim::Node(ds.ways[a as usize].nodes[0])));
        assert!(ds.is_live(Prim::Node(shared)));
        // deleting a node of a 2-node way deletes the way
        run(&mut ds, |e| delete(e, &[Prim::Node(c)])).unwrap();
        assert!(!ds.is_live(Prim::Way(b)));
        assert!(!ds.is_live(Prim::Node(shared)));
    }

    #[test]
    fn merge_and_unglue() {
        let mut ds = DataSet::new();
        let a = line(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let b = line(&mut ds, &[[1.0, 0.1], [2.0, 0.0]]);
        let (na, nb) = (ds.ways[a as usize].nodes[1], ds.ways[b as usize].nodes[0]);
        run(&mut ds, |e| merge_nodes(e, &[Prim::Node(na), Prim::Node(nb)])).unwrap();
        assert_eq!(ds.ways[b as usize].nodes[0], ds.ways[a as usize].nodes[1]);
        let j = ds.ways[a as usize].nodes[1];
        assert_eq!(ds.node_use(j), 2);
        run(&mut ds, |e| unglue(e, &[Prim::Node(j)])).unwrap();
        assert_eq!(ds.node_use(j), 1);
    }

    #[test]
    fn simplify_drops_collinear() {
        let mut ds = DataSet::new();
        let w = line(&mut ds, &[[0.0, 0.0], [1.0, 0.01], [2.0, 0.0], [3.0, 5.0]]);
        run(&mut ds, |e| simplify(e, &[Prim::Way(w)], 0.5)).unwrap();
        assert_eq!(ds.ways[w as usize].nodes.len(), 3);
    }
}
