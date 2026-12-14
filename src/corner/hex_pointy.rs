use crate::{Dir, Edge, Loc, Shape};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

/// A corner where 3 pointy-top hex tiles meet.
///
/// # Note
/// - Each corner is the top or bottom vertex of 1 canonical tile.
/// - Its other tiles are the 2 above the tile's top, or the 2 below its bottom.
#[must_use]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Corner {
    tile: Loc,
    is_top: bool,
}

impl Ord for Corner {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.tile.y, self.tile.x, self.is_top).cmp(&(other.tile.y, other.tile.x, other.is_top))
    }
}

impl PartialOrd for Corner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Corner {
    //! Construction

    /// Creates the [Corner] at the top of the `tile`.
    pub const fn top(tile: Loc) -> Self {
        Self { tile, is_top: true }
    }

    /// Creates the [Corner] at the bottom of the `tile`.
    pub const fn bottom(tile: Loc) -> Self {
        Self {
            tile,
            is_top: false,
        }
    }

    /// Gets the 2 canonical corners owned by the `tile`, top then bottom.
    pub const fn of(tile: Loc) -> [Self; 2] {
        [Self::top(tile), Self::bottom(tile)]
    }
}

impl Corner {
    //! Properties

    /// Gets the canonical tile the corner is the top or bottom of.
    pub const fn tile(self) -> Loc {
        self.tile
    }

    /// Checks if the corner is the top of its tile, rather than its bottom.
    pub const fn is_top(self) -> bool {
        self.is_top
    }
}

impl Corner {
    //! Topology

    /// Gets the 3 tiles that meet at the corner, on a grid of the `shape`.
    ///
    /// # Note
    /// - It's `None` where a tile lies past a non-wrapping boundary or wraps onto another.
    pub fn tiles(self, shape: Shape) -> Option<[Loc; 3]> {
        let [west, east]: [Dir; 2] = self.sides();
        let west: Loc = self.tile.neighbor(west, shape)?;
        let east: Loc = self.tile.neighbor(east, shape)?;
        if self.tile == west || self.tile == east || west == east {
            return None;
        }
        Some([self.tile, west, east])
    }

    /// Gets the 3 edges from the corner, each with the corner at its other end.
    ///
    /// # Note
    /// - They're the 2 edges of the tile that meet at the corner, then the edge between the others.
    /// - Each entry is `None` if either this corner or the far corner is not an interior corner.
    pub fn edges(self, shape: Shape) -> [Option<(Edge, Self)>; 3] {
        let Some([_, west, east]): Option<[Loc; 3]> = self.tiles(shape) else {
            return [None; 3];
        };
        let (far, ends): (Dir, fn(Loc) -> Self) = if self.is_top {
            (Dir::NorthEast, Self::bottom)
        } else {
            (Dir::SouthEast, Self::top)
        };
        let [west_dir, east_dir]: [Dir; 2] = if self.is_top {
            [Dir::NorthWest, Dir::SouthWest]
        } else {
            [Dir::SouthWest, Dir::NorthWest]
        };
        let check = |edge: Edge, other: Self| -> Option<(Edge, Self)> {
            other.tiles(shape).map(|_: [Loc; 3]| (edge, other))
        };
        [
            check(Edge::new_canonical(self.tile, west_dir), ends(west)),
            check(Edge::new_canonical(east, east_dir), ends(east)),
            west.neighbor(far, shape)
                .and_then(|beyond: Loc| check(Edge::new_canonical(east, Dir::West), ends(beyond))),
        ]
    }

    /// Gets all 3 edges meeting at the corner, even if a far corner lies on a boundary.
    ///
    /// # Note
    /// - It's `None` if a tile the corner needs lies past a non-wrapping boundary.
    pub fn touching_edges(self, shape: Shape) -> Option<[Edge; 3]> {
        let [_, _, east]: [Loc; 3] = self.tiles(shape)?;
        let [west_dir, east_dir]: [Dir; 2] = if self.is_top {
            [Dir::NorthWest, Dir::SouthWest]
        } else {
            [Dir::SouthWest, Dir::NorthWest]
        };
        Some([
            Edge::new_canonical(self.tile, west_dir),
            Edge::new_canonical(east, east_dir),
            Edge::new_canonical(east, Dir::West),
        ])
    }

    /// Gets the directions from the tile to the other 2 tiles at the corner, west then east.
    const fn sides(self) -> [Dir; 2] {
        if self.is_top {
            [Dir::NorthWest, Dir::NorthEast]
        } else {
            [Dir::SouthWest, Dir::SouthEast]
        }
    }
}

impl Display for Corner {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let end: &str = if self.is_top { "top" } else { "bottom" };
        write!(f, "{} {end}", self.tile)
    }
}
