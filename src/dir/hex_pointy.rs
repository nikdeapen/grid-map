use crate::Loc;
use std::fmt::{Display, Formatter};

/// A direction on a hex grid with pointy tops.
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Dir {
    NorthEast,
    East,
    SouthEast,
    SouthWest,
    West,
    NorthWest,
}

impl Dir {
    //! Constants

    /// All directions. (clockwise from northeast)
    pub const ALL: [Dir; 6] = [
        Dir::NorthEast,
        Dir::East,
        Dir::SouthEast,
        Dir::SouthWest,
        Dir::West,
        Dir::NorthWest,
    ];
}

impl Dir {
    //! Properties

    /// Gets the opposite direction.
    pub const fn opposite(self) -> Self {
        match self {
            Dir::NorthEast => Dir::SouthWest,
            Dir::East => Dir::West,
            Dir::SouthEast => Dir::NorthWest,
            Dir::SouthWest => Dir::NorthEast,
            Dir::West => Dir::East,
            Dir::NorthWest => Dir::SouthEast,
        }
    }

    /// Gets the direction to the left (counter-clockwise).
    pub const fn left(self) -> Self {
        match self {
            Dir::NorthEast => Dir::NorthWest,
            Dir::East => Dir::NorthEast,
            Dir::SouthEast => Dir::East,
            Dir::SouthWest => Dir::SouthEast,
            Dir::West => Dir::SouthWest,
            Dir::NorthWest => Dir::West,
        }
    }

    /// Gets the direction to the right (clockwise).
    pub const fn right(self) -> Self {
        match self {
            Dir::NorthEast => Dir::East,
            Dir::East => Dir::SouthEast,
            Dir::SouthEast => Dir::SouthWest,
            Dir::SouthWest => Dir::West,
            Dir::West => Dir::NorthWest,
            Dir::NorthWest => Dir::NorthEast,
        }
    }
}

impl Dir {
    //! Geometry

    /// Gets the step from the middle of a tile to its neighbor's, in tiles east and south.
    pub const fn step(self) -> [f64; 2] {
        match self {
            Dir::NorthEast => [0.5, -Loc::ROW_SPACING],
            Dir::East => [1.0, 0.0],
            Dir::SouthEast => [0.5, Loc::ROW_SPACING],
            Dir::SouthWest => [-0.5, Loc::ROW_SPACING],
            Dir::West => [-1.0, 0.0],
            Dir::NorthWest => [-0.5, -Loc::ROW_SPACING],
        }
    }
}

impl Display for Dir {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(test)]
mod tests {
    use crate::Dir;

    #[test]
    fn opposite() {
        for dir in Dir::ALL {
            assert_ne!(dir.opposite(), dir);
            assert_eq!(dir.opposite().opposite(), dir);
        }
    }

    #[test]
    fn step() {
        for dir in Dir::ALL {
            let [x, y]: [f64; 2] = dir.step();
            assert!((x.hypot(y) - 1.0).abs() < 1e-9, "dir={dir}");
        }
    }

    #[test]
    fn left_right() {
        for dir in Dir::ALL {
            assert_ne!(dir.left(), dir);
            assert_ne!(dir.right(), dir);
            assert_eq!(dir.left().right(), dir);
            assert_eq!(dir.right().left(), dir);
            assert_eq!(dir.right().right().right().right().right().right(), dir);
            assert_eq!(dir.left().left().left().left().left().left(), dir);
        }
    }
}
