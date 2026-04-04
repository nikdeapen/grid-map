use crate::{DimLocs, Loc, Scale};
use std::fmt::{Debug, Display, Formatter};

/// Two-dimensional grid dimensions.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Default)]
pub struct Dim {
    pub w: Scale,
    pub h: Scale,
}

impl Dim {
    //! Construction

    /// Creates new dimensions.
    pub const fn new(w: Scale, h: Scale) -> Self {
        Self { w, h }
    }
}

impl From<(Scale, Scale)> for Dim {
    fn from((w, h): (Scale, Scale)) -> Self {
        Self { w, h }
    }
}

impl From<Dim> for (Scale, Scale) {
    fn from(dims: Dim) -> Self {
        (dims.w, dims.h)
    }
}

impl Dim {
    //! Properties

    /// Gets the size.
    pub const fn size(self) -> usize {
        self.w as usize * self.h as usize
    }

    /// Checks if the `loc` is within the dimensions.
    pub const fn contains(self, loc: Loc) -> bool {
        loc.x < self.w && loc.y < self.h
    }
}

impl Dim {
    //! Iteration

    /// Creates an iterator for the locations within the dimensions.
    pub fn locs(self) -> DimLocs {
        DimLocs::from(self)
    }
}

impl Debug for Dim {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for Dim {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.w, self.h)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, Loc, Scale};

    #[test]
    fn size() {
        let test_cases: &[(Scale, Scale, usize)] = &[
            (3, 4, 12), // standard
            (0, 5, 0),  // zero width
            (5, 0, 0),  // zero height
            (1, 1, 1),  // minimum non-zero
            (
                Scale::MAX,
                Scale::MAX,
                Scale::MAX as usize * Scale::MAX as usize,
            ), // max scale
        ];

        for &(w, h, expected) in test_cases {
            assert_eq!(Dim::new(w, h).size(), expected);
        }
    }

    #[test]
    fn contains() {
        let test_cases: &[(Dim, Loc, bool)] = &[
            (Dim::new(3, 3), Loc::new(0, 0), true),  // origin
            (Dim::new(3, 3), Loc::new(2, 2), true),  // max corner
            (Dim::new(3, 3), Loc::new(1, 0), true),  // interior
            (Dim::new(3, 3), Loc::new(3, 0), false), // x out of bounds
            (Dim::new(3, 3), Loc::new(0, 3), false), // y out of bounds
            (Dim::new(3, 3), Loc::new(3, 3), false), // both out of bounds
            (Dim::new(0, 0), Loc::new(0, 0), false), // zero dimensions
        ];

        for &(dim, loc, expected) in test_cases {
            assert_eq!(dim.contains(loc), expected);
        }
    }
}
