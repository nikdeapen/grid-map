use crate::{Dim, Dir, Loc, Scale};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`, or `None` if outside the `dims`.
    #[inline]
    pub fn neighbor(self, dir: Dir, dims: Dim) -> Option<Loc> {
        let even: bool = self.x.is_multiple_of(2);
        match dir {
            Dir::North => {
                if self.y > 0 {
                    Some(Loc::new(self.x, self.y - 1))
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
            Dir::NorthEast => {
                let x: Scale = self.x + 1;
                if x < dims.w {
                    if even {
                        if self.y > 0 {
                            Some(Loc::new(x, self.y - 1))
                        } else {
                            None
                        }
                    } else {
                        Some(Loc::new(x, self.y))
                    }
                } else {
                    None
                }
            }
            Dir::SouthEast => {
                let x: Scale = self.x + 1;
                if x < dims.w {
                    if even {
                        Some(Loc::new(x, self.y))
                    } else {
                        let y: Scale = self.y + 1;
                        if y < dims.h {
                            Some(Loc::new(x, y))
                        } else {
                            None
                        }
                    }
                } else {
                    None
                }
            }
            Dir::SouthWest => {
                if self.x > 0 {
                    if even {
                        Some(Loc::new(self.x - 1, self.y))
                    } else {
                        let y: Scale = self.y + 1;
                        if y < dims.h {
                            Some(Loc::new(self.x - 1, y))
                        } else {
                            None
                        }
                    }
                } else {
                    None
                }
            }
            Dir::NorthWest => {
                if self.x > 0 {
                    if even {
                        if self.y > 0 {
                            Some(Loc::new(self.x - 1, self.y - 1))
                        } else {
                            None
                        }
                    } else {
                        Some(Loc::new(self.x - 1, self.y))
                    }
                } else {
                    None
                }
            }
        }
    }

    /// Gets the neighbor in the `dir`.
    #[inline]
    pub fn neighbor_unchecked(self, dir: Dir) -> Loc {
        let even: bool = self.x.is_multiple_of(2);
        match dir {
            Dir::North => Loc::new(self.x, self.y - 1),
            Dir::South => Loc::new(self.x, self.y + 1),
            Dir::NorthEast => Loc::new(self.x + 1, if even { self.y - 1 } else { self.y }),
            Dir::SouthEast => Loc::new(self.x + 1, if even { self.y } else { self.y + 1 }),
            Dir::SouthWest => Loc::new(self.x - 1, if even { self.y } else { self.y + 1 }),
            Dir::NorthWest => Loc::new(self.x - 1, if even { self.y - 1 } else { self.y }),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, Dir, Loc};

    #[test]
    fn neighbor() {
        let dims: Dim = Dim::new(5, 5);
        let test_cases: &[(Loc, Dir, Option<Loc>)] = &[
            // even column (x=2)
            (Loc::new(2, 2), Dir::North, Some(Loc::new(2, 1))),
            (Loc::new(2, 2), Dir::South, Some(Loc::new(2, 3))),
            (Loc::new(2, 2), Dir::NorthEast, Some(Loc::new(3, 1))),
            (Loc::new(2, 2), Dir::SouthEast, Some(Loc::new(3, 2))),
            (Loc::new(2, 2), Dir::SouthWest, Some(Loc::new(1, 2))),
            (Loc::new(2, 2), Dir::NorthWest, Some(Loc::new(1, 1))),
            // odd column (x=3)
            (Loc::new(3, 2), Dir::North, Some(Loc::new(3, 1))),
            (Loc::new(3, 2), Dir::South, Some(Loc::new(3, 3))),
            (Loc::new(3, 2), Dir::NorthEast, Some(Loc::new(4, 2))),
            (Loc::new(3, 2), Dir::SouthEast, Some(Loc::new(4, 3))),
            (Loc::new(3, 2), Dir::SouthWest, Some(Loc::new(2, 3))),
            (Loc::new(3, 2), Dir::NorthWest, Some(Loc::new(2, 2))),
            // top-left corner
            (Loc::new(0, 0), Dir::North, None),
            (Loc::new(0, 0), Dir::NorthWest, None),
            (Loc::new(0, 0), Dir::SouthWest, None),
            (Loc::new(0, 0), Dir::NorthEast, None),
            (Loc::new(0, 0), Dir::South, Some(Loc::new(0, 1))),
            (Loc::new(0, 0), Dir::SouthEast, Some(Loc::new(1, 0))),
            // bottom-right corner (even col: x=4)
            (Loc::new(4, 4), Dir::South, None),
            (Loc::new(4, 4), Dir::SouthEast, None),
            (Loc::new(4, 4), Dir::NorthEast, None),
            (Loc::new(4, 4), Dir::SouthWest, Some(Loc::new(3, 4))),
            (Loc::new(4, 4), Dir::North, Some(Loc::new(4, 3))),
        ];
        for &(loc, dir, expected) in test_cases {
            assert_eq!(loc.neighbor(dir, dims), expected, "loc={loc} dir={dir}");
        }

        // unchecked matches checked (even and odd columns)
        for &loc in &[Loc::new(2, 2), Loc::new(3, 2)] {
            for dir in Dir::ALL {
                assert_eq!(
                    loc.neighbor(dir, dims).unwrap(),
                    loc.neighbor_unchecked(dir)
                );
            }
        }
    }

    #[test]
    fn neighbor_unchecked() {
        for &loc in &[Loc::new(2, 2), Loc::new(3, 2)] {
            for dir in Dir::ALL {
                let n: Loc = loc.neighbor_unchecked(dir);
                assert_eq!(n.neighbor_unchecked(dir.opposite()), loc);
            }
        }
    }
}
