use crate::Loc;

impl Loc {
    //! Distance

    /// Gets the distance to the `other` location: the fewest steps from one to the other.
    pub fn distance(self, other: Loc) -> usize {
        let (q, r): (i64, i64) = self.axial();
        let (other_q, other_r): (i64, i64) = other.axial();
        let dq: i64 = other_q - q;
        let dr: i64 = other_r - r;
        // A step changes `q`, `r`, or both by one in opposite directions.
        dq.unsigned_abs()
            .max(dr.unsigned_abs())
            .max((dq + dr).unsigned_abs()) as usize
    }

    /// Converts the location to axial coordinates `(q, r)`. (even columns shift up by half a hex)
    fn axial(self) -> (i64, i64) {
        let x: i64 = i64::from(self.x);
        let y: i64 = i64::from(self.y);
        (x, y - x / 2)
    }
}

#[cfg(test)]
mod tests {
    use crate::loc::test_util::steps;
    use crate::{Dim, GridMap, Loc};

    #[test]
    fn distance() {
        let test_cases: &[(Loc, Loc, usize)] = &[
            (Loc::new(3, 4), Loc::new(3, 4), 0), // same
            (Loc::new(0, 0), Loc::new(0, 5), 5), // column
            (Loc::new(0, 0), Loc::new(4, 0), 4), // row (zig-zag)
            (Loc::new(0, 0), Loc::new(4, 2), 4), // diagonal
            (Loc::new(0, 0), Loc::new(2, 4), 5), // diagonal then column
            (Loc::new(1, 1), Loc::new(3, 0), 2), // odd column start
        ];

        for &(a, b, expected) in test_cases {
            assert_eq!(a.distance(b), expected, "a={a} b={b}");
            assert_eq!(b.distance(a), expected, "a={a} b={b}"); // symmetric
        }
    }

    #[test]
    fn distance_is_fewest_steps() {
        let dims: Dim = Dim::new(7, 6);
        for start in dims.locs() {
            let steps: GridMap<Option<usize>> = steps(start, dims);
            for loc in dims.locs() {
                assert_eq!(
                    Some(start.distance(loc)),
                    *steps.get(loc),
                    "start={start} loc={loc}"
                );
            }
        }
    }
}
