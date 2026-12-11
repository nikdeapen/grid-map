/// Which edges of a grid join the opposite ones.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct Wrap {
    /// The west and east edges join.
    pub x: bool,

    /// The north and south edges join.
    pub y: bool,
}

impl Wrap {
    //! Constants

    /// No edges join.
    pub const NONE: Self = Self::new(false, false);
}

impl Wrap {
    //! Construction

    /// Creates a new wrap.
    pub const fn new(x: bool, y: bool) -> Self {
        Self { x, y }
    }
}
