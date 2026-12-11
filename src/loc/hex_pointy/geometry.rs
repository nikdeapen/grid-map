use crate::Loc;

// The tiles are a tile wide, with x running east and y running south.

impl Loc {
    //! Geometry

    /// The distance between the middles of 2 rows, in tiles. (√3/2)
    pub const ROW_SPACING: f64 = 0.866_025_403_784_438_6;

    /// The distance from the middle of a tile to its corners, in tiles. (1/√3)
    pub const CORNER_RADIUS: f64 = 0.577_350_269_189_625_8;

    /// Gets the middle of the tile, in tiles east and south.
    ///
    /// # Note
    /// - Odd rows are shifted half a tile east.
    pub fn middle(self) -> [f64; 2] {
        [
            f64::from(self.x) + 0.5 * f64::from(self.y % 2),
            f64::from(self.y) * Self::ROW_SPACING,
        ]
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dir, Loc};

    #[test]
    fn middle() {
        let test_cases: &[(Loc, [f64; 2])] = &[
            (Loc::new(0, 0), [0.0, 0.0]),
            (Loc::new(2, 0), [2.0, 0.0]),
            (Loc::new(0, 1), [0.5, Loc::ROW_SPACING]),
            (Loc::new(3, 2), [3.0, 2.0 * Loc::ROW_SPACING]),
        ];
        for (loc, expected) in test_cases {
            assert_eq!(loc.middle(), *expected, "loc={loc}");
        }
    }

    #[test]
    fn steps() {
        for loc in [Loc::new(2, 2), Loc::new(2, 3)] {
            for dir in Dir::ALL {
                let [x, y]: [f64; 2] = loc.middle();
                let [nx, ny]: [f64; 2] = loc.neighbor_unchecked(dir).middle();
                let [sx, sy]: [f64; 2] = dir.step();
                assert!((nx - x - sx).abs() < 1e-9, "loc={loc} dir={dir}");
                assert!((ny - y - sy).abs() < 1e-9, "loc={loc} dir={dir}");
            }
        }
    }
}
