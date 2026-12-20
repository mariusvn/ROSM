//! JOSM's "Tools" and "More tools" beyond the basic edits of `ops`: distribute, mirror, symmetry, circles
//! and arcs, moving or disconnecting nodes, multipolygons, intersections, splitting areas and ways,
//! extracting nodes, replacing geometry, terraces. Same contract as `ops`: work on an open `Edit`, return a
//! user-facing error when the selection does not fit. Positions are Mercator metres.

use crate::ops::{R, remap_way_nodes, replace_relation_member, ring_nodes, selected_nodes, selected_ways};
use crate::*;
use std::f64::consts::TAU;

fn node_position(ds: &DataSet, node: u32) -> [f64; 2] {
    ds.nodes[node as usize].pos
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn lerp(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Nodes of the selection: selected nodes and the nodes of selected ways, once each.
fn selection_nodes(ds: &DataSet, selection: &[Prim]) -> Vec<u32> {
    let mut nodes = selected_nodes(ds, selection);
    for way_index in selected_ways(ds, selection) {
        nodes.extend(ring_nodes(&ds.ways[way_index as usize]));
    }
    let mut seen = AHashSet::new();
    nodes.retain(|node| seen.insert(*node));
    nodes
}

/// Shift+B: spreads nodes evenly between the two ends (of an open way, or the two farthest selected nodes).
pub fn distribute(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let (ways, nodes) = (selected_ways(ds, selection), selected_nodes(ds, selection));
    let ordered_nodes: Vec<u32> = match (&ways[..], nodes.len()) {
        ([way_index], 0) if !ds.ways[*way_index as usize].is_closed() => ds.ways[*way_index as usize].nodes.clone(),
        ([], node_count) if node_count >= 3 => {
            let mut farthest_pair = (0, 1, 0.0);
            for i in 0..node_count {
                for j in i + 1..node_count {
                    let pair_distance = distance(node_position(ds, nodes[i]), node_position(ds, nodes[j]));
                    if pair_distance > farthest_pair.2 {
                        farthest_pair = (i, j, pair_distance);
                    }
                }
            }
            let (start, end) = (node_position(ds, nodes[farthest_pair.0]), node_position(ds, nodes[farthest_pair.1]));
            let mut by_position_along: Vec<(f64, u32)> =
                nodes.iter().map(|&node| (seg_dist(node_position(ds, node), start, end).1, node)).collect();
            by_position_along.sort_by(|a, b| a.0.total_cmp(&b.0));
            by_position_along.into_iter().map(|(_, node)| node).collect()
        }
        _ => return Err(i18n::tr!("Select an open way, or at least 3 nodes").into()),
    };
    if ordered_nodes.len() < 3 {
        return Err(i18n::tr!("At least 3 nodes are needed").into());
    }
    let start = node_position(edit.ds(), ordered_nodes[0]);
    let end = node_position(edit.ds(), *ordered_nodes.last().unwrap());
    let interval_count = ordered_nodes.len() - 1;
    for (k, &node) in ordered_nodes.iter().enumerate().take(interval_count).skip(1) {
        edit.move_node(node, lerp(start, end, k as f64 / interval_count as f64));
    }
    Ok(())
}

/// Shift+M: mirrors the selection left to right around its middle.
pub fn mirror(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selection_nodes(edit.ds(), selection);
    if nodes.is_empty() {
        return Err(i18n::tr!("Nothing to mirror").into());
    }
    let (min_x, max_x) =
        nodes.iter().map(|&node| node_position(edit.ds(), node)[0]).fold((f64::MAX, f64::MIN), |(min, max), x| (min.min(x), max.max(x)));
    let middle_x = (min_x + max_x) / 2.0;
    for node in nodes {
        let position = node_position(edit.ds(), node);
        edit.move_node(node, [2.0 * middle_x - position[0], position[1]]);
    }
    Ok(())
}

/// Alt+Shift+S: mirrors the selected ways across the line through the two selected (lone) nodes.
pub fn symmetry(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let axis_nodes = selected_nodes(ds, selection);
    let [axis_a, axis_b] = axis_nodes[..] else {
        return Err(i18n::tr!("Select the objects and 2 nodes that form the axis").into());
    };
    let (axis_start, axis_end) = (node_position(ds, axis_a), node_position(ds, axis_b));
    let non_node_selection: Vec<Prim> = selection.iter().copied().filter(|prim| prim.kind() != Kind::Node).collect();
    let mut nodes = selection_nodes(ds, &non_node_selection);
    nodes.retain(|&node| node != axis_a && node != axis_b);
    let axis_length = distance(axis_start, axis_end);
    if nodes.is_empty() || axis_length == 0.0 {
        return Err(i18n::tr!("Also select the ways to mirror").into());
    }
    let (dx, dy) = ((axis_end[0] - axis_start[0]) / axis_length, (axis_end[1] - axis_start[1]) / axis_length);
    for node in nodes {
        let position = node_position(edit.ds(), node);
        let along = (position[0] - axis_start[0]) * dx + (position[1] - axis_start[1]) * dy;
        let foot = [axis_start[0] + along * dx, axis_start[1] + along * dy];
        edit.move_node(node, [2.0 * foot[0] - position[0], 2.0 * foot[1] - position[1]]);
    }
    Ok(())
}

/// Centre of the circle through 3 points; None when they are aligned.
fn circumcenter(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    let denominator = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if denominator.abs() < 1e-12 {
        return None;
    }
    let (a_squared, b_squared, c_squared) = (a[0] * a[0] + a[1] * a[1], b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
    Some([
        (a_squared * (b[1] - c[1]) + b_squared * (c[1] - a[1]) + c_squared * (a[1] - b[1])) / denominator,
        (a_squared * (c[0] - b[0]) + b_squared * (a[0] - c[0]) + c_squared * (b[0] - a[0])) / denominator,
    ])
}

/// Shift+O: a new round closed way of 16 nodes through 2 selected nodes (a diameter) or 3 (the circle through them).
pub fn create_circle(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let nodes = selected_nodes(ds, selection);
    let points: Vec<[f64; 2]> = nodes.iter().map(|&node| node_position(ds, node)).collect();
    let center = match points[..] {
        [a, b] => lerp(a, b, 0.5),
        [a, b, c] => circumcenter(a, b, c).ok_or(i18n::tr!("The 3 nodes are aligned"))?,
        _ => return Err(i18n::tr!("Select 2 nodes (a diameter) or 3 nodes").into()),
    };
    let radius = distance(center, points[0]);
    let angle_of = |point: [f64; 2]| (point[1] - center[1]).atan2(point[0] - center[0]).rem_euclid(TAU);
    let mut nodes_by_angle: Vec<(f64, u32)> = nodes.iter().zip(&points).map(|(&node, &point)| (angle_of(point), node)).collect();
    let step = TAU / 16.0;
    let base_angle = nodes_by_angle[0].0;
    for k in 0..16 {
        let angle = (base_angle + k as f64 * step).rem_euclid(TAU);
        // Skip slots that an existing selected node already fills.
        let slot_taken = nodes_by_angle.iter().any(|(existing_angle, _)| {
            let gap = (angle - existing_angle).abs();
            gap.min(TAU - gap) < step / 2.0
        });
        if !slot_taken {
            let new_node = edit.add_node([center[0] + radius * angle.cos(), center[1] + radius * angle.sin()], Tags::default());
            nodes_by_angle.push((angle, new_node));
        }
    }
    nodes_by_angle.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut node_list: Vec<u32> = nodes_by_angle.into_iter().map(|(_, node)| node).collect();
    node_list.push(node_list[0]);
    edit.add_way(node_list, Tags::default());
    Ok(())
}

/// Shift+C: arc of a circle through 3 selected nodes, in the order they were selected (a node every
/// 15° or less). Replaces the a–b–c run of a way that has it, else draws a new way.
pub fn circle_arc(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let [first, middle, last] = nodes[..] else { return Err(i18n::tr!("Select 3 nodes").into()) };
    let (first_point, middle_point, last_point) =
        (node_position(edit.ds(), first), node_position(edit.ds(), middle), node_position(edit.ds(), last));
    let center = circumcenter(first_point, middle_point, last_point).ok_or(i18n::tr!("The 3 nodes are aligned"))?;
    let radius = distance(center, first_point);
    let angle_of = |point: [f64; 2]| (point[1] - center[1]).atan2(point[0] - center[0]);
    let (first_angle, middle_angle, last_angle) = (angle_of(first_point), angle_of(middle_point), angle_of(last_point));
    // Counter-clockwise from the first node, the arc must reach the middle node before the last one.
    let counter_clockwise = (middle_angle - first_angle).rem_euclid(TAU) < (last_angle - first_angle).rem_euclid(TAU);
    let signed_sweep = |from: f64, to: f64| {
        if counter_clockwise { (to - from).rem_euclid(TAU) } else { -(from - to).rem_euclid(TAU) }
    };
    let mut arc_path = vec![first];
    for (from_angle, to_angle, end_node) in [(first_angle, middle_angle, middle), (middle_angle, last_angle, last)] {
        let sweep = signed_sweep(from_angle, to_angle);
        let segment_count = (sweep.abs() / 15f64.to_radians()).ceil().max(1.0) as usize;
        for i in 1..segment_count {
            let angle = from_angle + sweep * i as f64 / segment_count as f64;
            arc_path.push(edit.add_node([center[0] + radius * angle.cos(), center[1] + radius * angle.sin()], Tags::default()));
        }
        arc_path.push(end_node);
    }
    for way_index in edit.ds().parent_ways(middle) {
        let node_list = edit.ds().ways[way_index as usize].nodes.clone();
        for i in 1..node_list.len().saturating_sub(1) {
            let run = (node_list[i - 1], node_list[i], node_list[i + 1]);
            if run == (first, middle, last) || run == (last, middle, first) {
                let mut arc = arc_path.clone();
                if run.0 == last {
                    arc.reverse();
                }
                let mut new_nodes = node_list[..i - 1].to_vec();
                new_nodes.extend(arc);
                new_nodes.extend_from_slice(&node_list[i + 2..]);
                edit.set_way_nodes(way_index, new_nodes);
                return Ok(());
            }
        }
    }
    edit.add_way(arc_path, Tags::default());
    Ok(())
}

/// N: moves each selected node to the nearest point of a selected way (or of the nearest way within `tolerance`),
/// without joining it.
pub fn move_onto_way(edit: &mut Edit, selection: &[Prim], tolerance: f64) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let chosen_ways = selected_ways(edit.ds(), selection);
    if nodes.is_empty() {
        return Err(i18n::tr!("Select a node (and the way)").into());
    }
    let mut moved_any = false;
    for node in nodes {
        let ds = edit.ds();
        let position = node_position(ds, node);
        let candidate_ways: Vec<u32> = if chosen_ways.is_empty() {
            let search_box = [position[0] - tolerance, position[1] - tolerance, position[0] + tolerance, position[1] + tolerance];
            ds.query(search_box)
                .filter_map(|prim| if let Prim::Way(way_index) = prim { Some(way_index) } else { None })
                .filter(|&way_index| !ds.ways[way_index as usize].nodes.contains(&node))
                .collect()
        } else {
            chosen_ways.clone()
        };
        // (distance, nearest point)
        let mut nearest: Option<(f64, [f64; 2])> = None;
        for way_index in candidate_ways {
            for segment in ds.ways[way_index as usize].nodes.windows(2) {
                if segment.contains(&node) {
                    continue;
                }
                let (start, end) = (node_position(ds, segment[0]), node_position(ds, segment[1]));
                let (segment_distance, along) = seg_dist(position, start, end);
                if nearest.is_none_or(|(best_distance, _)| segment_distance < best_distance) {
                    nearest = Some((segment_distance, lerp(start, end, along)));
                }
            }
        }
        if let Some((_, target)) = nearest.filter(|(best_distance, _)| !chosen_ways.is_empty() || *best_distance <= tolerance) {
            edit.move_node(node, target);
            moved_any = true;
        }
    }
    if moved_any { Ok(()) } else { Err(i18n::tr!("No way close enough").into()) }
}

/// Alt+J: takes the selected node(s) out of the selected ways (all their ways if none is selected).
pub fn disconnect(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let chosen_ways = selected_ways(edit.ds(), selection);
    if nodes.is_empty() {
        return Err(i18n::tr!("Select the node to disconnect").into());
    }
    let mut disconnected_any = false;
    for node in nodes {
        let ways: Vec<u32> = edit
            .ds()
            .parent_ways(node)
            .into_iter()
            .filter(|way_index| chosen_ways.is_empty() || chosen_ways.contains(way_index))
            .collect();
        for way_index in ways {
            let node_list = remap_way_nodes(&edit.ds().ways[way_index as usize], |other| (other != node).then_some(other))
                .ok_or(i18n::tr!("The way would not have enough nodes left"))?;
            edit.set_way_nodes(way_index, node_list);
            disconnected_any = true;
        }
    }
    if disconnected_any { Ok(()) } else { Err(i18n::tr!("The node is not part of these ways").into()) }
}

/// Joins ways end to end into closed rings: (ways of the ring, its nodes without the closing repeat).
/// None when some way is left over or a ring does not close.
fn chain_rings(ds: &DataSet, ways: &[u32]) -> Option<Vec<(Vec<u32>, Vec<u32>)>> {
    let mut unused: Vec<u32> = ways.to_vec();
    let mut rings = Vec::new();
    while let Some(first_way) = unused.pop() {
        let mut ring = ds.ways[first_way as usize].nodes.clone();
        let mut ring_ways = vec![first_way];
        while ring.len() < 4 || ring.first() != ring.last() {
            let end = *ring.last()?;
            let next_position = unused.iter().position(|&way_index| {
                let nodes = &ds.ways[way_index as usize].nodes;
                nodes[0] == end || *nodes.last().unwrap() == end
            })?;
            let next_way = unused.swap_remove(next_position);
            let mut next_nodes = ds.ways[next_way as usize].nodes.clone();
            if next_nodes[0] != end {
                next_nodes.reverse();
            }
            ring.extend_from_slice(&next_nodes[1..]);
            ring_ways.push(next_way);
        }
        ring.pop();
        rings.push((ring_ways, ring));
    }
    Some(rings)
}

/// Ctrl+B: a multipolygon from the selected ways (closed, or joining into rings). A ring inside another is
/// "inner". When every outer way has the same tags, they move to the relation.
pub fn create_multipolygon(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let ways = selected_ways(ds, selection);
    if ways.is_empty() {
        return Err(i18n::tr!("Select the ways that form the multipolygon").into());
    }
    let rings = chain_rings(ds, &ways).ok_or(i18n::tr!("The ways do not form closed rings"))?;
    let ring_points: Vec<Vec<[f64; 2]>> =
        rings.iter().map(|(_, ring)| ring.iter().map(|&node| node_position(ds, node)).collect()).collect();
    // A ring nested in an odd number of other rings is a hole.
    let is_inner: Vec<bool> = (0..rings.len())
        .map(|i| (0..rings.len()).filter(|&j| j != i && point_in_ring(ring_points[i][0], &ring_points[j])).count() % 2 == 1)
        .collect();
    let outer_ways: Vec<u32> =
        rings.iter().zip(&is_inner).filter(|(_, inner)| !**inner).flat_map(|((ring_ways, _), _)| ring_ways.clone()).collect();
    let first_outer_tags = ds.ways[outer_ways[0] as usize].tags.clone();
    let outer_tags_shared =
        !first_outer_tags.is_empty() && outer_ways.iter().all(|&way_index| ds.ways[way_index as usize].tags == first_outer_tags);
    let mut member_ids = Vec::new();
    for ((ring_ways, _), &inner) in rings.iter().zip(&is_inner) {
        for &way_index in ring_ways {
            member_ids.push((ds.ways[way_index as usize].meta.id, inner));
        }
    }
    let mut relation_tags: Vec<(String, String)> = if outer_tags_shared {
        first_outer_tags.0.iter().map(|&(key, value)| (ds.strings.str(key).to_string(), ds.strings.str(value).to_string())).collect()
    } else {
        Vec::new()
    };
    relation_tags.retain(|(key, _)| key != "type");
    relation_tags.insert(0, ("type".into(), "multipolygon".into()));
    let members: Vec<Member> = member_ids
        .into_iter()
        .map(|(id, inner)| Member { kind: Kind::Way, id, role: edit.intern(if inner { "inner" } else { "outer" }) })
        .collect();
    let relation_tags = edit.intern_tags(&relation_tags);
    if outer_tags_shared {
        for &way_index in &outer_ways {
            edit.set_tags(Prim::Way(way_index), Tags::default());
        }
    }
    edit.add_rel(members, relation_tags);
    Ok(())
}

/// Ctrl+Shift+B: adds the selected ways to the selected multipolygon ("inner" inside one of its outer rings).
pub fn update_multipolygon(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let multipolygons: Vec<u32> = selection
        .iter()
        .filter_map(|prim| if let Prim::Rel(relation_index) = *prim { Some(relation_index) } else { None })
        .filter(|&relation_index| ds.tag(Prim::Rel(relation_index), "type") == Some("multipolygon"))
        .collect();
    let [relation_index] = multipolygons[..] else {
        return Err(i18n::tr!("Select a multipolygon and the ways to add to it").into());
    };
    let relation = ds.rels[relation_index as usize].clone();
    let outer_ways: Vec<u32> = relation
        .members
        .iter()
        .filter(|member| member.kind == Kind::Way && ds.strings.str(member.role) != "inner")
        .filter_map(|member| if let Some(Prim::Way(way_index)) = ds.by_id(Kind::Way, member.id) { Some(way_index) } else { None })
        .collect();
    let outer_rings: Vec<Vec<[f64; 2]>> = chain_rings(ds, &outer_ways)
        .unwrap_or_default()
        .into_iter()
        .map(|(_, ring)| ring.iter().map(|&node| node_position(ds, node)).collect())
        .collect();
    // (way id, inner)
    let new_members: Vec<(i64, bool)> = selected_ways(ds, selection)
        .into_iter()
        .filter(|&way_index| {
            let way_id = ds.ways[way_index as usize].meta.id;
            !relation.members.iter().any(|member| member.kind == Kind::Way && member.id == way_id)
        })
        .map(|way_index| {
            let first_node = node_position(ds, ds.ways[way_index as usize].nodes[0]);
            (ds.ways[way_index as usize].meta.id, outer_rings.iter().any(|ring| point_in_ring(first_node, ring)))
        })
        .collect();
    if new_members.is_empty() {
        return Err(i18n::tr!("No new way to add").into());
    }
    let mut members = relation.members.clone();
    for (id, inner) in new_members {
        members.push(Member { kind: Kind::Way, id, role: edit.intern(if inner { "inner" } else { "outer" }) });
    }
    edit.set_members(relation_index, members);
    Ok(())
}

/// Intersection of segments ab and cd as (t on ab, u on cd), both strictly inside.
fn segment_intersection(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<(f64, f64)> {
    let (ab, cd) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let denominator = ab[0] * cd[1] - ab[1] * cd[0];
    if denominator.abs() < 1e-12 {
        return None;
    }
    let (ac_x, ac_y) = (c[0] - a[0], c[1] - a[1]);
    let (t, u) = ((ac_x * cd[1] - ac_y * cd[0]) / denominator, (ac_x * ab[1] - ac_y * ab[0]) / denominator);
    let epsilon = 1e-9;
    (t > epsilon && t < 1.0 - epsilon && u > epsilon && u < 1.0 - epsilon).then_some((t, u))
}

/// Shift+I: a shared node wherever the selected ways cross.
pub fn add_intersections(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let ways = selected_ways(ds, selection);
    // (way, segment index, start, end)
    let segments: Vec<(u32, usize, [f64; 2], [f64; 2])> = ways
        .iter()
        .flat_map(|&way_index| {
            ds.ways[way_index as usize]
                .nodes
                .windows(2)
                .enumerate()
                .map(move |(i, pair)| (way_index, i, node_position(ds, pair[0]), node_position(ds, pair[1])))
                .collect::<Vec<_>>()
        })
        .collect();
    // (crossing point, (way, segment, t) on the first way, same on the second)
    let mut crossings: Vec<([f64; 2], (u32, usize, f64), (u32, usize, f64))> = Vec::new();
    for i in 0..segments.len() {
        for j in i + 1..segments.len() {
            let (first, second) = (&segments[i], &segments[j]);
            if first.0 == second.0 && first.1.abs_diff(second.1) <= 1 {
                continue;
            }
            if let Some((t, u)) = segment_intersection(first.2, first.3, second.2, second.3) {
                crossings.push((lerp(first.2, first.3, t), (first.0, first.1, t), (second.0, second.1, u)));
            }
        }
    }
    if crossings.is_empty() {
        return Err(i18n::tr!("The selected ways do not cross").into());
    }
    // Per way: (segment index, position along it, new node).
    let mut insertions: AHashMap<u32, Vec<(usize, f64, u32)>> = AHashMap::new();
    for (point, on_first, on_second) in crossings {
        let new_node = edit.add_node(point, Tags::default());
        insertions.entry(on_first.0).or_default().push((on_first.1, on_first.2, new_node));
        insertions.entry(on_second.0).or_default().push((on_second.1, on_second.2, new_node));
    }
    for (way_index, mut way_insertions) in insertions {
        way_insertions.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
        let old_nodes = edit.ds().ways[way_index as usize].nodes.clone();
        let mut new_nodes = Vec::with_capacity(old_nodes.len() + way_insertions.len());
        for (i, &node) in old_nodes.iter().enumerate() {
            new_nodes.push(node);
            new_nodes.extend(way_insertions.iter().filter(|insertion| insertion.0 == i).map(|insertion| insertion.2));
        }
        edit.set_way_nodes(way_index, new_nodes);
    }
    Ok(())
}

/// Alt+X: cuts a closed way in two, along a selected way joining two of its nodes, or straight between two
/// selected nodes of it. Both parts keep the tags; an untagged cutting way is used up.
pub fn split_object(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    let ways = selected_ways(ds, selection);
    let closed_ways: Vec<u32> = ways.iter().copied().filter(|&way_index| ds.ways[way_index as usize].is_closed()).collect();
    let [area_way] = closed_ways[..] else {
        return Err(i18n::tr!("Select a closed way, and the way that cuts it (or 2 of its nodes)").into());
    };
    let outline = ring_nodes(&ds.ways[area_way as usize]).to_vec();
    let cutting_ways: Vec<u32> = ways.iter().copied().filter(|&way_index| way_index != area_way).collect();
    let (cut_start, cut_end, cut_interior, cutting_way): (u32, u32, Vec<u32>, Option<u32>) =
        match (&cutting_ways[..], &selected_nodes(ds, selection)[..]) {
            ([cutter], _) => {
                let cutter_nodes = &ds.ways[*cutter as usize].nodes;
                let (start, end) = (cutter_nodes[0], *cutter_nodes.last().unwrap());
                if !outline.contains(&start) || !outline.contains(&end) || start == end {
                    return Err(i18n::tr!("The cutting way must start and end on the outline").into());
                }
                (start, end, cutter_nodes[1..cutter_nodes.len() - 1].to_vec(), Some(*cutter))
            }
            ([], [start, end]) if outline.contains(start) && outline.contains(end) => (*start, *end, Vec::new(), None),
            _ => return Err(i18n::tr!("Select a closed way, and the way that cuts it (or 2 of its nodes)").into()),
        };
    let start_index = outline.iter().position(|&node| node == cut_start).unwrap();
    let end_index = outline.iter().position(|&node| node == cut_end).unwrap();
    let outline_len = outline.len();
    let walk_outline = |from: usize, to: usize| -> Vec<u32> {
        let mut walked = vec![outline[from]];
        let mut k = from;
        while k != to {
            k = (k + 1) % outline_len;
            walked.push(outline[k]);
        }
        walked
    };
    // Part one: start → end along the outline, back to start along the cut. Part two: end → start, then the cut.
    let mut part_one = walk_outline(start_index, end_index);
    part_one.extend(cut_interior.iter().rev());
    part_one.push(cut_start);
    let mut part_two = walk_outline(end_index, start_index);
    part_two.extend(cut_interior.iter());
    part_two.push(cut_end);
    if part_one.len() < 4 || part_two.len() < 4 {
        return Err(i18n::tr!("The two nodes are neighbours: nothing to cut").into());
    }
    let tags = ds.ways[area_way as usize].tags.clone();
    let area_way_id = ds.ways[area_way as usize].meta.id;
    let relations = ds.parent_rels(Prim::Way(area_way));
    let (kept_part, new_part) = if part_one.len() >= part_two.len() { (part_one, part_two) } else { (part_two, part_one) };
    edit.set_way_nodes(area_way, kept_part);
    let new_way = edit.add_way(new_part, tags);
    let new_way_id = edit.ds().ways[new_way as usize].meta.id;
    for relation_index in relations {
        let mut members = edit.ds().rels[relation_index as usize].members.clone();
        if let Some(member) = members.iter().find(|member| member.kind == Kind::Way && member.id == area_way_id).cloned() {
            members.push(Member { kind: Kind::Way, id: new_way_id, role: member.role });
            edit.set_members(relation_index, members);
        }
    }
    if let Some(cutter) = cutting_way.filter(|&cutter| edit.ds().ways[cutter as usize].tags.is_empty()) {
        edit.delete(Prim::Way(cutter));
    }
    Ok(())
}

/// Ctrl+Alt+Shift+P: splits every way that passes through the selected node(s).
pub fn split_adjacent(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let mut split_any = false;
    for node in nodes {
        for way_index in edit.ds().parent_ways(node) {
            let way = &edit.ds().ways[way_index as usize];
            if way.is_closed() || way.nodes.first() == Some(&node) || way.nodes.last() == Some(&node) {
                continue;
            }
            split_any |= crate::ops::split(edit, &[Prim::Node(node), Prim::Way(way_index)]).is_ok();
        }
    }
    if split_any { Ok(()) } else { Err(i18n::tr!("No way passes through this node (other than at its ends)").into()) }
}

/// Alt+Shift+J: takes the selected node out of its ways, leaving a plain node in its place. The node keeps
/// its tags and history.
pub fn extract_node(edit: &mut Edit, selection: &[Prim]) -> R {
    let nodes = selected_nodes(edit.ds(), selection);
    let mut extracted_any = false;
    for node in nodes {
        let parent_ways = edit.ds().parent_ways(node);
        if parent_ways.is_empty() {
            continue;
        }
        let replacement = edit.add_node(node_position(edit.ds(), node), Tags::default());
        for way_index in parent_ways {
            let node_list =
                edit.ds().ways[way_index as usize].nodes.iter().map(|&other| if other == node { replacement } else { other }).collect();
            edit.set_way_nodes(way_index, node_list);
        }
        extracted_any = true;
    }
    if extracted_any { Ok(()) } else { Err(i18n::tr!("Select a node that is part of a way").into()) }
}

/// Ctrl+Shift+G: the older object (existing on OSM) takes the geometry of the newer one, which is
/// removed, so the history stays on the old id. Tags of the new one are added.
pub fn replace_geometry(edit: &mut Edit, selection: &[Prim]) -> R {
    let [first, second] = selection[..] else { return Err(i18n::tr!("Select the old and the new object").into()) };
    if first.kind() != second.kind() || first.kind() == Kind::Rel {
        return Err(i18n::tr!("Select 2 ways, or 2 nodes").into());
    }
    let ds = edit.ds();
    // Uploaded (positive) ids before new ones, then the smallest.
    let age_key = |prim: Prim| {
        let id = ds.meta(prim).id;
        (id < 0, id.abs())
    };
    let (old, new) = if age_key(first) <= age_key(second) { (first, second) } else { (second, first) };
    let mut tags: Vec<(String, String)> = ds.tag_pairs(old);
    for (key, value) in ds.tag_pairs(new) {
        if !tags.iter().any(|(existing_key, _)| *existing_key == key) {
            tags.push((key, value));
        }
    }
    let tags = edit.intern_tags(&tags);
    match (old, new) {
        (Prim::Way(old_way), Prim::Way(new_way)) => {
            let old_nodes: Vec<u32> = edit.ds().ways[old_way as usize].nodes.clone();
            let new_nodes = edit.ds().ways[new_way as usize].nodes.clone();
            edit.set_way_nodes(old_way, new_nodes.clone());
            edit.set_tags(old, tags);
            replace_relation_member(edit, new, Some(old));
            edit.delete(new);
            for node in old_nodes {
                let ds = edit.ds();
                let orphaned = !new_nodes.contains(&node)
                    && ds.node_use(node) == 0
                    && ds.nodes[node as usize].tags.is_empty()
                    && ds.parent_rels(Prim::Node(node)).is_empty();
                if orphaned {
                    edit.delete(Prim::Node(node));
                }
            }
        }
        (Prim::Node(old_node), Prim::Node(new_node)) => {
            edit.move_node(old_node, node_position(edit.ds(), new_node));
            edit.set_tags(old, tags);
            for way_index in edit.ds().parent_ways(new_node) {
                let node_list =
                    edit.ds().ways[way_index as usize].nodes.iter().map(|&other| if other == new_node { old_node } else { other }).collect();
                edit.set_way_nodes(way_index, node_list);
            }
            replace_relation_member(edit, new, Some(old));
            edit.delete(new);
        }
        _ => unreachable!(),
    }
    Ok(())
}

/// Corners of a rectangle on base a→b reaching the line through c (Draw buildings).
pub fn building_corners(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> [[f64; 2]; 4] {
    let base_length = distance(a, b).max(1e-9);
    let normal = [-(b[1] - a[1]) / base_length, (b[0] - a[0]) / base_length];
    let depth = (c[0] - a[0]) * normal[0] + (c[1] - a[1]) * normal[1];
    [a, b, [b[0] + normal[0] * depth, b[1] + normal[1] * depth], [a[0] + normal[0] * depth, a[1] + normal[1] * depth]]
}

/// Shift+T: cuts a 4-cornered building in `parts` houses along its long sides. With `numbers`
/// (first, step), each house gets addr:housenumber; `street` sets addr:street.
pub fn terrace(edit: &mut Edit, selection: &[Prim], parts: usize, numbers: Option<(i64, i64)>, street: Option<&str>) -> R {
    let ways = selected_ways(edit.ds(), selection);
    let [way_index] = ways[..] else { return Err(i18n::tr!("Select a building").into()) };
    let way = edit.ds().ways[way_index as usize].clone();
    let corners = ring_nodes(&way).to_vec();
    if !way.is_closed() || corners.len() != 4 {
        return Err(i18n::tr!("The building must have exactly 4 corners").into());
    }
    if parts < 2 {
        return Err(i18n::tr!("At least 2 houses").into());
    }
    let corner_points: Vec<[f64; 2]> = corners.iter().map(|&node| node_position(edit.ds(), node)).collect();
    // Long sides: 0→1 and 3→2, or 1→2 and 0→3.
    let first_pair_longer = distance(corner_points[0], corner_points[1]) + distance(corner_points[2], corner_points[3])
        >= distance(corner_points[1], corner_points[2]) + distance(corner_points[3], corner_points[0]);
    let (side_a_start, side_a_end, side_b_start, side_b_end) = if first_pair_longer { (0, 1, 3, 2) } else { (1, 2, 0, 3) };
    let mut side_a = vec![corners[side_a_start]];
    let mut side_b = vec![corners[side_b_start]];
    for k in 1..parts {
        let fraction = k as f64 / parts as f64;
        side_a.push(edit.add_node(lerp(corner_points[side_a_start], corner_points[side_a_end], fraction), Tags::default()));
        side_b.push(edit.add_node(lerp(corner_points[side_b_start], corner_points[side_b_end], fraction), Tags::default()));
    }
    side_a.push(corners[side_a_end]);
    side_b.push(corners[side_b_end]);
    let base_tags: Vec<(String, String)> =
        edit.ds().tag_pairs(Prim::Way(way_index)).into_iter().filter(|(key, _)| key != "addr:housenumber").collect();
    for k in 0..parts {
        let house_nodes = vec![side_a[k], side_a[k + 1], side_b[k + 1], side_b[k], side_a[k]];
        let mut house_tags = base_tags.clone();
        if let Some((first_number, step)) = numbers {
            house_tags.push(("addr:housenumber".into(), (first_number + step * k as i64).to_string()));
        }
        if let Some(street_name) = street.filter(|name| !name.trim().is_empty()) {
            house_tags.retain(|(key, _)| key != "addr:street");
            house_tags.push(("addr:street".into(), street_name.trim().into()));
        }
        let house_tags = edit.intern_tags(&house_tags);
        if k == 0 {
            edit.set_way_nodes(way_index, house_nodes);
            edit.set_tags(Prim::Way(way_index), house_tags);
        } else {
            edit.add_way(house_nodes, house_tags);
        }
    }
    Ok(())
}

/// Ctrl+Alt+Shift+V: reverses the house numbers of the selected houses along the row.
pub fn reverse_terrace(edit: &mut Edit, selection: &[Prim]) -> R {
    let ds = edit.ds();
    // (way, centre, house number)
    let mut houses: Vec<(u32, [f64; 2], String)> = selected_ways(ds, selection)
        .into_iter()
        .filter_map(|way_index| {
            let house_number = ds.tag(Prim::Way(way_index), "addr:housenumber")?.to_string();
            let outline = ring_nodes(&ds.ways[way_index as usize]);
            let count = outline.len() as f64;
            let center = outline.iter().fold([0.0, 0.0], |sum, &node| {
                let position = node_position(ds, node);
                [sum[0] + position[0] / count, sum[1] + position[1] / count]
            });
            Some((way_index, center, house_number))
        })
        .collect();
    if houses.len() < 2 {
        return Err(i18n::tr!("Select at least 2 numbered houses").into());
    }
    let (min_x, max_x) = houses.iter().fold((f64::MAX, f64::MIN), |(min, max), house| (min.min(house.1[0]), max.max(house.1[0])));
    let (min_y, max_y) = houses.iter().fold((f64::MAX, f64::MIN), |(min, max), house| (min.min(house.1[1]), max.max(house.1[1])));
    let row_along_x = max_x - min_x >= max_y - min_y;
    houses.sort_by(|a, b| if row_along_x { a.1[0].total_cmp(&b.1[0]) } else { a.1[1].total_cmp(&b.1[1]) });
    let reversed_numbers: Vec<String> = houses.iter().rev().map(|house| house.2.clone()).collect();
    for (house, number) in houses.iter().zip(reversed_numbers) {
        edit.set_tag(Prim::Way(house.0), "addr:housenumber", Some(&number));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(xml: &str) -> DataSet {
        read_osm(&format!("<osm>{xml}</osm>")).unwrap()
    }
    fn node_xml(id: i64, lat: f64, lon: f64) -> String {
        format!("<node id='{id}' version='1' lat='{lat}' lon='{lon}'/>")
    }
    fn way_xml(id: i64, node_refs: &[i64], tags: &str) -> String {
        let nd_elements: String = node_refs.iter().map(|node_ref| format!("<nd ref='{node_ref}'/>")).collect();
        format!("<way id='{id}' version='1'>{nd_elements}{tags}</way>")
    }
    fn run(ds: &mut DataSet, selection: &[Prim], action: impl FnOnce(&mut Edit, &[Prim]) -> R) {
        let mut edit = ds.edit();
        action(&mut edit, selection).unwrap();
        edit.commit("t");
    }
    fn way_index_of(ds: &DataSet, id: i64) -> u32 {
        let Some(Prim::Way(way_index)) = ds.by_id(Kind::Way, id) else { panic!() };
        way_index
    }

    #[test]
    fn distribute_spreads_evenly() {
        let mut ds =
            dataset(&format!("{}{}{}{}", node_xml(1, 0.0, 0.0), node_xml(2, 0.0, 0.001), node_xml(3, 0.0, 0.0025), node_xml(4, 0.0, 0.003)));
        let selection: Vec<Prim> = (0..4).map(Prim::Node).collect();
        run(&mut ds, &selection, distribute);
        let xs: Vec<f64> = (0..4).map(|i| ds.nodes[i].pos[0]).collect();
        assert!(((xs[1] - xs[0]) - (xs[3] - xs[2])).abs() < 1e-6 && ((xs[2] - xs[1]) - (xs[1] - xs[0])).abs() < 1e-6, "{xs:?}");
    }

    #[test]
    fn symmetry_reflects_across_axis() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.001, 0.0),
            node_xml(3, 0.0, 0.001),
            node_xml(4, 0.001, 0.001),
            way_xml(10, &[3, 4], "")
        ));
        let axis_x = ds.nodes[0].pos[0];
        let x_before = ds.nodes[2].pos[0];
        run(&mut ds, &[Prim::Node(0), Prim::Node(1), Prim::Way(0)], symmetry);
        assert!((ds.nodes[2].pos[0] - (2.0 * axis_x - x_before)).abs() < 1e-6);
    }

    #[test]
    fn multipolygon_with_hole() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.0, 0.01),
            node_xml(3, 0.01, 0.01),
            node_xml(4, 0.01, 0.0),
            node_xml(5, 0.004, 0.004),
            node_xml(6, 0.004, 0.006),
            node_xml(7, 0.006, 0.006),
            way_xml(10, &[1, 2, 3], "<tag k='landuse' v='grass'/>"),
            way_xml(11, &[3, 4, 1], "<tag k='landuse' v='grass'/>"),
            way_xml(12, &[5, 6, 7, 5], "")
        ));
        run(&mut ds, &[Prim::Way(0), Prim::Way(1), Prim::Way(2)], create_multipolygon);
        let relation = Prim::Rel(0);
        assert_eq!(ds.tag(relation, "type"), Some("multipolygon"));
        assert_eq!(ds.tag(relation, "landuse"), Some("grass"));
        assert!(ds.tags(Prim::Way(0)).is_empty());
        let roles: Vec<&str> = ds.rels[0].members.iter().map(|member| ds.strings.str(member.role)).collect();
        assert_eq!(roles.iter().filter(|role| **role == "inner").count(), 1, "{roles:?}");
    }

    #[test]
    fn crossing_ways_get_a_node() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.01, 0.01),
            node_xml(3, 0.0, 0.01),
            node_xml(4, 0.01, 0.0),
            way_xml(10, &[1, 2], ""),
            way_xml(11, &[3, 4], "")
        ));
        run(&mut ds, &[Prim::Way(0), Prim::Way(1)], add_intersections);
        assert_eq!(ds.ways[0].nodes.len(), 3);
        assert_eq!(ds.ways[0].nodes[1], ds.ways[1].nodes[1]);
    }

    #[test]
    fn split_area_between_two_nodes() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.0, 0.01),
            node_xml(3, 0.0, 0.02),
            node_xml(4, 0.01, 0.02),
            node_xml(5, 0.01, 0.01),
            node_xml(6, 0.01, 0.0),
            way_xml(10, &[1, 2, 3, 4, 5, 6, 1], "<tag k='building' v='yes'/>")
        ));
        run(&mut ds, &[Prim::Way(0), Prim::Node(1), Prim::Node(4)], split_object);
        assert_eq!(ds.ways.len(), 2);
        assert!(ds.ways.iter().all(|way| way.is_closed() && way.nodes.len() == 5));
        assert_eq!(ds.tag(Prim::Way(1), "building"), Some("yes"));
    }

    #[test]
    fn terrace_and_reverse() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.0, 0.003),
            node_xml(3, 0.001, 0.003),
            node_xml(4, 0.001, 0.0),
            way_xml(10, &[1, 2, 3, 4, 1], "<tag k='building' v='house'/>")
        ));
        run(&mut ds, &[Prim::Way(0)], |edit, selection| terrace(edit, selection, 3, Some((2, 2)), Some("Rue A")));
        assert_eq!(ds.ways.len(), 3);
        let numbers: Vec<&str> = (0..3).map(|way_index| ds.tag(Prim::Way(way_index), "addr:housenumber").unwrap()).collect();
        assert_eq!(numbers, ["2", "4", "6"]);
        run(&mut ds, &[Prim::Way(0), Prim::Way(1), Prim::Way(2)], reverse_terrace);
        assert_eq!(ds.tag(Prim::Way(0), "addr:housenumber"), Some("6"));
        assert_eq!(ds.tag(Prim::Way(2), "addr:street"), Some("Rue A"));
    }

    #[test]
    fn replace_keeps_old_id() {
        let mut ds = dataset(&format!(
            "{}{}{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.0, 0.001),
            node_xml(3, 0.001, 0.0),
            node_xml(4, 0.001, 0.001),
            way_xml(10, &[1, 2], "<tag k='highway' v='path'/>"),
            way_xml(-5, &[3, 4], "<tag k='surface' v='dirt'/>")
        ));
        let new_way = way_index_of(&ds, -5);
        run(&mut ds, &[Prim::Way(0), Prim::Way(new_way)], replace_geometry);
        let old_way = way_index_of(&ds, 10);
        assert_eq!(ds.ways[old_way as usize].nodes, vec![2, 3]);
        assert_eq!(ds.tag(Prim::Way(old_way), "surface"), Some("dirt"));
        assert!(!ds.is_live(Prim::Way(new_way)) && !ds.is_live(Prim::Node(0)));
    }

    #[test]
    fn extract_and_disconnect() {
        let mut ds = dataset(&format!(
            "{}{}{}{}",
            node_xml(1, 0.0, 0.0),
            node_xml(2, 0.0, 0.001),
            node_xml(3, 0.0, 0.002),
            way_xml(10, &[1, 2, 3], "")
        ));
        run(&mut ds, &[Prim::Node(1)], extract_node);
        assert!(!ds.ways[0].nodes.contains(&1) && ds.ways[0].nodes.len() == 3);
        let middle_node = ds.ways[0].nodes[1];
        run(&mut ds, &[Prim::Node(middle_node)], disconnect);
        assert_eq!(ds.ways[0].nodes, vec![0, 2]);
    }
}
