use crate::{Point, Shape};

/// Where the tiles of a grid lie in space.
///
/// # Note
/// - The tiles are a tile across, and the middle of the first tile is at (0, 0).
/// - It's the only part of the library that uses floats, for drawing a grid.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Layout {
    shape: Shape,
}

impl Layout {
    //! Construction

    /// Creates the layout of a grid of the `shape`.
    pub const fn new(shape: Shape) -> Self {
        Self { shape }
    }
}

impl Layout {
    //! Properties

    /// Gets the shape.
    pub const fn shape(self) -> Shape {
        self.shape
    }
}

impl Layout {
    //! Copies
    //!
    //! # Note
    //! - Across the edges that join, each point has copies a span apart.

    /// Gets the copy of the `point` from 0 up to the span, along the axes that wrap.
    pub fn wrap(self, point: Point) -> Point {
        let span: Point = self.span();
        let x: f64 = if self.shape.wrap().x {
            point.x.rem_euclid(span.x)
        } else {
            point.x
        };
        let y: f64 = if self.shape.wrap().y {
            point.y.rem_euclid(span.y)
        } else {
            point.y
        };
        Point::new(x, y)
    }

    /// Gets the copy of the `point` nearest the `near` point, along the axes that wrap.
    pub fn nearest_copy(self, point: Point, near: Point) -> Point {
        let span: Point = self.span();
        let spans = |from: f64, to: f64, span: f64| -> f64 { ((to - from) / span).round() * span };
        let x: f64 = if self.shape.wrap().x {
            spans(point.x, near.x, span.x)
        } else {
            0.0
        };
        let y: f64 = if self.shape.wrap().y {
            spans(point.y, near.y, span.y)
        } else {
            0.0
        };
        Point::new(point.x + x, point.y + y)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Corner, Dim, Dir, Layout, Loc, Point, Shape, Wrap};

    /// Gets the layouts the tests run on.
    fn layouts() -> Vec<Layout> {
        [
            Wrap::NONE,
            Wrap::new(true, false),
            Wrap::new(false, true),
            Wrap::new(true, true),
        ]
        .map(|wrap: Wrap| Layout::new(Shape::new(Dim::new(6, 4), wrap)))
        .into()
    }

    /// Gets the `point` moved by the `share` of the `step`.
    fn along(point: Point, step: Point, share: f64) -> Point {
        Point::new(point.x + share * step.x, point.y + share * step.y)
    }

    #[test]
    fn steps() {
        for layout in layouts() {
            // The unchecked neighbors of the interior tiles stay on the grid.
            let dim: Dim = layout.shape().dim();
            let interior = |loc: &Loc| -> bool {
                (1..dim.w - 1).contains(&loc.x) && (1..dim.h - 1).contains(&loc.y)
            };
            for loc in dim.locs().filter(interior) {
                for dir in Dir::ALL {
                    let middle: Point = layout.middle(loc);
                    let step: Point = layout.step(dir);
                    assert!((step.x.hypot(step.y) - 1.0).abs() < 1e-9, "dir={dir}");
                    let next: Point = layout.middle(loc.neighbor_unchecked(dir));
                    assert!(
                        (next.x - middle.x - step.x).abs() < 1e-9,
                        "loc={loc} dir={dir}"
                    );
                    assert!(
                        (next.y - middle.y - step.y).abs() < 1e-9,
                        "loc={loc} dir={dir}"
                    );
                }
            }
        }
    }

    #[test]
    fn loc_at() {
        for layout in layouts() {
            for loc in layout.shape().dim().locs() {
                let middle: Point = layout.middle(loc);
                assert_eq!(layout.loc_at(middle), Some(loc), "{layout:?} loc={loc}");
                for dir in Dir::ALL {
                    let step: Point = layout.step(dir);
                    let next: Option<Loc> = loc.neighbor(dir, layout.shape());
                    let inside: Point = along(middle, step, 0.45);
                    let outside: Point = along(middle, step, 0.55);
                    assert_eq!(layout.loc_at(inside), Some(loc), "loc={loc} dir={dir}");
                    assert_eq!(
                        layout.loc_at(outside),
                        next,
                        "{layout:?} loc={loc} dir={dir}"
                    );
                }
            }
        }
    }

    #[test]
    fn copies() {
        for layout in layouts() {
            let span: Point = layout.span();
            let point: Point = Point::new(1.3, 0.7);
            let far: Point = Point::new(point.x + 2.0 * span.x, point.y - 3.0 * span.y);
            let wrapped: Point = layout.wrap(far);
            let near: Point = layout.nearest_copy(far, point);
            let wrap: Wrap = layout.shape().wrap();
            assert_eq!(wrap.x, (wrapped.x - point.x).abs() < 1e-9, "{layout:?}");
            assert_eq!(wrap.y, (wrapped.y - point.y).abs() < 1e-9, "{layout:?}");
            assert_eq!(wrap.x, (near.x - point.x).abs() < 1e-9, "{layout:?}");
            assert_eq!(wrap.y, (near.y - point.y).abs() < 1e-9, "{layout:?}");
            if wrap.x && wrap.y {
                assert_eq!(layout.loc_at(far), layout.loc_at(point), "{layout:?}");
            }
        }
    }

    #[test]
    fn corners_are_equidistant_from_their_tiles() {
        for layout in layouts() {
            let shape: Shape = layout.shape();
            for loc in shape.dim().locs() {
                for corner in Corner::of(loc) {
                    let Some(tiles) = corner.tiles(shape) else {
                        continue;
                    };
                    let point: Point = layout.corner(corner);
                    for tile in tiles {
                        let middle: Point = layout.nearest_copy(layout.middle(tile), point);
                        let distance: f64 = (middle.x - point.x).hypot(middle.y - point.y);
                        assert!(
                            (distance - Layout::CORNER_RADIUS).abs() < 1e-9,
                            "{layout:?} {corner} tile={tile} distance={distance}"
                        );
                    }
                }
            }
        }
    }
}
