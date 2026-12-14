use crate::{Corner, Dir, Edge, Loc, Shape};

impl Edge {
    //! Construction

    /// Gets the canonical [Edge] shared by the `tile` and its neighbor in the `dir`.
    ///
    /// # Note
    /// - Every edge is named by the tile it is a north, north-west or south-west edge of.
    /// - It's `None` if there is no neighbor in the `dir` or it wraps back to the same tile.
    pub fn from_dir(tile: Loc, dir: Dir, shape: Shape) -> Option<Self> {
        let across: Loc = tile.neighbor(dir, shape)?;
        if across == tile {
            return None;
        }
        let edge: Self = match dir {
            Dir::North | Dir::NorthWest | Dir::SouthWest => Self::new_canonical(tile, dir),
            Dir::South | Dir::SouthEast | Dir::NorthEast => {
                Self::new_canonical(across, dir.opposite())
            }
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
                Corner::west(tile.neighbor(Dir::NorthEast, shape)?),
                Corner::east(tile.neighbor(Dir::NorthWest, shape)?),
            ),
            Dir::NorthWest => (
                Corner::west(tile),
                Corner::east(tile.neighbor(Dir::NorthWest, shape)?),
            ),
            Dir::SouthWest => (
                Corner::west(tile),
                Corner::east(tile.neighbor(Dir::SouthWest, shape)?),
            ),
            Dir::South | Dir::SouthEast | Dir::NorthEast => {
                unreachable!("canonical edge is north, north-west or south-west")
            }
        };
        if a.tiles(shape).is_some() && b.tiles(shape).is_some() {
            Some([a, b])
        } else {
            None
        }
    }
}
