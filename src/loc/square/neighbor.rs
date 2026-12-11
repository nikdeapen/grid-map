use crate::{Dir, Loc, Shape};

impl Loc {
    //! Neighbors

    /// Gets the neighbor in the `dir`.
    ///
    /// # Note
    /// - It wraps across the edges of the `shape` that join, and is `None` past the others.
    #[inline]
    pub fn neighbor(self, dir: Dir, shape: Shape) -> Option<Loc> {
        let (dx, dy): (i64, i64) = match dir {
            Dir::North => (0, -1),
            Dir::East => (1, 0),
            Dir::South => (0, 1),
            Dir::West => (-1, 0),
        };
        shape.offset(self, dx, dy)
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
    use crate::{Dim, Dir, Loc, Shape, Wrap};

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
            assert_eq!(
                loc.neighbor(dir, dims.into()),
                expected,
                "loc={loc} dir={dir}"
            );
        }

        // unchecked matches checked
        let loc: Loc = Loc::new(1, 1);
        for dir in Dir::ALL {
            assert_eq!(
                loc.neighbor(dir, dims.into()).unwrap(),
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

    #[test]
    fn neighbor_wrapped() {
        let shape: Shape = Shape::new(Dim::new(4, 4), Wrap::new(true, true));
        let test_cases: &[(Loc, Dir, Loc)] = &[
            (Loc::new(0, 1), Dir::West, Loc::new(3, 1)),
            (Loc::new(3, 1), Dir::East, Loc::new(0, 1)),
            (Loc::new(1, 0), Dir::North, Loc::new(1, 3)),
            (Loc::new(1, 3), Dir::South, Loc::new(1, 0)),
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
