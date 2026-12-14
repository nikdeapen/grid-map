use crate::{Corner, Dim, Dir, Layout, Loc, Point};

impl Layout {
    //! Constants

    /// The distance from the middle of a tile to its corners, in tiles. (√2/2)
    pub const CORNER_RADIUS: f64 = std::f64::consts::FRAC_1_SQRT_2;
}

impl Layout {
    //! Tiles

    /// Gets the middle of the tile at the `loc`.
    pub fn middle(self, loc: Loc) -> Point {
        Point::new(f64::from(loc.x), f64::from(loc.y))
    }

    /// Gets the position of the `corner` in space.
    pub fn corner(self, corner: Corner) -> Point {
        let middle: Point = self.middle(corner.tile());
        Point::new(middle.x - 0.5, middle.y - 0.5)
    }

    /// Gets the step from the middle of a tile to its neighbor's in the `dir`.
    pub const fn step(self, dir: Dir) -> Point {
        match dir {
            Dir::North => Point::new(0.0, -1.0),
            Dir::East => Point::new(1.0, 0.0),
            Dir::South => Point::new(0.0, 1.0),
            Dir::West => Point::new(-1.0, 0.0),
        }
    }

    /// Gets the size of the grid in space, which its copies are apart.
    pub fn span(self) -> Point {
        let dim: Dim = self.shape().dim();
        Point::new(f64::from(dim.w), f64::from(dim.h))
    }

    /// Gets the location of the tile the `point` is in.
    ///
    /// # Note
    /// - It wraps across the edges that join, and is `None` past the others.
    pub fn loc_at(self, point: Point) -> Option<Loc> {
        self.shape()
            .loc(point.x.round() as i64, point.y.round() as i64)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, Layout, Loc, Point};

    #[test]
    fn middle() {
        let layout: Layout = Layout::new(Dim::new(4, 4).into());
        let test_cases: &[(Loc, Point)] = &[
            (Loc::new(0, 0), Point::new(0.0, 0.0)),
            (Loc::new(3, 2), Point::new(3.0, 2.0)),
        ];
        for &(loc, expected) in test_cases {
            assert_eq!(layout.middle(loc), expected, "loc={loc}");
        }
    }
}
