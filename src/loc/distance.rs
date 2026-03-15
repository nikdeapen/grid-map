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
