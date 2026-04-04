use crate::{Dim, Dir, Loc, Scale};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`, or `None` if outside the `dims`.
    #[inline]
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
    #[inline]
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
    fn neighbor() {
        let dims: Dim = Dim::new(3, 3);
        let test_cases: &[(Loc, Dir, Option<Loc>)] = &[
            // center
            (Loc::new(1, 1), Dir::North, Some(Loc::new(1, 0))),
            (Loc::new(1, 1), Dir::East, Some(Loc::new(2, 1))),
            (Loc::new(1, 1), Dir::South, Some(Loc::new(1, 2))),
            (Loc::new(1, 1), Dir::West, Some(Loc::new(0, 1))),
            // top-left corner
            (Loc::new(0, 0), Dir::North, None),
            (Loc::new(0, 0), Dir::West, None),
            (Loc::new(0, 0), Dir::East, Some(Loc::new(1, 0))),
            (Loc::new(0, 0), Dir::South, Some(Loc::new(0, 1))),
            // bottom-right corner
            (Loc::new(2, 2), Dir::East, None),
            (Loc::new(2, 2), Dir::South, None),
            (Loc::new(2, 2), Dir::North, Some(Loc::new(2, 1))),
            (Loc::new(2, 2), Dir::West, Some(Loc::new(1, 2))),
        ];
        for &(loc, dir, expected) in test_cases {
            assert_eq!(loc.neighbor(dir, dims), expected, "loc={loc} dir={dir}");
        }

        // unchecked matches checked
        let loc: Loc = Loc::new(1, 1);
        for dir in Dir::ALL {
            assert_eq!(
                loc.neighbor(dir, dims).unwrap(),
                loc.neighbor_unchecked(dir)
            );
        }
    }

    #[test]
    fn neighbor_unchecked() {
        let loc: Loc = Loc::new(2, 2);
        for dir in Dir::ALL {
            let n: Loc = loc.neighbor_unchecked(dir);
            assert_eq!(n.neighbor_unchecked(dir.opposite()), loc);
        }
    }
}
