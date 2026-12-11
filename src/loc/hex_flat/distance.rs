use crate::{Loc, Shape};

impl Loc {
    //! Distance

    /// Gets the fewest steps to the `other` location, on a grid of the `shape`.
    ///
    /// # Note
    /// - The steps may cross the edges of the shape that join.
    pub fn distance(self, other: Loc, shape: Shape) -> usize {
        let from: [i64; 2] = [i64::from(self.x), i64::from(self.y)];
        shape
            .copies(other)
            .map(|to: [i64; 2]| Self::steps(from, to))
            .min()
            .unwrap_or_default()
    }

    /// Gets the fewest steps from the column and row `from` to the column and row `to`.
    fn steps(from: [i64; 2], to: [i64; 2]) -> usize {
        let [q1, r1]: [i64; 2] = Self::axial(from);
        let [q2, r2]: [i64; 2] = Self::axial(to);
        let (dq, dr): (i64, i64) = (q2 - q1, r2 - r1);
        ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as usize
    }

    /// Gets the axial coordinates of the column and row, as odd columns are shifted south.
    fn axial([x, y]: [i64; 2]) -> [i64; 2] {
        [x, y - (x - (x & 1)) / 2]
    }
}
