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
        // todo -- overflow on u32 - 32 bit machines?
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
