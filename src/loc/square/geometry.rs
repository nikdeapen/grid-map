use crate::Loc;

// The tiles are a tile wide, with x running east and y running south.

impl Loc {
    //! Geometry

    /// The distance from the middle of a tile to its corners, in tiles. (√2/2)
    pub const CORNER_RADIUS: f64 = std::f64::consts::FRAC_1_SQRT_2;

    /// Gets the middle of the tile, in tiles east and south.
    pub fn middle(self) -> [f64; 2] {
        [f64::from(self.x), f64::from(self.y)]
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dir, Loc};

    #[test]
    fn middle() {
        let test_cases: &[(Loc, [f64; 2])] =
            &[(Loc::new(0, 0), [0.0, 0.0]), (Loc::new(3, 2), [3.0, 2.0])];
        for (loc, expected) in test_cases {
            assert_eq!(loc.middle(), *expected, "loc={loc}");
        }
    }

    #[test]
    fn steps() {
        let loc: Loc = Loc::new(2, 2);
        for dir in Dir::ALL {
            let [x, y]: [f64; 2] = loc.middle();
            let [nx, ny]: [f64; 2] = loc.neighbor_unchecked(dir).middle();
            assert_eq!([nx - x, ny - y], dir.step(), "dir={dir}");
        }
    }
}
