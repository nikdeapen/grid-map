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
        Self {
            shape: dims.into(),
            cells,
        }
    }
}

impl<T: Clone> GridMap<T> {
    //! Construction: Clone

    /// Creates a new grid map with the cloned `cell`.
    pub fn new_clone(dims: Dim, cell: T) -> Self {
        Self {
            shape: dims.into(),
            cells: vec![cell; dims.size()],
        }
    }
}

impl<T: Default> GridMap<T> {
    //! Construction: Default

    /// Creates a new grid map with the default cell.
    pub fn new_default(dims: Dim) -> Self {
        Self::new(dims, |_| T::default())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, GridMap, Loc};

    #[test]
    fn new() {
        let dims: Dim = Dim::new(3, 2);
        let map: GridMap<Loc> = GridMap::new(dims, |loc| loc);
        for loc in dims.locs() {
            assert_eq!(*map.get(loc), loc);
        }
    }

    #[test]
    fn new_clone() {
        let dims: Dim = Dim::new(3, 3);
        let map: GridMap<u8> = GridMap::new_clone(dims, 42);
        for loc in dims.locs() {
            assert_eq!(*map.get(loc), 42);
        }
    }

    #[test]
    fn new_default() {
        let dims: Dim = Dim::new(2, 2);
        let map: GridMap<u8> = GridMap::new_default(dims);
        for loc in dims.locs() {
            assert_eq!(*map.get(loc), 0);
        }
    }
}
