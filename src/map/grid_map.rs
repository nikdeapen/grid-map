use crate::Dim;
use std::fmt::{Debug, Display, Formatter};

/// A two-dimensional grid map.
#[derive(Clone, Eq, PartialEq)]
pub struct GridMap<T> {
    pub(in crate::map) dims: Dim,
    pub(in crate::map) cells: Vec<T>,
}

impl<T> GridMap<T> {
    //! Properties

    /// Gets the dimensions.
    pub const fn dims(&self) -> Dim {
        self.dims
    }
}

impl<T> Debug for GridMap<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl<T> Display for GridMap<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "map[{}]", self.dims)
    }
}
