//! Editing actions. Each takes an open `Edit` (the caller commits it, one undo step per action) and returns
//! a user-facing error when the selection does not fit.

use crate::*;
use std::f64::consts::TAU;

pub type R = Result<(), String>;

/// The way's nodes without the closing repeat of a closed way.
pub(crate) fn ring_nodes(way: &Way) -> &[u32] {
    if way.is_closed() { &way.nodes[..way.nodes.len() - 1] } else { &way.nodes }
}

pub(crate) fn selected_ways(ds: &DataSet, selection: &[Prim]) -> Vec<u32> {
    selection
        .iter()
        .filter_map(|prim| if let Prim::Way(way_index) = *prim { Some(way_index) } else { None })
        .filter(|&way_index| !ds.ways[way_index as usize].meta.deleted)
        .collect()
}

pub(crate) fn selected_nodes(ds: &DataSet, selection: &[Prim]) -> Vec<u32> {
    selection
        .iter()
        .filter_map(|prim| if let Prim::Node(node_index) = *prim { Some(node_index) } else { None })
        .filter(|&node_index| !ds.nodes[node_index as usize].meta.deleted)
        .collect()
}

/// Way node list after replacing nodes with `replacement` (None = remove), dropping consecutive repeats.
/// Returns None when the way no longer has 2 distinct nodes.
pub(crate) fn remap_way_nodes(way: &Way, replacement: impl Fn(u32) -> Option<u32>) -> Option<Vec<u32>> {
    let closed = way.is_closed();
    let mut remapped: Vec<u32> = Vec::with_capacity(way.nodes.len());
    for &node in ring_nodes(way) {
        if let Some(new_node) = replacement(node) {
            if remapped.last() != Some(&new_node) {
                remapped.push(new_node);
            }
        }
    }
    if closed {
        while remapped.len() > 1 && remapped.first() == remapped.last() {
            remapped.pop();
        }
        if remapped.len() >= 3 {
            remapped.push(remapped[0]);
        }
    }
    (remapped.len() >= 2).then_some(remapped)
}

/// In every relation holding `from`, replaces it with `to`, or removes it when `to` is None or already a member.
/// Relations left empty are deleted.
pub(crate) fn replace_relation_member(edit: &mut Edit, from: Prim, to: Option<Prim>) {
    let relations = edit.ds().parent_rels(from);
    replace_relation_member_in(edit, from, to, &relations);
}

/// `replace_relation_member` limited to `relations`, the relations known to hold `from` (see `relations_by_member`).
fn replace_relation_member_in(edit: &mut Edit, from: Prim, to: Option<Prim>, relations: &[u32]) {
    let (kind, from_id) = (from.kind(), edit.ds().meta(from).id);
    let to_id = to.map(|target| edit.ds().meta(target).id);
    for &relation_index in relations {
        let relation = &edit.ds().rels[relation_index as usize];
        if relation.meta.deleted || !relation.members.iter().any(|member| member.kind == kind && member.id == from_id) {
            continue;
        }
        let mut members = relation.members.clone();
        let already_member = to_id.is_some_and(|target_id| members.iter().any(|member| member.kind == kind && member.id == target_id));
        match to_id {
            Some(target_id) if !already_member => {
                members.iter_mut().filter(|member| member.kind == kind && member.id == from_id).for_each(|member| member.id = target_id)
            }
            _ => members.retain(|member| !(member.kind == kind && member.id == from_id)),
        }
        if members.is_empty() {
            edit.delete(Prim::Rel(relation_index));
        } else {
            edit.set_members(relation_index, members);
        }
    }
}

/// Member (kind, id) -> live relations holding it, built once instead of scanning every relation per object.
fn relations_by_member(ds: &DataSet) -> AHashMap<(Kind, i64), Vec<u32>> {
    let mut index: AHashMap<(Kind, i64), Vec<u32>> = AHashMap::new();
    for (relation_index, relation) in ds.rels.iter().enumerate().filter(|(_, relation)| !relation.meta.deleted) {
        for member in &relation.members {
            let holders = index.entry((member.kind, member.id)).or_default();
            if holders.last() != Some(&(relation_index as u32)) {
                holders.push(relation_index as u32);
            }
        }
    }
    index
}

