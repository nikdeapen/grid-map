use crate::Scale;
use std::fmt::{Debug, Display, Formatter};

/// A two-dimensional grid location.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Default)]
pub struct Loc {
    pub x: Scale,
    pub y: Scale,
}

impl Loc {
    //! Construction

    /// Creates a new location
    pub const fn new(x: Scale, y: Scale) -> Self {
        Self { x, y }
    }
}

impl From<(Scale, Scale)> for Loc {
    fn from((x, y): (Scale, Scale)) -> Self {
        Self { x, y }
    }
}

impl From<Loc> for (Scale, Scale) {
    fn from(loc: Loc) -> Self {
        (loc.x, loc.y)
    }
}

impl Debug for Loc {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for Loc {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
