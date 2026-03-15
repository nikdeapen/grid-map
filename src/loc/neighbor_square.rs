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

#[cfg(test)]
mod tests {
    use crate::{Dim, Dir, Loc};

    #[test]
    fn neighbor_center() {
        let dims: Dim = Dim::new(3, 3);
        let loc: Loc = Loc::new(1, 1);
        assert_eq!(loc.neighbor(Dir::North, dims), Some(Loc::new(1, 0)));
        assert_eq!(loc.neighbor(Dir::East, dims), Some(Loc::new(2, 1)));
        assert_eq!(loc.neighbor(Dir::South, dims), Some(Loc::new(1, 2)));
        assert_eq!(loc.neighbor(Dir::West, dims), Some(Loc::new(0, 1)));
    }

    #[test]
    fn neighbor_top_left_corner() {
        let dims: Dim = Dim::new(3, 3);
        let loc: Loc = Loc::new(0, 0);
        assert_eq!(loc.neighbor(Dir::North, dims), None);
        assert_eq!(loc.neighbor(Dir::West, dims), None);
        assert_eq!(loc.neighbor(Dir::East, dims), Some(Loc::new(1, 0)));
        assert_eq!(loc.neighbor(Dir::South, dims), Some(Loc::new(0, 1)));
    }

    #[test]
    fn neighbor_bottom_right_corner() {
        let dims: Dim = Dim::new(3, 3);
        let loc: Loc = Loc::new(2, 2);
        assert_eq!(loc.neighbor(Dir::East, dims), None);
        assert_eq!(loc.neighbor(Dir::South, dims), None);
        assert_eq!(loc.neighbor(Dir::North, dims), Some(Loc::new(2, 1)));
        assert_eq!(loc.neighbor(Dir::West, dims), Some(Loc::new(1, 2)));
    }

    #[test]
    fn neighbor_unchecked_matches_neighbor() {
        let dims: Dim = Dim::new(5, 5);
        let loc: Loc = Loc::new(2, 2);
        for dir in Dir::ALL {
            assert_eq!(
                loc.neighbor(dir, dims).unwrap(),
                loc.neighbor_unchecked(dir),
            );
        }
    }

    #[test]
    fn neighbor_opposite_roundtrip() {
        let loc: Loc = Loc::new(2, 2);
        for dir in Dir::ALL {
            let n: Loc = loc.neighbor_unchecked(dir);
            assert_eq!(n.neighbor_unchecked(dir.opposite()), loc);
        }
    }
}
