use crate::{Dim, Shape, Wrap};
use std::fmt::{Debug, Display, Formatter};

/// A two-dimensional grid map.
#[derive(Clone, Eq, PartialEq)]
pub struct GridMap<T> {
    pub(in crate::map) shape: Shape,
    pub(in crate::map) cells: Vec<T>,
}

impl<T> GridMap<T> {
    //! Properties

    /// Gets the dimensions.
    pub const fn dims(&self) -> Dim {
        self.shape.dim()
    }

    /// Gets the shape.
    pub const fn shape(&self) -> Shape {
        self.shape
    }
}

impl<T> GridMap<T> {
    //! Builders

    /// Gets the grid map with the `wrap`.
    ///
    /// # Note
    /// - The dimensions must allow the wrap. (see [Shape::new])
    pub fn with_wrap(mut self, wrap: Wrap) -> Self {
        self.shape = Shape::new(self.shape.dim(), wrap);
        self
    }
}

impl<T> Debug for GridMap<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl<T> Display for GridMap<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "map[{}]", self.shape)
    }
}