/// Deletes the selection and what only it used: untagged nodes of deleted ways, ways left with
/// fewer than 2 nodes, empty relations. Removes deleted members from relations.
pub fn delete(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let mut to_delete: AHashSet<Prim> = selection.iter().copied().filter(|&prim| ds.is_live(prim)).collect();
    if to_delete.is_empty() {
        return Err(i18n::tr!("Nothing to delete").into());
    }
    let member_index = relations_by_member(ds);
    let no_relations: Vec<u32> = Vec::new();
    let relations_of = |ds: &DataSet, prim: Prim| member_index.get(&(prim.kind(), ds.meta(prim).id)).unwrap_or(&no_relations);
    let in_live_relation =
        |ds: &DataSet, prim: Prim| relations_of(ds, prim).iter().any(|&relation_index| !ds.rels[relation_index as usize].meta.deleted);
    for way_index in selected_ways(ds, selection) {
        for &node_index in &ds.ways[way_index as usize].nodes {
            let node = Prim::Node(node_index);
            let only_in_deleted_ways = ds.parent_ways(node_index).iter().all(|&parent| to_delete.contains(&Prim::Way(parent)));
            if ds.tags(node).is_empty() && only_in_deleted_ways && !in_live_relation(ds, node) {
                to_delete.insert(node);
            }
        }
    }
    let deleted_nodes: Vec<u32> =
        to_delete.iter().filter_map(|prim| if let Prim::Node(node_index) = *prim { Some(node_index) } else { None }).collect();
    let mut shortened_ways: AHashSet<u32> = AHashSet::new();
    for &node_index in &deleted_nodes {
        shortened_ways.extend(edit.ds().parent_ways(node_index).into_iter().filter(|&way_index| !to_delete.contains(&Prim::Way(way_index))));
    }
    for way_index in shortened_ways {
        match remap_way_nodes(&edit.ds().ways[way_index as usize], |node| (!to_delete.contains(&Prim::Node(node))).then_some(node)) {
            Some(remaining_nodes) => edit.set_way_nodes(way_index, remaining_nodes),
            None => {
                let former_nodes: Vec<u32> = edit.ds().ways[way_index as usize].nodes.clone();
                to_delete.insert(Prim::Way(way_index));
                let relations = relations_of(edit.ds(), Prim::Way(way_index)).clone();
                replace_relation_member_in(edit, Prim::Way(way_index), None, &relations);
                edit.delete(Prim::Way(way_index));
                for node_index in former_nodes {
                    let node = Prim::Node(node_index);
                    let ds = edit.ds();
                    if !to_delete.contains(&node) && ds.tags(node).is_empty() && ds.parent_ways(node_index).is_empty() && !in_live_relation(ds, node) {
                        to_delete.insert(node);
                    }
                }
            }
        }
    }
    let mut deletion_order: Vec<Prim> = to_delete.into_iter().collect();
    deletion_order.sort(); // nodes, then ways, then relations; deleted in reverse so parents go first
    for &prim in deletion_order.iter().rev() {
        if edit.ds().is_live(prim) {
            let relations = relations_of(edit.ds(), prim).clone();
            replace_relation_member_in(edit, prim, None, &relations);
            edit.delete(prim);
        }
    }
    Ok(())
}

fn rotate(point: [f64; 2], angle: f64) -> [f64; 2] {
    let (sin, cos) = angle.sin_cos();
    [point[0] * cos - point[1] * sin, point[0] * sin + point[1] * cos]
}

fn centroid(points: &[[f64; 2]]) -> [f64; 2] {
    let count = points.len() as f64;
    points.iter().fold([0.0, 0.0], |sum, point| [sum[0] + point[0] / count, sum[1] + point[1] / count])
}

