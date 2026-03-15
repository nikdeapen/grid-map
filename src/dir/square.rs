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

    /// All directions.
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

impl Display for Dir {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(test)]
mod tests {
    use crate::Dir;

    #[test]
    fn opposite_roundtrip() {
        for dir in Dir::ALL {
            assert_eq!(dir.opposite().opposite(), dir);
        }
    }

    #[test]
    fn opposite_not_self() {
        for dir in Dir::ALL {
            assert_ne!(dir.opposite(), dir);
        }
    }

    #[test]
    fn left_right_inverse() {
        for dir in Dir::ALL {
            assert_eq!(dir.left().right(), dir);
            assert_eq!(dir.right().left(), dir);
        }
    }

    #[test]
    fn four_rights_make_a_circle() {
        for dir in Dir::ALL {
            assert_eq!(dir.right().right().right().right(), dir);
        }
    }

    #[test]
    fn four_lefts_make_a_circle() {
        for dir in Dir::ALL {
            assert_eq!(dir.left().left().left().left(), dir);
        }
    }

    #[test]
    fn all_unique() {
        for (i, a) in Dir::ALL.iter().enumerate() {
            for (j, b) in Dir::ALL.iter().enumerate() {
                if i != j {
                    assert_ne!(a, b);
                }
            }
        }
    }
}
