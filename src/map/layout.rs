use crate::{Dim, GridMap, Loc, Scale};

impl<T> GridMap<T> {
    //! Layout

    /// Converts a `loc` to a cell index
    pub(in crate::map) fn index(&self, loc: Loc) -> usize {
        debug_assert!(self.dims().contains(loc));

        let x: usize = loc.x as usize;
        let y: usize = loc.y as usize;
        let w: usize = self.dims().w as usize;
        y * w + x
    }

    /// Converts the cell `index` to a location with the grid map `dims`.
    pub(in crate::map) fn loc(dims: Dim, index: usize) -> Loc {
        debug_assert!(index < dims.size());

        let x: Scale = (index % dims.w as usize) as Scale;
        let y: Scale = (index / dims.w as usize) as Scale;
        Loc { x, y }
    }
}
