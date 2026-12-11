use std::ops::{Index, IndexMut};

use crate::{GridMap, Loc};

impl<T> GridMap<T> {
    //! Access

    /// Gets the cell at the location
    pub fn get(&self, loc: Loc) -> &T {
        debug_assert!(self.dims().contains(loc));

        let index: usize = self.index(loc);
        &self.cells[index]
    }

    /// Gets the mutable cell at the location
    pub fn get_mut(&mut self, loc: Loc) -> &mut T {
        debug_assert!(self.dims().contains(loc));

        let index: usize = self.index(loc);
        &mut self.cells[index]
    }

    /// Sets the cell at the location
    pub fn set(&mut self, loc: Loc, cell: T) {
        debug_assert!(self.dims().contains(loc));

        let index: usize = self.index(loc);
        self.cells[index] = cell;
    }
}

impl<T> Index<Loc> for GridMap<T> {
    type Output = T;

    fn index(&self, loc: Loc) -> &T {
        self.get(loc)
    }
}

impl<T> IndexMut<Loc> for GridMap<T> {
    fn index_mut(&mut self, loc: Loc) -> &mut T {
        self.get_mut(loc)
    }
}