/// Q: makes every corner of each selected way a right angle (or straight).
pub fn orthogonalize(edit: &mut Edit, selection: &[Prim]) -> R {
    let ways = selected_ways(edit.ds(), selection);
    if ways.is_empty() {
        return Err(i18n::tr!("Select one or more ways").into());
    }
    for way_index in ways {
        let way = edit.ds().ways[way_index as usize].clone();
        let closed = way.is_closed();
        let node_ids = ring_nodes(&way).to_vec();
        let node_count = node_ids.len();
        if node_count < 3 {
            return Err(i18n::tr!("A way to orthogonalize needs at least 3 nodes").into());
        }
        let points: Vec<[f64; 2]> = node_ids.iter().map(|&node| edit.ds().nodes[node as usize].pos).collect();
        let center = centroid(&points);
        let edge_count = if closed { node_count } else { node_count - 1 };
        let edge = |corners: &[[f64; 2]], i: usize| (corners[i], corners[(i + 1) % node_count]);
        // Main direction: length-weighted mean of the edge angles taken modulo 90° (angle × 4 on the unit circle).
        let (mut sum_x, mut sum_y) = (0.0, 0.0);
        for i in 0..edge_count {
            let (start, end) = edge(&points, i);
            let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
            let (length, angle) = (dx.hypot(dy), dy.atan2(dx));
            sum_x += length * (4.0 * angle).cos();
            sum_y += length * (4.0 * angle).sin();
        }
        let main_angle = sum_y.atan2(sum_x) / 4.0;
        // Work in a frame where the main direction is the x axis.
        let mut aligned: Vec<[f64; 2]> =
            points.iter().map(|point| rotate([point[0] - center[0], point[1] - center[1]], -main_angle)).collect();
        let horizontal: Vec<bool> = (0..edge_count)
            .map(|i| {
                let (start, end) = edge(&aligned, i);
                (end[0] - start[0]).abs() >= (end[1] - start[1]).abs()
            })
            .collect();
        let first_edge = if closed {
            match (0..edge_count).find(|&i| horizontal[i] != horizontal[(i + edge_count - 1) % edge_count]) {
                Some(corner_edge) => corner_edge,
                None => return Err(i18n::tr!("The way is already straight").into()),
            }
        } else {
            0
        };
        // Runs of consecutive edges with the same direction: (horizontal, edge indices).
        let mut runs: Vec<(bool, Vec<usize>)> = Vec::new();
        for offset in 0..edge_count {
            let i = (first_edge + offset) % edge_count;
            match runs.last_mut() {
                Some(run) if run.0 == horizontal[i] => run.1.push(i),
                _ => runs.push((horizontal[i], vec![i])),
            }
        }
        // Each run becomes one straight line at the length-weighted mean of its edges' positions.
        let mut fixed_x: Vec<Option<f64>> = vec![None; node_count];
        let mut fixed_y: Vec<Option<f64>> = vec![None; node_count];
        for (is_horizontal, edges) in &runs {
            let (mut weighted_sum, mut total_length) = (0.0, 0.0);
            for &i in edges {
                let (start, end) = edge(&aligned, i);
                let length = (end[0] - start[0]).hypot(end[1] - start[1]).max(1e-9);
                let offset = if *is_horizontal { (start[1] + end[1]) / 2.0 } else { (start[0] + end[0]) / 2.0 };
                weighted_sum += offset * length;
                total_length += length;
            }
            let line_offset = weighted_sum / total_length;
            for &i in edges {
                for j in [i, (i + 1) % node_count] {
                    if *is_horizontal { fixed_y[j] = Some(line_offset) } else { fixed_x[j] = Some(line_offset) }
                }
            }
        }
        for j in 0..node_count {
            if let Some(x) = fixed_x[j] {
                aligned[j][0] = x;
            }
            if let Some(y) = fixed_y[j] {
                aligned[j][1] = y;
            }
        }
        for (j, &node) in node_ids.iter().enumerate() {
            let rotated_back = rotate(aligned[j], main_angle);
            edit.move_node(node, [rotated_back[0] + center[0], rotated_back[1] + center[1]]);
        }
    }
    Ok(())
}

/// O: places the nodes of a closed way evenly on a circle.
pub fn circle(edit: &mut Edit, selection: &[Prim]) -> R {
    let ways = selected_ways(edit.ds(), selection);
    let [way_index] = ways[..] else { return Err(i18n::tr!("Select a closed way").into()) };
    let way = edit.ds().ways[way_index as usize].clone();
    if !way.is_closed() {
        return Err(i18n::tr!("Select a closed way").into());
    }
    let node_ids = ring_nodes(&way).to_vec();
    let points: Vec<[f64; 2]> = node_ids.iter().map(|&node| edit.ds().nodes[node as usize].pos).collect();
    let count = points.len();
    // Polygon centroid (shoelace); falls back to the mean of the nodes for a degenerate ring.
    let (mut double_area, mut centroid_x, mut centroid_y) = (0.0, 0.0, 0.0);
    for i in 0..count {
        let (current, next) = (points[i], points[(i + 1) % count]);
        let cross = current[0] * next[1] - next[0] * current[1];
        double_area += cross;
        centroid_x += (current[0] + next[0]) * cross;
        centroid_y += (current[1] + next[1]) * cross;
    }
    let center = if double_area.abs() < 1e-9 {
        centroid(&points)
    } else {
        [centroid_x / (3.0 * double_area), centroid_y / (3.0 * double_area)]
    };
    let radius = points.iter().map(|point| (point[0] - center[0]).hypot(point[1] - center[1])).sum::<f64>() / count as f64;
    let first_angle = (points[0][1] - center[1]).atan2(points[0][0] - center[0]);
    let direction = if double_area >= 0.0 { 1.0 } else { -1.0 };
    for (i, &node) in node_ids.iter().enumerate() {
        let angle = first_angle + direction * TAU * i as f64 / count as f64;
        edit.move_node(node, [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]);
    }
    Ok(())
}

