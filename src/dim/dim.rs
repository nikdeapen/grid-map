use crate::{Loc, Scale};
use std::fmt::{Debug, Display, Formatter};

/// Two-dimensional grid dimensions.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Default)]
pub struct Dim {
    pub w: Scale,
    pub h: Scale,
}

impl Dim {
    //! Construction

    /// Creates new dimensions
    pub const fn new(w: Scale, h: Scale) -> Self {
        Self { w, h }
    }
}

impl From<(Scale, Scale)> for Dim {
    fn from((w, h): (Scale, Scale)) -> Self {
        Self { w, h }
    }
}

impl Dim {
    //! Properties

    /// Gets the size.
    pub fn size(&self) -> usize {
        self.w as usize * self.h as usize
    }

    /// Checks if the `loc` is within the dimensions.
    pub const fn contains(&self, loc: Loc) -> bool {
        loc.x < self.w && loc.y < self.h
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
        let dim: Dim = Dim::new(3, 4);
        assert_eq!(dim.size(), 12);
    }

    #[test]
    fn size_zero() {
        let dim: Dim = Dim::new(0, 5);
        assert_eq!(dim.size(), 0);
    }

    #[test]
    fn size_max() {
        let dim: Dim = Dim::new(Scale::MAX, Scale::MAX);
        let expected: usize = Scale::MAX as usize * Scale::MAX as usize;
        assert_eq!(dim.size(), expected);
    }

    #[test]
    fn contains_inside() {
        let dim: Dim = Dim::new(3, 3);
        assert!(dim.contains(Loc::new(0, 0)));
        assert!(dim.contains(Loc::new(2, 2)));
        assert!(dim.contains(Loc::new(1, 0)));
    }

    #[test]
    fn contains_outside() {
        let dim: Dim = Dim::new(3, 3);
        assert!(!dim.contains(Loc::new(3, 0)));
        assert!(!dim.contains(Loc::new(0, 3)));
        assert!(!dim.contains(Loc::new(3, 3)));
    }

    #[test]
    fn contains_zero_dim() {
        let dim: Dim = Dim::new(0, 0);
        assert!(!dim.contains(Loc::new(0, 0)));
    }
}
