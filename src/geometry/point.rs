/// A point on a grid, in tiles.
///
/// # Note
/// - X runs east and y runs south.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    //! Construction

    /// Creates a new point.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}
