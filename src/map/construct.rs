use crate::{Dim, GridMap, Loc};

impl<T> GridMap<T> {
    //! Construction

    /// Creates a new grid map with the `cell_fn`.
    pub fn new<F>(dims: Dim, cell_fn: F) -> Self
    where
        F: Fn(Loc) -> T,
    {
        let mut cells: Vec<T> = Vec::with_capacity(dims.size());
        for i in 0..dims.size() {
            let loc: Loc = Self::loc(dims, i);
            cells.push(cell_fn(loc));
        }
        Self { dims, cells }
    }
}

impl<T: Clone> GridMap<T> {
    //! Construction: Clone

    /// Creates a new grid map with the cloned `cell`.
    pub fn new_clone(dims: Dim, cell: T) -> Self {
        Self::new(dims, |_| cell.clone())
    }
}

impl<T: Default> GridMap<T> {
    //! Construction: Default

    /// Creates a new grid map with the default cell.
    pub fn new_default(dims: Dim) -> Self {
        Self::new(dims, |_| T::default())
    }
}
