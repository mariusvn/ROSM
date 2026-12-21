//! Boolean operations on plan polygons (i_overlay), for the 3D building edit mode: a shape is an outer ring
//! (counter-clockwise) followed by its holes, in local metres. Points in the middle of straight sides are kept: they
//! are OSM nodes (the middle of a party wall, a corner of a part on the outline).

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::core::solver::Solver;
use i_overlay::float::overlay::{FloatOverlay, OverlayOptions};

pub type Point = [f64; 2];
pub type Ring = Vec<Point>;
pub type Shape = Vec<Ring>;

/// Pieces smaller than this (m²) are slivers left by rounding, not volumes.
const SLIVER_AREA: f64 = 0.05;
/// Points this close (metres) become one node when written.
const WELD: f64 = 0.01;

fn overlay(subject: &[Shape], clip: &[Shape], rule: OverlayRule, fill: FillRule) -> Vec<Shape> {
    let mut options = OverlayOptions::<f64>::default();
    options.preserve_input_collinear = true;
    options.preserve_output_collinear = true;
    options.min_output_area = SLIVER_AREA;
    let (subject, clip) = (subject.to_vec(), clip.to_vec());
    let kept = |ring: &Ring| ring.len() >= 3 && ring_area(ring) >= SLIVER_AREA;
    FloatOverlay::with_subj_and_clip_custom(&subject, &clip, options, Solver::default())
        .overlay(rule, fill)
        .into_iter()
        .filter_map(|shape| {
            let mut rings = shape.into_iter().map(without_needles);
            let outer = rings.next().filter(kept)?;
            Some(std::iter::once(outer).chain(rings.filter(kept)).collect())
        })
        .collect()
}

/// The ring without the needles rounding leaves where two polygons share a side: a point drawn on a slanted side lands
/// a few nanometres inside it, and the result runs out to the next corner and back along a sliver of that width.
/// Written, its two sides weld into the same nodes and the way doubles back on itself: a wall with no thickness.
fn without_needles(mut ring: Ring) -> Ring {
    let distance = |a: Point, b: Point| (a[0] - b[0]).hypot(a[1] - b[1]);
    // the ring turns back at `point` and its shorter side lies along the longer one
    let needle_tip = |prev: Point, point: Point, next: Point| {
        let (incoming, outgoing) = ([point[0] - prev[0], point[1] - prev[1]], [next[0] - point[0], next[1] - point[1]]);
        if incoming[0] * outgoing[0] + incoming[1] * outgoing[1] >= 0.0 {
            return false;
        }
        let (along, other_end) = if distance(prev, point) >= distance(point, next) { (incoming, next) } else { (outgoing, prev) };
        let length = along[0].hypot(along[1]);
        let offset = [other_end[0] - point[0], other_end[1] - point[1]];
        (along[0] * offset[1] - along[1] * offset[0]).abs() / length < WELD
    };
    'again: while ring.len() >= 3 {
        let count = ring.len();
        for i in 0..count {
            let (prev, point, next) = (ring[(i + count - 1) % count], ring[i], ring[(i + 1) % count]);
            if distance(prev, point) < WELD || needle_tip(prev, point, next) {
                ring.remove(i);
                continue 'again;
            }
        }
        break;
    }
    ring
}

pub fn difference(subject: &[Shape], clip: &[Shape]) -> Vec<Shape> {
    overlay(subject, clip, OverlayRule::Difference, FillRule::EvenOdd)
}

pub fn intersection(subject: &[Shape], clip: &[Shape]) -> Vec<Shape> {
    overlay(subject, clip, OverlayRule::Intersect, FillRule::EvenOdd)
}

/// Everything the shapes cover, overlapping ones merged.
pub fn union(shapes: &[Shape]) -> Vec<Shape> {
    if shapes.is_empty() {
        return Vec::new();
    }
    overlay(shapes, &[], OverlayRule::Union, FillRule::NonZero)
}

pub fn ring_area(ring: &[Point]) -> f64 {
    let count = ring.len();
    ((0..count).map(|i| ring[i][0] * ring[(i + 1) % count][1] - ring[(i + 1) % count][0] * ring[i][1]).sum::<f64>() / 2.0).abs()
}

pub fn area(shape: &Shape) -> f64 {
    shape.first().map_or(0.0, |outer| ring_area(outer)) - shape.iter().skip(1).map(|hole| ring_area(hole)).sum::<f64>()
}

fn centroid(ring: &[Point]) -> Point {
    let count = ring.len().max(1) as f64;
    [ring.iter().map(|p| p[0]).sum::<f64>() / count, ring.iter().map(|p| p[1]).sum::<f64>() / count]
}

