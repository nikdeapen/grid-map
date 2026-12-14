use crate::{Dir, Loc, Shape};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

/// An undirected edge between 2 adjacent tiles, named canonically by 1 of its tiles and direction.
///
/// # Note
/// - Every edge has 1 canonical name, so it's the same edge whichever tile it's found from.
#[must_use]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Edge {
    tile: Loc,
    dir: Dir,
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.tile.y, self.tile.x, self.dir).cmp(&(other.tile.y, other.tile.x, other.dir))
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Edge {
    //! Construction

    /// Creates a canonical [Edge] on the `dir` side of the `tile`.
    pub(crate) const fn new_canonical(tile: Loc, dir: Dir) -> Self {
        Self { tile, dir }
    }
}

impl Edge {
    //! Properties

    /// Gets the canonical tile that owns this edge.
    pub const fn tile(self) -> Loc {
        self.tile
    }

    /// Gets the direction of the edge from its canonical tile.
    pub const fn dir(self) -> Dir {
        self.dir
    }

    /// Gets the 2 tiles the edge runs between, on a grid of the `shape`.
    ///
    /// # Note
    /// - The first is the canonical tile of the edge.
    /// - It's `None` if the edge lies past a non-wrapping boundary or wraps onto the same tile.
    pub fn tiles(self, shape: Shape) -> Option<[Loc; 2]> {
        self.tile
            .neighbor(self.dir, shape)
            .filter(|across: &Loc| *across != self.tile)
            .map(|across: Loc| [self.tile, across])
    }
}

impl Display for Edge {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.tile, self.dir)
    }
}