/// L: puts the selected nodes (or the nodes of the selected way) on the line through the two farthest ones.
pub fn align_line(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let mut node_ids = selected_nodes(ds, selection);
    if node_ids.len() < 3 {
        if let [way_index] = selected_ways(ds, selection)[..] {
            node_ids = ring_nodes(&ds.ways[way_index as usize]).to_vec();
        }
    }
    if node_ids.len() < 3 {
        return Err(i18n::tr!("Select at least 3 nodes or a way").into());
    }
    let points: Vec<[f64; 2]> = node_ids.iter().map(|&node| ds.nodes[node as usize].pos).collect();
    let (mut longest, mut farthest_pair) = (-1.0, (0, 1));
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let distance = (points[i][0] - points[j][0]).hypot(points[i][1] - points[j][1]);
            if distance > longest {
                longest = distance;
                farthest_pair = (i, j);
            }
        }
    }
    let (start, end) = (points[farthest_pair.0], points[farthest_pair.1]);
    let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
    let squared_length = dx * dx + dy * dy;
    if squared_length == 0.0 {
        return Err(i18n::tr!("The nodes are all at the same position").into());
    }
    for (k, &node) in node_ids.iter().enumerate() {
        let point = points[k];
        let along = ((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / squared_length;
        edit.move_node(node, [start[0] + along * dx, start[1] + along * dy]);
    }
    Ok(())
}

/// R: reverses the node order of the selected ways.
pub fn reverse(edit: &mut Edit, selection: &[Prim]) -> R {
    let ways = selected_ways(edit.ds(), selection);
    if ways.is_empty() {
        return Err(i18n::tr!("Select one or more ways").into());
    }
    for way_index in ways {
        let mut nodes = edit.ds().ways[way_index as usize].nodes.clone();
        nodes.reverse();
        edit.set_way_nodes(way_index, nodes);
    }
    Ok(())
}

/// P: splits a way at the selected node(s). Each new part gets the tags and the relation memberships.
pub fn split(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let split_nodes = selected_nodes(ds, selection);
    if split_nodes.is_empty() {
        return Err(i18n::tr!("Select the node(s) to split at").into());
    }
    let chosen_ways = selected_ways(ds, selection);
    let mut candidates: Vec<u32> = split_nodes
        .iter()
        .flat_map(|&node| ds.parent_ways(node))
        .filter(|way_index| chosen_ways.is_empty() || chosen_ways.contains(way_index))
        .collect();
    candidates.sort_unstable();
    candidates.dedup();
    candidates.retain(|&way_index| {
        let way = &ds.ways[way_index as usize];
        let is_interior =
            |node: &u32| if way.is_closed() { way.nodes.contains(node) } else { way.nodes[1..way.nodes.len() - 1].contains(node) };
        let interior_count = split_nodes.iter().filter(|node| is_interior(node)).count();
        if way.is_closed() { interior_count >= 2 } else { interior_count >= 1 }
    });
    let way_index = match candidates[..] {
        [way_index] => way_index,
        [] => return Err(i18n::tr!("No way to split at these nodes (a closed way needs 2 nodes)").into()),
        _ => return Err(i18n::tr!("Several ways pass through this node: also select the way to split").into()),
    };
    let way = ds.ways[way_index as usize].clone();
    let mut node_list = way.nodes.clone();
    if way.is_closed() {
        // Start the ring at a split node so that every part is a contiguous run.
        let first_split = node_list.iter().position(|node| split_nodes.contains(node)).unwrap();
        node_list.pop();
        node_list.rotate_left(first_split);
        node_list.push(node_list[0]);
    }
    let mut parts: Vec<Vec<u32>> = vec![vec![node_list[0]]];
    for (i, &node) in node_list.iter().enumerate().skip(1) {
        parts.last_mut().unwrap().push(node);
        if i + 1 < node_list.len() && split_nodes.contains(&node) {
            parts.push(vec![node]);
        }
    }
    // The longest part keeps the original way (and its history).
    let kept_part = (0..parts.len()).max_by_key(|&i| parts[i].len()).unwrap();
    let relations = edit.ds().parent_rels(Prim::Way(way_index));
    let original_id = way.meta.id;
    let mut new_way_ids = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i == kept_part {
            edit.set_way_nodes(way_index, part.clone());
        } else {
            let new_way = edit.add_way(part.clone(), way.tags.clone());
            new_way_ids.push(edit.ds().ways[new_way as usize].meta.id);
        }
    }
    for relation_index in relations {
        let mut members = Vec::new();
        for member in &edit.ds().rels[relation_index as usize].members {
            members.push(member.clone());
            if member.kind == Kind::Way && member.id == original_id {
                members.extend(new_way_ids.iter().map(|&id| Member { kind: Kind::Way, id, role: member.role }));
            }
        }
        edit.set_members(relation_index, members);
    }
    Ok(())
}

