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

fn overlay(subject: &[Shape], clip: &[Shape], rule: OverlayRule, fill: FillRule) -> Vec<Shape> {
    let mut options = OverlayOptions::<f64>::default();
    options.preserve_input_collinear = true;
    options.preserve_output_collinear = true;
    options.min_output_area = SLIVER_AREA;
    let (subject, clip) = (subject.to_vec(), clip.to_vec());
    FloatOverlay::with_subj_and_clip_custom(&subject, &clip, options, Solver::default()).overlay(rule, fill)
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
    fn union_and_intersection() {
        let joined = union(&[square(0.0, 0.0, 4.0), square(4.0, 0.0, 4.0)]);
        assert_eq!(joined.len(), 1);
        assert!((area(&joined[0]) - 32.0).abs() < 1e-6);
        assert!(intersection(&[square(0.0, 0.0, 4.0)], &[square(4.0, 0.0, 4.0)]).is_empty());
        assert_eq!(union(&[square(0.0, 0.0, 1.0), square(5.0, 0.0, 1.0)]).len(), 2);
    }
}
