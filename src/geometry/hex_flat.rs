use crate::geometry::round_axial;
use crate::{Corner, Dim, Dir, Layout, Loc, Point};

impl Layout {
    //! Constants

    /// The distance between the middles of 2 columns, in tiles. (√3/2)
    pub const COLUMN_SPACING: f64 = 0.866_025_403_784_438_6;

    /// The distance from the middle of a tile to its corners, in tiles. (1/√3)
    pub const CORNER_RADIUS: f64 = 0.577_350_269_189_625_8;
}

impl Layout {
    //! Tiles
    //!
    //! # Note
    //! - The hexes are flat at the top and bottom, and a tile tall.
    //! - Odd columns are shifted half a tile south.

    /// Gets the middle of the tile at the `loc`.
    pub fn middle(self, loc: Loc) -> Point {
        let y: f64 = f64::from(loc.y) + 0.5 * f64::from(loc.x % 2);
        Point::new(f64::from(loc.x) * Self::COLUMN_SPACING, y)
    }

    /// Gets the position of the `corner` in space.
    pub fn corner(self, corner: Corner) -> Point {
        let middle: Point = self.middle(corner.tile());
        let dx: f64 = if corner.is_west() {
            -Self::CORNER_RADIUS
        } else {
            Self::CORNER_RADIUS
        };
        Point::new(middle.x + dx, middle.y)
    }

    /// Gets the step from the middle of a tile to its neighbor's in the `dir`.
    pub const fn step(self, dir: Dir) -> Point {
        match dir {
            Dir::North => Point::new(0.0, -1.0),
            Dir::NorthEast => Point::new(Self::COLUMN_SPACING, -0.5),
            Dir::SouthEast => Point::new(Self::COLUMN_SPACING, 0.5),
            Dir::South => Point::new(0.0, 1.0),
            Dir::SouthWest => Point::new(-Self::COLUMN_SPACING, 0.5),
            Dir::NorthWest => Point::new(-Self::COLUMN_SPACING, -0.5),
        }
    }

    /// Gets the size of the grid in space, which its copies are apart.
    pub fn span(self) -> Point {
        let dim: Dim = self.shape().dim();
        Point::new(f64::from(dim.w) * Self::COLUMN_SPACING, f64::from(dim.h))
    }

    /// Gets the location of the tile the `point` is in.
    ///
    /// # Note
    /// - It wraps across the edges that join, and is `None` past the others.
    pub fn loc_at(self, point: Point) -> Option<Loc> {
        let q: f64 = point.x / Self::COLUMN_SPACING;
        let [q, r]: [i64; 2] = round_axial(q, point.y - 0.5 * q);
        self.shape().loc(q, r + (q - (q & 1)) / 2)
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
            (Loc::new(0, 2), Point::new(0.0, 2.0)),
            (Loc::new(1, 0), Point::new(Layout::COLUMN_SPACING, 0.5)),
            (
                Loc::new(2, 3),
                Point::new(2.0 * Layout::COLUMN_SPACING, 3.0),
            ),
        ];
        for &(loc, expected) in test_cases {
            assert_eq!(layout.middle(loc), expected, "loc={loc}");
        }
    }
}