/// Union of the tags of `prims`; differing values are joined with ';' (as JOSM proposes).
pub fn merged_tags(edit: &mut Edit, prims: &[Prim]) -> Tags {
    let mut values_by_key: Vec<(Sym, Vec<Sym>)> = Vec::new();
    for &prim in prims {
        for &(key, value) in &edit.ds().tags(prim).0 {
            match values_by_key.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) if !entry.1.contains(&value) => entry.1.push(value),
                Some(_) => {}
                None => values_by_key.push((key, vec![value])),
            }
        }
    }
    let pairs: Vec<(Sym, Sym)> = values_by_key
        .into_iter()
        .map(|(key, values)| {
            if values.len() == 1 {
                (key, values[0])
            } else {
                let joined = values.iter().map(|&value| edit.ds().strings.str(value)).collect::<Vec<_>>().join(";");
                (key, edit.ds.strings.intern(&joined))
            }
        })
        .collect();
    Tags(pairs)
}

/// The primitive with the smallest positive (already uploaded) id, else the first one.
fn oldest_primitive(ds: &DataSet, prims: &[Prim]) -> Prim {
    *prims.iter().filter(|prim| ds.meta(**prim).id > 0).min_by_key(|prim| ds.meta(**prim).id).unwrap_or(&prims[0])
}

/// C: joins ways that share end nodes into one (kept on the oldest way).
pub fn combine(edit: &mut Edit, selection: &[Prim]) -> R {
    let ways = selected_ways(edit.ds(), selection);
    if ways.len() < 2 {
        return Err(i18n::tr!("Select at least 2 ways").into());
    }
    let ds = edit.ds();
    let mut remaining: Vec<u32> = ways[1..].to_vec();
    let mut chain = ds.ways[ways[0] as usize].nodes.clone();
    while !remaining.is_empty() {
        // (index in `remaining`, nodes to add, whether they go at the end of the chain)
        let found = remaining.iter().enumerate().find_map(|(i, &way_index)| {
            let nodes = &ds.ways[way_index as usize].nodes;
            let (way_first, way_last) = (nodes[0], *nodes.last().unwrap());
            let (chain_first, chain_last) = (chain[0], *chain.last().unwrap());
            if way_first == chain_last {
                Some((i, nodes[1..].to_vec(), true))
            } else if way_last == chain_last {
                Some((i, nodes[..nodes.len() - 1].iter().rev().copied().collect(), true))
            } else if way_last == chain_first {
                Some((i, nodes[..nodes.len() - 1].to_vec(), false))
            } else if way_first == chain_first {
                Some((i, nodes[1..].iter().rev().copied().collect(), false))
            } else {
                None
            }
        });
        let Some((i, part, at_end)) = found else {
            return Err(i18n::tr!("These ways do not connect end to end").into());
        };
        if at_end {
            chain.extend(part);
        } else {
            let mut prepended = part;
            prepended.extend(chain);
            chain = prepended;
        }
        remaining.remove(i);
    }
    let prims: Vec<Prim> = ways.iter().map(|&way_index| Prim::Way(way_index)).collect();
    let target = oldest_primitive(edit.ds(), &prims);
    let tags = merged_tags(edit, &prims);
    let Prim::Way(target_way) = target else { unreachable!() };
    edit.set_way_nodes(target_way, chain);
    edit.set_tags(target, tags);
    for prim in prims.into_iter().filter(|&prim| prim != target) {
        replace_relation_member(edit, prim, Some(target));
        edit.delete(prim);
    }
    Ok(())
}

