use crate::Loc;

impl Loc {
    //! Distance

    /// Gets the manhattan distance to the `other` location
    pub fn manhattan(self, other: Loc) -> usize {
        let dx: usize = self.x.abs_diff(other.x) as usize;
        let dy: usize = self.y.abs_diff(other.y) as usize;
        dx + dy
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
