use crate::{Dir, Edge, Loc, Shape};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

/// A corner where 3 flat-top hex tiles meet.
///
/// # Note
/// - Each corner is the west or east vertex of 1 canonical tile.
/// - Its other tiles are the 2 west of the tile's west vertex, or the 2 east of its east vertex.
#[must_use]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Corner {
    tile: Loc,
    is_west: bool,
}

impl Ord for Corner {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.tile.y, self.tile.x, self.is_west).cmp(&(other.tile.y, other.tile.x, other.is_west))
    }
}

impl PartialOrd for Corner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Corner {
    //! Construction

    /// Creates the [Corner] at the west vertex of the `tile`.
    pub const fn west(tile: Loc) -> Self {
        Self {
            tile,
            is_west: true,
        }
    }

    /// Creates the [Corner] at the east vertex of the `tile`.
    pub const fn east(tile: Loc) -> Self {
        Self {
            tile,
            is_west: false,
        }
    }

    /// Gets the 2 canonical corners owned by the `tile`, west then east.
    pub const fn of(tile: Loc) -> [Self; 2] {
        [Self::west(tile), Self::east(tile)]
    }
}

impl Corner {
    //! Properties

    /// Gets the canonical tile the corner is the west or east vertex of.
    pub const fn tile(self) -> Loc {
        self.tile
    }

    /// Checks if the corner is the west vertex of its tile, rather than its east.
    pub const fn is_west(self) -> bool {
        self.is_west
    }
}

impl Corner {
    //! Topology

    /// Gets the 3 tiles that meet at the corner, on a grid of the `shape`.
    ///
    /// # Note
    /// - The other 2 tiles are ordered north then south.
    /// - It's `None` where a tile lies past a non-wrapping boundary or wraps onto another.
    pub fn tiles(self, shape: Shape) -> Option<[Loc; 3]> {
        let [north, south]: [Dir; 2] = self.sides();
        let north: Loc = self.tile.neighbor(north, shape)?;
        let south: Loc = self.tile.neighbor(south, shape)?;
        if self.tile == north || self.tile == south || north == south {
            return None;
        }
        Some([self.tile, north, south])
    }

    /// Gets the 3 edges from the corner, each with the corner at its other end.
    ///
    /// # Note
    /// - They're the 2 edges of the tile that meet at the corner, then the edge between the others.
    /// - Each entry is `None` if either this corner or the far corner is not an interior corner.
    pub fn edges(self, shape: Shape) -> [Option<(Edge, Self)>; 3] {
        let Some([_, north, south]): Option<[Loc; 3]> = self.tiles(shape) else {
            return [None; 3];
        };
        let check = |edge: Edge, other: Self| -> Option<(Edge, Self)> {
            other.tiles(shape).map(|_: [Loc; 3]| (edge, other))
        };
        if self.is_west {
            [
                check(
                    Edge::new_canonical(self.tile, Dir::NorthWest),
                    Self::east(north),
                ),
                check(
                    Edge::new_canonical(self.tile, Dir::SouthWest),
                    Self::east(south),
                ),
                north
                    .neighbor(Dir::SouthWest, shape)
                    .and_then(|beyond: Loc| {
                        check(Edge::new_canonical(south, Dir::North), Self::east(beyond))
                    }),
            ]
        } else {
            [
                check(
                    Edge::new_canonical(north, Dir::SouthWest),
                    Self::west(north),
                ),
                check(
                    Edge::new_canonical(south, Dir::NorthWest),
                    Self::west(south),
                ),
                north
                    .neighbor(Dir::SouthEast, shape)
                    .and_then(|beyond: Loc| {
                        check(Edge::new_canonical(south, Dir::North), Self::west(beyond))
                    }),
            ]
        }
    }

    /// Gets all 3 edges meeting at the corner, even if a far corner lies on a boundary.
    ///
    /// # Note
    /// - It's `None` if a tile the corner needs lies past a non-wrapping boundary.
    pub fn touching_edges(self, shape: Shape) -> Option<[Edge; 3]> {
        let [_, north, south]: [Loc; 3] = self.tiles(shape)?;
        if self.is_west {
            Some([
                Edge::new_canonical(self.tile, Dir::NorthWest),
                Edge::new_canonical(self.tile, Dir::SouthWest),
                Edge::new_canonical(south, Dir::North),
            ])
        } else {
            Some([
                Edge::new_canonical(north, Dir::SouthWest),
                Edge::new_canonical(south, Dir::NorthWest),
                Edge::new_canonical(south, Dir::North),
            ])
        }
    }

    /// Gets the directions from the tile to the other 2 tiles at the corner, north then south.
    const fn sides(self) -> [Dir; 2] {
        if self.is_west {
            [Dir::NorthWest, Dir::SouthWest]
        } else {
            [Dir::NorthEast, Dir::SouthEast]
        }
    }
}

impl Display for Corner {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let end: &str = if self.is_west { "west" } else { "east" };
        write!(f, "{} {end}", self.tile)
    }
}