/// M: merges the selected nodes into the oldest one, placed at the last selected node.
pub fn merge_nodes(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    if nodes.len() < 2 {
        return Err(i18n::tr!("Select at least 2 nodes").into());
    }
    let prims: Vec<Prim> = nodes.iter().map(|&node| Prim::Node(node)).collect();
    let target = oldest_primitive(edit.ds(), &prims);
    let Prim::Node(target_node) = target else { unreachable!() };
    let merged_position = edit.ds().nodes[*nodes.last().unwrap() as usize].pos;
    let tags = merged_tags(edit, &prims);
    let mut parent_ways: Vec<u32> = nodes.iter().flat_map(|&node| edit.ds().parent_ways(node)).collect();
    parent_ways.sort_unstable();
    parent_ways.dedup();
    for way_index in parent_ways {
        let remapped = remap_way_nodes(&edit.ds().ways[way_index as usize], |node| Some(if nodes.contains(&node) { target_node } else { node }));
        match remapped {
            Some(node_list) => edit.set_way_nodes(way_index, node_list),
            None => {
                replace_relation_member(edit, Prim::Way(way_index), None);
                edit.delete(Prim::Way(way_index));
            }
        }
    }
    edit.move_node(target_node, merged_position);
    edit.set_tags(target, tags);
    for prim in prims.into_iter().filter(|&prim| prim != target) {
        replace_relation_member(edit, prim, Some(target));
        edit.delete(prim);
    }
    Ok(())
}

/// J: inserts each selected node into the way segments passing within `tolerance` (Mercator metres).
pub fn join_node_to_way(edit: &mut Edit, selection: &[Prim], tolerance: f64) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    if nodes.is_empty() {
        return Err(i18n::tr!("Select a node").into());
    }
    let mut joined_any = false;
    for node in nodes {
        let position = edit.ds().nodes[node as usize].pos;
        let search_box = [position[0] - tolerance, position[1] - tolerance, position[0] + tolerance, position[1] + tolerance];
        let nearby_ways: Vec<u32> =
            edit.ds().query(search_box).filter_map(|prim| if let Prim::Way(way_index) = prim { Some(way_index) } else { None }).collect();
        for way_index in nearby_ways {
            let way = &edit.ds().ways[way_index as usize];
            let mut node_list = way.nodes.clone();
            let mut i = 0;
            let mut changed = false;
            while i + 1 < node_list.len() {
                let (segment_start, segment_end) = (node_list[i], node_list[i + 1]);
                if segment_start != node && segment_end != node {
                    let start_position = edit.ds().nodes[segment_start as usize].pos;
                    let end_position = edit.ds().nodes[segment_end as usize].pos;
                    let (distance, along) = seg_dist(position, start_position, end_position);
                    if distance <= tolerance && along > 0.0 && along < 1.0 {
                        node_list.insert(i + 1, node);
                        changed = true;
                        i += 1;
                    }
                }
                i += 1;
            }
            if changed {
                edit.set_way_nodes(way_index, node_list);
                joined_any = true;
            }
        }
    }
    if joined_any { Ok(()) } else { Err(i18n::tr!("No way close enough to the node").into()) }
}

/// G: gives each way but the first its own copy of the selected node(s).
pub fn unglue(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let mut unglued_any = false;
    for node in nodes {
        let parent_ways = edit.ds().parent_ways(node);
        let position = edit.ds().nodes[node as usize].pos;
        for &way_index in parent_ways.iter().skip(1) {
            let copy = edit.add_node(position, Tags::default());
            let node_list = edit.ds().ways[way_index as usize].nodes.iter().map(|&other| if other == node { copy } else { other }).collect();
            edit.set_way_nodes(way_index, node_list);
            unglued_any = true;
        }
    }
    if unglued_any { Ok(()) } else { Err(i18n::tr!("Select a node shared by several ways").into()) }
}

/// Douglas–Peucker between `first` and `last`: marks in `keep` the points that deviate more than `tolerance`.
/// A point already kept (tagged, junction) also splits the range, so the line still passes through it.
fn douglas_peucker(points: &[[f64; 2]], keep: &mut [bool], first: usize, last: usize, tolerance: f64) {
    if last <= first + 1 {
        return;
    }
    let (mut farthest, mut max_distance) = (first, -1.0);
    for i in first + 1..last {
        let distance = seg_dist(points[i], points[first], points[last]).0;
        if distance > max_distance {
            max_distance = distance;
            farthest = i;
        }
    }
    if max_distance > tolerance || keep[farthest] {
        keep[farthest] = true;
        douglas_peucker(points, keep, first, farthest, tolerance);
        douglas_peucker(points, keep, farthest, last, tolerance);
    }
}

