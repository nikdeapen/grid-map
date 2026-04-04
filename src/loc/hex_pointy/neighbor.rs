use crate::{Dim, Dir, Loc, Scale};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`, or `None` if outside the `dims`.
    #[inline]
    pub fn neighbor(self, dir: Dir, dims: Dim) -> Option<Loc> {
        let even: bool = self.y.is_multiple_of(2);
        match dir {
            Dir::East => {
                let x: Scale = self.x + 1;
                if x < dims.w {
                    Some(Loc::new(x, self.y))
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
            Dir::NorthEast => {
                if self.y > 0 {
                    if even {
                        Some(Loc::new(self.x, self.y - 1))
                    } else {
                        let x: Scale = self.x + 1;
                        if x < dims.w {
                            Some(Loc::new(x, self.y - 1))
                        } else {
                            None
                        }
                    }
                } else {
                    None
                }
            }
            Dir::NorthWest => {
                if self.y > 0 {
                    if even {
                        if self.x > 0 {
                            Some(Loc::new(self.x - 1, self.y - 1))
                        } else {
                            None
                        }
                    } else {
                        Some(Loc::new(self.x, self.y - 1))
                    }
                } else {
                    None
                }
            }
            Dir::SouthEast => {
                let y: Scale = self.y + 1;
                if y < dims.h {
                    if even {
                        Some(Loc::new(self.x, y))
                    } else {
                        let x: Scale = self.x + 1;
                        if x < dims.w {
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
                let y: Scale = self.y + 1;
                if y < dims.h {
                    if even {
                        if self.x > 0 {
                            Some(Loc::new(self.x - 1, y))
                        } else {
                            None
                        }
                    } else {
                        Some(Loc::new(self.x, y))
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
        let even: bool = self.y.is_multiple_of(2);
        match dir {
            Dir::East => Loc::new(self.x + 1, self.y),
            Dir::West => Loc::new(self.x - 1, self.y),
            Dir::NorthEast => Loc::new(if even { self.x } else { self.x + 1 }, self.y - 1),
            Dir::NorthWest => Loc::new(if even { self.x - 1 } else { self.x }, self.y - 1),
            Dir::SouthEast => Loc::new(if even { self.x } else { self.x + 1 }, self.y + 1),
            Dir::SouthWest => Loc::new(if even { self.x - 1 } else { self.x }, self.y + 1),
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
            // even row (y=2)
            (Loc::new(2, 2), Dir::East, Some(Loc::new(3, 2))),
            (Loc::new(2, 2), Dir::West, Some(Loc::new(1, 2))),
            (Loc::new(2, 2), Dir::NorthEast, Some(Loc::new(2, 1))),
            (Loc::new(2, 2), Dir::NorthWest, Some(Loc::new(1, 1))),
            (Loc::new(2, 2), Dir::SouthEast, Some(Loc::new(2, 3))),
            (Loc::new(2, 2), Dir::SouthWest, Some(Loc::new(1, 3))),
            // odd row (y=3)
            (Loc::new(2, 3), Dir::East, Some(Loc::new(3, 3))),
            (Loc::new(2, 3), Dir::West, Some(Loc::new(1, 3))),
            (Loc::new(2, 3), Dir::NorthEast, Some(Loc::new(3, 2))),
            (Loc::new(2, 3), Dir::NorthWest, Some(Loc::new(2, 2))),
            (Loc::new(2, 3), Dir::SouthEast, Some(Loc::new(3, 4))),
            (Loc::new(2, 3), Dir::SouthWest, Some(Loc::new(2, 4))),
            // top-left corner
            (Loc::new(0, 0), Dir::West, None),
            (Loc::new(0, 0), Dir::NorthEast, None),
            (Loc::new(0, 0), Dir::NorthWest, None),
            (Loc::new(0, 0), Dir::SouthWest, None),
            (Loc::new(0, 0), Dir::East, Some(Loc::new(1, 0))),
            (Loc::new(0, 0), Dir::SouthEast, Some(Loc::new(0, 1))),
            // bottom-right corner
            (Loc::new(4, 4), Dir::East, None),
            (Loc::new(4, 4), Dir::SouthEast, None),
            (Loc::new(4, 4), Dir::SouthWest, None),
            (Loc::new(4, 4), Dir::West, Some(Loc::new(3, 4))),
        ];
        for &(loc, dir, expected) in test_cases {
            assert_eq!(loc.neighbor(dir, dims), expected, "loc={loc} dir={dir}");
        }

        // unchecked matches checked (even and odd rows)
        for &loc in &[Loc::new(2, 2), Loc::new(2, 3)] {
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
        for &loc in &[Loc::new(2, 2), Loc::new(2, 3)] {
            for dir in Dir::ALL {
                let n: Loc = loc.neighbor_unchecked(dir);
                assert_eq!(n.neighbor_unchecked(dir.opposite()), loc);
            }
        }
    }
}
