use crate::geometry::round_axial;
use crate::{Corner, Dim, Dir, Layout, Loc, Point};

impl Layout {
    //! Constants

    /// The distance between the middles of 2 rows, in tiles. (√3/2)
    pub const ROW_SPACING: f64 = 0.866_025_403_784_438_6;

    /// The distance from the middle of a tile to its corners, in tiles. (1/√3)
    pub const CORNER_RADIUS: f64 = 0.577_350_269_189_625_8;
}

impl Layout {
    //! Tiles
    //!
    //! # Note
    //! - The hexes are pointy at the top and bottom, and a tile wide.
    //! - Odd rows are shifted half a tile east.

    /// Gets the middle of the tile at the `loc`.
    pub fn middle(self, loc: Loc) -> Point {
        let x: f64 = f64::from(loc.x) + 0.5 * f64::from(loc.y % 2);
        Point::new(x, f64::from(loc.y) * Self::ROW_SPACING)
    }

    /// Gets the position of the `corner` in space.
    pub fn corner(self, corner: Corner) -> Point {
        let middle: Point = self.middle(corner.tile());
        let dy: f64 = if corner.is_top() {
            -Self::CORNER_RADIUS
        } else {
            Self::CORNER_RADIUS
        };
        Point::new(middle.x, middle.y + dy)
    }

    /// Gets the step from the middle of a tile to its neighbor's in the `dir`.
    pub const fn step(self, dir: Dir) -> Point {
        match dir {
            Dir::NorthEast => Point::new(0.5, -Self::ROW_SPACING),
            Dir::East => Point::new(1.0, 0.0),
            Dir::SouthEast => Point::new(0.5, Self::ROW_SPACING),
            Dir::SouthWest => Point::new(-0.5, Self::ROW_SPACING),
            Dir::West => Point::new(-1.0, 0.0),
            Dir::NorthWest => Point::new(-0.5, -Self::ROW_SPACING),
        }
    }

    /// Gets the size of the grid in space, which its copies are apart.
    pub fn span(self) -> Point {
        let dim: Dim = self.shape().dim();
        Point::new(f64::from(dim.w), f64::from(dim.h) * Self::ROW_SPACING)
    }

    /// Gets the location of the tile the `point` is in.
    ///
    /// # Note
    /// - It wraps across the edges that join, and is `None` past the others.
    pub fn loc_at(self, point: Point) -> Option<Loc> {
        let r: f64 = point.y / Self::ROW_SPACING;
        let [q, r]: [i64; 2] = round_axial(point.x - 0.5 * r, r);
        self.shape().loc(q + (r - (r & 1)) / 2, r)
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
            (Loc::new(2, 0), Point::new(2.0, 0.0)),
            (Loc::new(0, 1), Point::new(0.5, Layout::ROW_SPACING)),
            (Loc::new(3, 2), Point::new(3.0, 2.0 * Layout::ROW_SPACING)),
        ];
        for &(loc, expected) in test_cases {
            assert_eq!(layout.middle(loc), expected, "loc={loc}");
        }
    }
}
