use crate::{Dir, Loc, Shape};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`.
    ///
    /// # Note
    /// - It wraps across the edges of the `shape` that join, and is `None` past the others.
    #[inline]
    pub fn neighbor(self, dir: Dir, shape: Shape) -> Option<Loc> {
        // The eastern and western neighbors of odd columns are a row farther south.
        let odd: i64 = i64::from(self.x % 2);
        let (dx, dy): (i64, i64) = match dir {
            Dir::North => (0, -1),
            Dir::NorthEast => (1, odd - 1),
            Dir::SouthEast => (1, odd),
            Dir::South => (0, 1),
            Dir::SouthWest => (-1, odd),
            Dir::NorthWest => (-1, odd - 1),
        };
        shape.offset(self, dx, dy)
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
    use crate::{Dim, Dir, Loc, Shape, Wrap};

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
            assert_eq!(
                loc.neighbor(dir, dims.into()),
                expected,
                "loc={loc} dir={dir}"
            );
        }

        // unchecked matches checked (even and odd columns)
        for &loc in &[Loc::new(2, 2), Loc::new(3, 2)] {
            for dir in Dir::ALL {
                assert_eq!(
                    loc.neighbor(dir, dims.into()).unwrap(),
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

    #[test]
    fn neighbor_wrapped() {
        let shape: Shape = Shape::new(Dim::new(4, 4), Wrap::new(true, true));
        let test_cases: &[(Loc, Dir, Loc)] = &[
            (Loc::new(0, 2), Dir::NorthWest, Loc::new(3, 1)),
            (Loc::new(0, 2), Dir::SouthWest, Loc::new(3, 2)),
            (Loc::new(3, 1), Dir::NorthEast, Loc::new(0, 1)),
            (Loc::new(3, 1), Dir::SouthEast, Loc::new(0, 2)),
            (Loc::new(2, 0), Dir::North, Loc::new(2, 3)),
            (Loc::new(2, 0), Dir::NorthEast, Loc::new(3, 3)),
            (Loc::new(1, 3), Dir::South, Loc::new(1, 0)),
            (Loc::new(1, 3), Dir::SouthEast, Loc::new(2, 0)),
        ];
        for &(loc, dir, expected) in test_cases {
            assert_eq!(
                loc.neighbor(dir, shape),
                Some(expected),
                "loc={loc} dir={dir}"
            );
        }
    }
}
