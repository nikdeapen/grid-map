use crate::{Dim, Dir, Loc, Shape, Wrap};
use std::collections::VecDeque;

/// Gets the fewest steps from the `from` location to each location of the `shape`.
///
/// # Note
/// - It walks from neighbor to neighbor.
fn walked(from: Loc, shape: Shape) -> Vec<Option<usize>> {
    let dim: Dim = shape.dim();
    let index = |loc: Loc| -> usize { loc.y as usize * dim.w as usize + loc.x as usize };
    let mut steps: Vec<Option<usize>> = vec![None; dim.size()];
    let mut queue: VecDeque<Loc> = VecDeque::default();
    steps[index(from)] = Some(0);
    queue.push_back(from);
    while let Some(loc) = queue.pop_front() {
        let next: usize = steps[index(loc)].unwrap_or_default() + 1;
        for neighbor in Dir::ALL
            .into_iter()
            .filter_map(|dir: Dir| loc.neighbor(dir, shape))
        {
            if steps[index(neighbor)].is_none() {
                steps[index(neighbor)] = Some(next);
                queue.push_back(neighbor);
            }
        }
    }
    steps
}

#[test]
fn distance() {
    let test_cases: &[Shape] = &[
        Shape::new(Dim::new(5, 3), Wrap::NONE),
        Shape::new(Dim::new(6, 4), Wrap::NONE),
        Shape::new(Dim::new(6, 4), Wrap::new(true, false)),
        Shape::new(Dim::new(6, 4), Wrap::new(false, true)),
        Shape::new(Dim::new(6, 4), Wrap::new(true, true)),
        Shape::new(Dim::new(6, 3), Wrap::new(true, false)),
        Shape::new(Dim::new(5, 4), Wrap::new(false, true)),
        Shape::new(Dim::new(10, 8), Wrap::new(true, true)),
    ];
    for &shape in test_cases {
        for from in shape.dim().locs() {
            let walked: Vec<Option<usize>> = walked(from, shape);
            for (to, steps) in shape.dim().locs().zip(walked) {
                assert_eq!(Some(from.distance(to, shape)), steps, "{shape} {from} {to}");
            }
        }
    }
}
