use crate::{Corner, Dim, Dir, Edge, Loc, Shape, Wrap};

/// Gets shapes covering all 4 wrap modes.
fn shapes() -> [Shape; 4] {
    [
        Wrap::NONE,
        Wrap::new(true, false),
        Wrap::new(false, true),
        Wrap::new(true, true),
    ]
    .map(|wrap: Wrap| Shape::new(Dim::new(6, 4), wrap))
}

#[test]
fn from_dir_is_symmetric_and_matches_tiles() {
    for shape in shapes() {
        for loc in shape.dim().locs() {
            for dir in Dir::ALL {
                let edge: Option<Edge> = Edge::from_dir(loc, dir, shape);
                match loc.neighbor(dir, shape) {
                    Some(across) if across != loc => {
                        let edge: Edge = edge.expect("expected edge for valid neighbor");
                        let reverse: Option<Edge> = Edge::from_dir(across, dir.opposite(), shape);
                        assert_eq!(Some(edge), reverse, "{shape} {loc} {dir}");
                        let [a, b]: [Loc; 2] = edge.tiles(shape).expect("edge should have tiles");
                        assert!(
                            (a == loc && b == across) || (a == across && b == loc),
                            "{shape} {edge}"
                        );
                    }
                    _ => assert_eq!(edge, None, "{shape} {loc} {dir}"),
                }
            }
        }
    }
}

#[test]
fn two_by_two_wrapped_grid_keeps_opposite_edges_distinct() {
    let shape: Shape = Shape::new(Dim::new(2, 2), Wrap::new(true, true));
    let loc: Loc = Loc::new(0, 0);
    for dir in Dir::ALL {
        let forward: Edge = Edge::from_dir(loc, dir, shape).expect("forward edge");
        let backward: Edge = Edge::from_dir(loc, dir.opposite(), shape).expect("opposite edge");
        assert_ne!(forward, backward, "{dir}");
    }
}

#[test]
fn single_tile_wrapped_axis_has_no_self_edges() {
    let shape: Shape = Shape::new(Dim::new(1, 2), Wrap::new(false, true));
    for loc in shape.dim().locs() {
        for dir in Dir::ALL {
            if let Some(edge) = Edge::from_dir(loc, dir, shape) {
                let [a, b]: [Loc; 2] = edge.tiles(shape).expect("tiles for non-self edge");
                assert_ne!(a, b);
            }
        }
    }
}

#[test]
fn edge_corners_match_corner_edges() {
    for shape in shapes() {
        for loc in shape.dim().locs() {
            for dir in Dir::ALL {
                let Some(edge): Option<Edge> = Edge::from_dir(loc, dir, shape) else {
                    continue;
                };
                if let Some([c0, c1]) = edge.corners(shape) {
                    assert_ne!(c0, c1, "{shape} {edge}");
                    let forward: bool = c0
                        .edges(shape)
                        .into_iter()
                        .flatten()
                        .any(|(e, other): (Edge, Corner)| e == edge && other == c1);
                    let backward: bool = c1
                        .edges(shape)
                        .into_iter()
                        .flatten()
                        .any(|(e, other): (Edge, Corner)| e == edge && other == c0);
                    assert!(forward && backward, "{shape} {edge} {c0} {c1}");
                }
            }
        }
    }
}
