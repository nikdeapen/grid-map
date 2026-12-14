use crate::{Corner, Dim, Edge, Loc, Shape, Wrap};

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
fn edges_are_symmetric_across_all_wraps() {
    for shape in shapes() {
        for loc in shape.dim().locs() {
            for corner in Corner::of(loc) {
                for (edge, other) in corner.edges(shape).into_iter().flatten() {
                    let back: bool = other.edges(shape).into_iter().flatten().any(
                        |(back_edge, back_corner): (Edge, Corner)| {
                            back_edge == edge && back_corner == corner
                        },
                    );
                    assert!(back, "{shape} {corner} -> {edge} -> {other}");
                    let endpoints: [Corner; 2] = edge
                        .corners(shape)
                        .expect("interior corner edge should have both corners");
                    assert!(
                        endpoints == [corner, other] || endpoints == [other, corner],
                        "{shape} {edge} endpoints {endpoints:?} != [{corner}, {other}]"
                    );
                }
            }
        }
    }
}

#[test]
fn touching_edges_contain_all_interior_edges_and_share_corner_tiles() {
    for shape in shapes() {
        for loc in shape.dim().locs() {
            for corner in Corner::of(loc) {
                let Some(tiles) = corner.tiles(shape) else {
                    assert!(corner.touching_edges(shape).is_none());
                    continue;
                };
                let touching = corner
                    .touching_edges(shape)
                    .expect("interior corner should have touching edges");
                for edge in touching {
                    let [a, b]: [Loc; 2] = edge.tiles(shape).expect("touching edge has 2 tiles");
                    assert!(
                        tiles.contains(&a) && tiles.contains(&b),
                        "{shape} {corner} edge {edge} tiles [{a}, {b}] not in {tiles:?}"
                    );
                }
                for (edge, _) in corner.edges(shape).into_iter().flatten() {
                    assert!(
                        touching.contains(&edge),
                        "{shape} {corner} missing edge {edge} in touching_edges"
                    );
                }
            }
        }
    }
}

#[cfg(feature = "hex-pointy")]
#[test]
fn touching_edges_includes_border_vertical_edges() {
    use crate::Dir;

    let shape: Shape = Shape::new(Dim::new(6, 5), Wrap::new(true, false));
    let north: Corner = Corner::top(Loc::new(2, 1));
    assert!(north.edges(shape)[2].is_none());
    let north_touching: [Edge; 3] = north.touching_edges(shape).expect("north touching edges");
    assert_eq!(north_touching[2].dir(), Dir::West);
    assert_eq!(north_touching[2].tile().y, 0);

    let south: Corner = Corner::bottom(Loc::new(2, 3));
    assert!(south.edges(shape)[2].is_none());
    let south_touching: [Edge; 3] = south.touching_edges(shape).expect("south touching edges");
    assert_eq!(south_touching[2].dir(), Dir::West);
    assert_eq!(south_touching[2].tile().y, 4);
}
