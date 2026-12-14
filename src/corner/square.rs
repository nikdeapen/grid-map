use crate::{Dir, Edge, Loc, Shape};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

/// A corner where 4 square tiles meet.
///
/// # Note
/// - Each corner is the north-west vertex of 1 canonical tile.
#[must_use]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Corner {
    tile: Loc,
}

impl Ord for Corner {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.tile.y, self.tile.x).cmp(&(other.tile.y, other.tile.x))
    }
}

impl PartialOrd for Corner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Corner {
    //! Construction

    /// Creates the [Corner] at the north-west vertex of the `tile`.
    pub const fn new(tile: Loc) -> Self {
        Self { tile }
    }

    /// Gets the canonical corner owned by the `tile`.
    pub const fn of(tile: Loc) -> [Self; 1] {
        [Self::new(tile)]
    }
}

impl Corner {
    //! Properties

    /// Gets the canonical tile the corner is the north-west vertex of.
    pub const fn tile(self) -> Loc {
        self.tile
    }
}

impl Corner {
    //! Topology

    /// Gets the 4 tiles that meet at the corner, on a grid of the `shape`.
    ///
    /// # Note
    /// - They are ordered clockwise from the canonical tile (south-east, south-west, north-west, north-east).
    /// - It's `None` where a tile lies past a non-wrapping boundary or wraps onto another.
    pub fn tiles(self, shape: Shape) -> Option<[Loc; 4]> {
        let se: Loc = self.tile;
        let sw: Loc = se.neighbor(Dir::West, shape)?;
        let ne: Loc = se.neighbor(Dir::North, shape)?;
        let nw: Loc = ne.neighbor(Dir::West, shape)?;
        if se == sw || se == ne || se == nw || sw == ne || sw == nw || ne == nw {
            return None;
        }
        Some([se, sw, nw, ne])
    }

    /// Gets the 4 edges from the corner, each with the corner at its other end.
    ///
    /// # Note
    /// - They are ordered clockwise from north (north, east, south, west).
    /// - Each entry is `None` if either this corner or the far corner is not an interior corner.
    pub fn edges(self, shape: Shape) -> [Option<(Edge, Self)>; 4] {
        let Some([_, sw, _, ne]): Option<[Loc; 4]> = self.tiles(shape) else {
            return [None; 4];
        };
        let check = |edge: Edge, other: Self| -> Option<(Edge, Self)> {
            other.tiles(shape).map(|_: [Loc; 4]| (edge, other))
        };
        [
            check(Edge::new_canonical(ne, Dir::West), Self::new(ne)),
            self.tile.neighbor(Dir::East, shape).and_then(|east: Loc| {
                check(Edge::new_canonical(self.tile, Dir::North), Self::new(east))
            }),
            self.tile
                .neighbor(Dir::South, shape)
                .and_then(|south: Loc| {
                    check(Edge::new_canonical(self.tile, Dir::West), Self::new(south))
                }),
            check(Edge::new_canonical(sw, Dir::North), Self::new(sw)),
        ]
    }

    /// Gets all 4 edges meeting at the corner, even if a far corner lies on a boundary.
    ///
    /// # Note
    /// - They are ordered clockwise from north (north, east, south, west).
    /// - It's `None` if a tile the corner needs lies past a non-wrapping boundary.
    pub fn touching_edges(self, shape: Shape) -> Option<[Edge; 4]> {
        let [_, sw, _, ne]: [Loc; 4] = self.tiles(shape)?;
        Some([
            Edge::new_canonical(ne, Dir::West),
            Edge::new_canonical(self.tile, Dir::North),
            Edge::new_canonical(self.tile, Dir::West),
            Edge::new_canonical(sw, Dir::North),
        ])
    }
}

impl Display for Corner {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} nw", self.tile)
    }
}
