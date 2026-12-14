use crate::{Corner, Dir, Edge, Loc, Shape};

impl Edge {
    //! Construction

    /// Gets the canonical [Edge] shared by the `tile` and its neighbor in the `dir`.
    ///
    /// # Note
    /// - Every edge is named by the tile it is a north or west edge of.
    /// - It's `None` if there is no neighbor in the `dir` or it wraps back to the same tile.
    pub fn from_dir(tile: Loc, dir: Dir, shape: Shape) -> Option<Self> {
        let across: Loc = tile.neighbor(dir, shape)?;
        if across == tile {
            return None;
        }
        let edge: Self = match dir {
            Dir::North | Dir::West => Self::new_canonical(tile, dir),
            Dir::South | Dir::East => Self::new_canonical(across, dir.opposite()),
        };
        Some(edge)
    }
}

impl Edge {
    //! Topology

    /// Gets the 2 interior endpoint corners of the edge, on a grid of the `shape`.
    ///
    /// # Note
    /// - It's `None` if the edge or either endpoint corner lies on a non-wrapping boundary.
    pub fn corners(self, shape: Shape) -> Option<[Corner; 2]> {
        self.tiles(shape)?;
        let tile: Loc = self.tile();
        let (a, b): (Corner, Corner) = match self.dir() {
            Dir::North => (
                Corner::new(tile),
                Corner::new(tile.neighbor(Dir::East, shape)?),
            ),
            Dir::West => (
                Corner::new(tile),
                Corner::new(tile.neighbor(Dir::South, shape)?),
            ),
            Dir::South | Dir::East => unreachable!("canonical edge is north or west"),
        };
        if a.tiles(shape).is_some() && b.tiles(shape).is_some() {
            Some([a, b])
        } else {
            None
        }
    }
}
