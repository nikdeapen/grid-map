use crate::{Dim, Dir, Loc, Scale};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`, or `None` if outside the `dims`.
    pub fn neighbor(self, dir: Dir, dims: Dim) -> Option<Loc> {
        match dir {
            Dir::North => {
                if self.y > 0 {
                    Some(Loc::new(self.x, self.y - 1))
                } else {
                    None
                }
            }
            Dir::East => {
                let x: Scale = self.x + 1;
                if x < dims.w {
                    Some(Loc::new(x, self.y))
                } else {
                    None
                }
            }
            Dir::South => {
                let y: Scale = self.y + 1;
                if y < dims.h {
                    Some(Loc::new(self.x, y))
                } else {
                    None
                }
            }
            Dir::West => {
                if self.x > 0 {
                    Some(Loc::new(self.x - 1, self.y))
                } else {
                    None
                }
            }
        }
    }

    /// Gets the neighbor in the `dir`.
    pub fn neighbor_unchecked(self, dir: Dir) -> Loc {
        match dir {
            Dir::North => Loc::new(self.x, self.y - 1),
            Dir::East => Loc::new(self.x + 1, self.y),
            Dir::South => Loc::new(self.x, self.y + 1),
            Dir::West => Loc::new(self.x - 1, self.y),
        }
    }
}
