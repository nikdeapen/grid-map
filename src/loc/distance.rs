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
    fn manhattan_same() {
        let loc: Loc = Loc::new(3, 4);
        assert_eq!(loc.manhattan(loc), 0);
    }

    #[test]
    fn manhattan_axis() {
        let a: Loc = Loc::new(0, 0);
        let b: Loc = Loc::new(5, 0);
        assert_eq!(a.manhattan(b), 5);
    }

    #[test]
    fn manhattan_diagonal() {
        let a: Loc = Loc::new(0, 0);
        let b: Loc = Loc::new(3, 4);
        assert_eq!(a.manhattan(b), 7);
    }

    #[test]
    fn manhattan_symmetric() {
        let a: Loc = Loc::new(1, 5);
        let b: Loc = Loc::new(4, 2);
        assert_eq!(a.manhattan(b), b.manhattan(a));
    }
}