/// Shapes without holes: a shape with one is cut in two by a line through the hole along `direction` (a unit
/// vector, the building's axis), again until none is left. A part with a hole would need a multipolygon.
pub fn without_holes(shapes: Vec<Shape>, direction: Point) -> Vec<Shape> {
    let mut done: Vec<Shape> = Vec::new();
    let mut pending = shapes;
    // each cut opens at least one hole; the bound only guards against a degenerate input
    for _ in 0..64 {
        let Some(shape) = pending.pop() else { break };
        if shape.len() <= 1 {
            done.push(shape);
            continue;
        }
        let through = centroid(&shape[1]);
        let reach: f64 = shape[0].iter().map(|p| (p[0] - through[0]).abs() + (p[1] - through[1]).abs()).fold(1.0, f64::max) * 2.0;
        let normal = [-direction[1], direction[0]];
        // the half plane on each side of the line, as a large rectangle
        let half = |side: f64| -> Shape {
            let corner = |along: f64, across: f64| [through[0] + direction[0] * along + normal[0] * across * side, through[1] + direction[1] * along + normal[1] * across * side];
            let ring = vec![corner(-reach, 0.0), corner(reach, 0.0), corner(reach, reach), corner(-reach, reach)];
            vec![if side > 0.0 { ring } else { ring.into_iter().rev().collect() }]
        };
        for side in [1.0, -1.0] {
            pending.extend(intersection(std::slice::from_ref(&shape), &[half(side)]));
        }
    }
    done.extend(pending);
    done.retain(|shape| area(shape) >= SLIVER_AREA);
    done.sort_by(|a, b| area(b).total_cmp(&area(a)));
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, y: f64, size: f64) -> Shape {
        vec![vec![[x, y], [x + size, y], [x + size, y + size], [x, y + size]]]
    }

    #[test]
    fn difference_keeps_the_nodes_on_straight_sides() {
        // a node in the middle of the bottom side stays in the result
        let with_middle = vec![vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]];
        let result = difference(&[with_middle], &[square(6.0, 6.0, 10.0)]);
        assert_eq!(result.len(), 1);
        assert!(result[0][0].iter().any(|p| (p[0] - 5.0).abs() < 1e-6 && p[1].abs() < 1e-6), "{:?}", result[0][0]);
        assert!((area(&result[0]) - 84.0).abs() < 1e-6);
    }

    #[test]
    fn holes_are_cut_away() {
        let with_hole = difference(&[square(0.0, 0.0, 10.0)], &[square(4.0, 4.0, 2.0)]);
        assert_eq!((with_hole.len(), with_hole[0].len()), (1, 2));
        let pieces = without_holes(with_hole, [1.0, 0.0]);
        assert_eq!(pieces.len(), 2);
        assert!(pieces.iter().all(|piece| piece.len() == 1));
        assert!((pieces.iter().map(area).sum::<f64>() - 96.0).abs() < 1e-6);
    }

    #[test]
    fn rounding_leaves_no_needles_on_shared_sides() {
        for step in 0..200 {
            let angle = 0.1 + step as f64 * 0.037;
            let (cos, sin) = (angle.cos(), angle.sin());
            let at = |x: f64, y: f64| [123.456 + x * cos - y * sin, -78.9 + x * sin + y * cos];
            // a 6 x 14 m part, slanted; the box takes its front 8 m: two corners on its long sides (as snapped onto
            // them), two on its front corners. Before the clean-up, most angles left a needle to a front corner.
            let part = vec![vec![at(0.0, 0.0), at(6.0, 0.0), at(6.0, 14.0), at(0.0, 14.0)]];
            let on = |a: Point, b: Point| [a[0] + (b[0] - a[0]) * 8.0 / 14.0, a[1] + (b[1] - a[1]) * 8.0 / 14.0];
            let [a, b, c, d] = [part[0][0], part[0][1], part[0][2], part[0][3]];
            let cutter = vec![vec![a, b, on(b, c), on(a, d)]];
            for (result, expected) in [(difference(&[part.clone()], &[cutter.clone()]), 36.0), (intersection(&[part], &[cutter]), 48.0)] {
                assert_eq!(result.len(), 1, "angle {angle}: {result:?}");
                assert_eq!(result[0][0].len(), 4, "angle {angle}: {:?}", result[0][0]);
                assert!((area(&result[0]) - expected).abs() < 1e-6, "angle {angle}");
            }
        }
        // a sharp corner is not a needle
        assert_eq!(without_needles(vec![[0.0, 0.0], [10.0, 0.0], [0.0, 0.5]]).len(), 3);
    }

    #[test]
    fn union_and_intersection() {
        let joined = union(&[square(0.0, 0.0, 4.0), square(4.0, 0.0, 4.0)]);
        assert_eq!(joined.len(), 1);
        assert!((area(&joined[0]) - 32.0).abs() < 1e-6);
        assert!(intersection(&[square(0.0, 0.0, 4.0)], &[square(4.0, 0.0, 4.0)]).is_empty());
        assert_eq!(union(&[square(0.0, 0.0, 1.0), square(5.0, 0.0, 1.0)]).len(), 2);
    }
}
