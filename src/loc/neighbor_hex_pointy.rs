use crate::{Dim, Dir, Loc, Scale};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`, or `None` if outside the `dims`.
    pub fn neighbor(self, dir: Dir, dims: Dim) -> Option<Loc> {
        let even: bool = self.y % 2 == 0;
        let (dx, dy): (i32, i32) = match dir {
            Dir::East => (1, 0),
            Dir::West => (-1, 0),
            Dir::NorthEast => (if even { 0 } else { 1 }, -1),
            Dir::NorthWest => (if even { -1 } else { 0 }, -1),
            Dir::SouthEast => (if even { 0 } else { 1 }, 1),
            Dir::SouthWest => (if even { -1 } else { 0 }, 1),
        };
        let nx: i32 = self.x as i32 + dx;
        let ny: i32 = self.y as i32 + dy;
        if nx >= 0 && ny >= 0 {
            let loc: Loc = Loc::new(nx as Scale, ny as Scale);
            if dims.contains(loc) {
                return Some(loc);
            }
        }
        None
    }

    /// Gets the neighbor in the `dir`.
    pub fn neighbor_unchecked(self, dir: Dir) -> Loc {
        let even: bool = self.y % 2 == 0;
        let (dx, dy): (i32, i32) = match dir {
            Dir::East => (1, 0),
            Dir::West => (-1, 0),
            Dir::NorthEast => (if even { 0 } else { 1 }, -1),
            Dir::NorthWest => (if even { -1 } else { 0 }, -1),
            Dir::SouthEast => (if even { 0 } else { 1 }, 1),
            Dir::SouthWest => (if even { -1 } else { 0 }, 1),
        };
        Loc::new((self.x as i32 + dx) as Scale, (self.y as i32 + dy) as Scale)
    }
}
