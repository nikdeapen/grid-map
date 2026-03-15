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

    /// All directions.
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

impl Display for crate::Dir {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
