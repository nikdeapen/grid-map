use std::fmt::{Display, Formatter};

/// A direction on a square grid.
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    //! Constants

    /// All directions. (clockwise from north)
    pub const ALL: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];
}

impl Dir {
    //! Properties

    /// Gets the opposite direction.
    pub const fn opposite(self) -> Self {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }

    /// Gets the direction to the left (counter-clockwise).
    pub const fn left(self) -> Self {
        match self {
            Dir::North => Dir::West,
            Dir::East => Dir::North,
            Dir::South => Dir::East,
            Dir::West => Dir::South,
        }
    }

    /// Gets the direction to the right (clockwise).
    pub const fn right(self) -> Self {
        match self {
            Dir::North => Dir::East,
            Dir::East => Dir::South,
            Dir::South => Dir::West,
            Dir::West => Dir::North,
        }
    }
}

impl Dir {
    //! Geometry

    /// Gets the step from the middle of a tile to its neighbor's, in tiles east and south.
    pub const fn step(self) -> [f64; 2] {
        match self {
            Dir::North => [0.0, -1.0],
            Dir::East => [1.0, 0.0],
            Dir::South => [0.0, 1.0],
            Dir::West => [-1.0, 0.0],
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
            assert_eq!(dir.right().right().right().right(), dir);
            assert_eq!(dir.left().left().left().left(), dir);
        }
    }
}