/// Shift+Y: removes nodes that deviate less than `metres` from the simplified line (Douglas–Peucker).
/// Tagged nodes and junctions are kept.
pub fn simplify(edit: &mut Edit, selection: &[Prim], metres: f64) -> R {
    let ways = selected_ways(edit.ds(), selection);
    if ways.is_empty() {
        return Err(i18n::tr!("Select one or more ways").into());
    }
    let mut removed: Vec<u32> = Vec::new();
    for way_index in ways {
        let way = edit.ds().ways[way_index as usize].clone();
        let node_list = &way.nodes;
        if node_list.len() < 3 {
            continue;
        }
        let points: Vec<[f64; 2]> = node_list.iter().map(|&node| edit.ds().nodes[node as usize].pos).collect();
        let tolerance = metres * merc_scale(points[0]);
        let mut keep: Vec<bool> =
            node_list.iter().map(|&node| !edit.ds().nodes[node as usize].tags.is_empty() || edit.ds().node_use(node) > 1).collect();
        let last = node_list.len() - 1;
        keep[0] = true;
        keep[last] = true;
        if way.is_closed() {
            // Second anchor: the node farthest from the first, so the ring cannot collapse.
            let distance_from_first = |k: usize| (points[k][0] - points[0][0]).hypot(points[k][1] - points[0][1]);
            let farthest = (1..last).max_by(|&i, &j| distance_from_first(i).total_cmp(&distance_from_first(j))).unwrap();
            keep[farthest] = true;
            douglas_peucker(&points, &mut keep, 0, farthest, tolerance);
            douglas_peucker(&points, &mut keep, farthest, last, tolerance);
        } else {
            douglas_peucker(&points, &mut keep, 0, last, tolerance);
        }
        let kept_nodes: Vec<u32> = node_list.iter().zip(&keep).filter(|(_, kept)| **kept).map(|(node, _)| *node).collect();
        if kept_nodes.len() < node_list.len() {
            removed.extend(node_list.iter().zip(&keep).filter(|(_, kept)| !**kept).map(|(node, _)| *node));
            edit.set_way_nodes(way_index, kept_nodes);
        }
    }
    if removed.is_empty() {
        return Err(i18n::tr!("Nothing to simplify").into());
    }
    for node in removed {
        if edit.ds().parent_ways(node).is_empty() && edit.ds().parent_rels(Prim::Node(node)).is_empty() {
            edit.delete(Prim::Node(node));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_closed_way(ds: &mut DataSet, points: &[[f64; 2]]) -> u32 {
        let mut edit = ds.edit();
        let mut node_ids: Vec<u32> = points.iter().map(|&point| edit.add_node(point, Tags::default())).collect();
        node_ids.push(node_ids[0]);
        let way_index = edit.add_way(node_ids, Tags::default());
        edit.commit("add");
        way_index
    }

    fn add_open_way(ds: &mut DataSet, points: &[[f64; 2]]) -> u32 {
        let mut edit = ds.edit();
        let node_ids: Vec<u32> = points.iter().map(|&point| edit.add_node(point, Tags::default())).collect();
        let way_index = edit.add_way(node_ids, Tags::default());
        edit.commit("add");
        way_index
    }

    fn run(ds: &mut DataSet, action: impl FnOnce(&mut Edit) -> R) -> R {
        let mut edit = ds.edit();
        let result = action(&mut edit);
        edit.commit("op");
        result
    }

    #[test]
    fn delete_removes_members_and_empty_relations() {
        let mut ds = DataSet::new();
        let way_a = add_open_way(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let way_b = add_open_way(&mut ds, &[[0.0, 1.0], [1.0, 1.0]]);
        let (id_a, id_b) = (ds.ways[way_a as usize].meta.id, ds.ways[way_b as usize].meta.id);
        let mut edit = ds.edit();
        let role = edit.intern("outer");
        let both = edit.add_rel(
            vec![Member { kind: Kind::Way, id: id_a, role }, Member { kind: Kind::Way, id: id_b, role }],
            Tags::default(),
        );
        let only_a = edit.add_rel(vec![Member { kind: Kind::Way, id: id_a, role }], Tags::default());
        edit.commit("rels");
        run(&mut ds, |edit| delete(edit, &[Prim::Way(way_a)])).unwrap();
        assert_eq!(ds.rels[both as usize].members.iter().map(|member| member.id).collect::<Vec<_>>(), vec![id_b]);
        assert!(ds.rels[only_a as usize].meta.deleted);
        assert!(ds.ways[way_a as usize].meta.deleted && !ds.ways[way_b as usize].meta.deleted);
        // the deleted way's untagged nodes go with it
        assert!(ds.nodes.iter().filter(|node| node.meta.deleted).count() == 2);
    }

    #[test]
    fn orthogonalize_makes_right_angles() {
        let mut ds = DataSet::new();
        let way_index = add_closed_way(&mut ds, &[[0.0, 0.0], [10.0, 0.5], [10.3, 9.0], [-0.4, 10.0]]);
        run(&mut ds, |edit| orthogonalize(edit, &[Prim::Way(way_index)])).unwrap();
        let corners: Vec<[f64; 2]> = ds.ways[way_index as usize].nodes[..4].iter().map(|&node| ds.nodes[node as usize].pos).collect();
        for i in 0..4 {
            let (a, b, c) = (corners[i], corners[(i + 1) % 4], corners[(i + 2) % 4]);
            let dot = (a[0] - b[0]) * (c[0] - b[0]) + (a[1] - b[1]) * (c[1] - b[1]);
            assert!(dot.abs() < 1e-6, "corner {i} not square: {dot}");
        }
    }

    #[test]
    fn split_and_combine_roundtrip() {
        let mut ds = DataSet::new();
        let way_index = add_open_way(&mut ds, &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]]);
        let middle_node = ds.ways[way_index as usize].nodes[2];
        run(&mut ds, |edit| split(edit, &[Prim::Node(middle_node)])).unwrap();
        let live_ways: Vec<u32> = (0..ds.ways.len() as u32).filter(|&i| ds.is_live(Prim::Way(i))).collect();
        assert_eq!(live_ways.len(), 2);
        assert_eq!(ds.ways[way_index as usize].nodes.len(), 3);
        run(&mut ds, |edit| combine(edit, &[Prim::Way(live_ways[1]), Prim::Way(live_ways[0])])).unwrap();
        let live_ways: Vec<u32> = (0..ds.ways.len() as u32).filter(|&i| ds.is_live(Prim::Way(i))).collect();
        assert_eq!(live_ways.len(), 1);
        assert_eq!(ds.ways[live_ways[0] as usize].nodes.len(), 4);
    }

    #[test]
    fn delete_way_takes_its_orphan_nodes() {
        let mut ds = DataSet::new();
        let way_a = add_open_way(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let shared = ds.ways[way_a as usize].nodes[1];
        let mut edit = ds.edit();
        let end_node = edit.add_node([2.0, 0.0], Tags::default());
        let way_b = edit.add_way(vec![shared, end_node], Tags::default());
        edit.commit("add");
        run(&mut ds, |edit| delete(edit, &[Prim::Way(way_a)])).unwrap();
        assert!(!ds.is_live(Prim::Node(ds.ways[way_a as usize].nodes[0])));
        assert!(ds.is_live(Prim::Node(shared)));
        // deleting a node of a 2-node way deletes the way
        run(&mut ds, |edit| delete(edit, &[Prim::Node(end_node)])).unwrap();
        assert!(!ds.is_live(Prim::Way(way_b)));
        assert!(!ds.is_live(Prim::Node(shared)));
    }

    #[test]
    fn merge_and_unglue() {
        let mut ds = DataSet::new();
        let way_a = add_open_way(&mut ds, &[[0.0, 0.0], [1.0, 0.0]]);
        let way_b = add_open_way(&mut ds, &[[1.0, 0.1], [2.0, 0.0]]);
        let (end_of_a, start_of_b) = (ds.ways[way_a as usize].nodes[1], ds.ways[way_b as usize].nodes[0]);
        run(&mut ds, |edit| merge_nodes(edit, &[Prim::Node(end_of_a), Prim::Node(start_of_b)])).unwrap();
        assert_eq!(ds.ways[way_b as usize].nodes[0], ds.ways[way_a as usize].nodes[1]);
        let junction = ds.ways[way_a as usize].nodes[1];
        assert_eq!(ds.node_use(junction), 2);
        run(&mut ds, |edit| unglue(edit, &[Prim::Node(junction)])).unwrap();
        assert_eq!(ds.node_use(junction), 1);
    }

    #[test]
    fn simplify_drops_collinear() {
        let mut ds = DataSet::new();
        let way_index = add_open_way(&mut ds, &[[0.0, 0.0], [1.0, 0.01], [2.0, 0.0], [3.0, 5.0]]);
        run(&mut ds, |edit| simplify(edit, &[Prim::Way(way_index)], 0.5)).unwrap();
        assert_eq!(ds.ways[way_index as usize].nodes.len(), 3);
    }
}
