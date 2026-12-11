use crate::{Loc, Shape};

impl Loc {
    //! Distance

    /// Gets the manhattan distance to the `other` location
    pub fn manhattan(self, other: Loc) -> usize {
        let dx: usize = self.x.abs_diff(other.x) as usize;
        let dy: usize = self.y.abs_diff(other.y) as usize;
        dx + dy
    }

    /// Gets the fewest steps to the `other` location, on a grid of the `shape`.
    ///
    /// # Note
    /// - The steps may cross the edges of the shape that join.
    pub fn distance(self, other: Loc, shape: Shape) -> usize {
        let [x, y]: [i64; 2] = [i64::from(self.x), i64::from(self.y)];
        shape
            .copies(other)
            .map(|[ox, oy]: [i64; 2]| ((ox - x).abs() + (oy - y).abs()) as usize)
            .min()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use crate::Loc;

    #[test]
    fn manhattan() {
        let test_cases: &[(Loc, Loc, usize)] = &[
            (Loc::new(3, 4), Loc::new(3, 4), 0), // same
            (Loc::new(0, 0), Loc::new(5, 0), 5), // axis
            (Loc::new(0, 0), Loc::new(3, 4), 7), // diagonal
        ];

        for &(a, b, expected) in test_cases {
            assert_eq!(a.manhattan(b), expected);
            assert_eq!(b.manhattan(a), expected); // symmetric
        }
    }
}
