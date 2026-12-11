use crate::{Dim, Loc, Scale, Wrap};
use std::fmt::{Debug, Display, Formatter};

/// The dimensions of a grid and how it wraps around its edges.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Default)]
pub struct Shape {
    dim: Dim,
    wrap: Wrap,
}

impl Shape {
    //! Construction

    /// Creates a new shape.
    ///
    /// # Note
    /// - On a hex grid with pointy tops, the height must be even to wrap `y`.
    /// - On a hex grid with flat tops, the width must be even to wrap `x`.
    pub const fn new(dim: Dim, wrap: Wrap) -> Self {
        // The offset rows or columns alternate, so a wrap across them keeps their parity.
        debug_assert!(
            !(cfg!(feature = "hex-pointy") && wrap.y && !dim.h.is_multiple_of(2)),
            "a pointy hex grid wraps y only with an even height"
        );
        debug_assert!(
            !(cfg!(feature = "hex-flat") && wrap.x && !dim.w.is_multiple_of(2)),
            "a flat hex grid wraps x only with an even width"
        );

        Self { dim, wrap }
    }
}

impl From<Dim> for Shape {
    fn from(dim: Dim) -> Self {
        Self::new(dim, Wrap::NONE)
    }
}

impl Shape {
    //! Properties

    /// Gets the dimensions.
    pub const fn dim(self) -> Dim {
        self.dim
    }

    /// Gets the wrap.
    pub const fn wrap(self) -> Wrap {
        self.wrap
    }
}

impl Shape {
    //! Offsets

    /// Gets the location `dx` columns east and `dy` rows south of the `loc`.
    ///
    /// # Note
    /// - It wraps across the edges that join, and is `None` past the others.
    /// - On a hex grid, the offset is in rows and columns, not in steps.
    pub fn offset(self, loc: Loc, dx: i64, dy: i64) -> Option<Loc> {
        debug_assert!(self.dim.contains(loc));

        self.loc(i64::from(loc.x) + dx, i64::from(loc.y) + dy)
    }

    /// Gets the location of column `x` and row `y`, which may be past the grid's edges.
    ///
    /// # Note
    /// - It wraps across the edges that join, and is `None` past the others.
    pub(crate) fn loc(self, x: i64, y: i64) -> Option<Loc> {
        let x: Scale = Self::wrap_axis(x, self.dim.w, self.wrap.x)?;
        let y: Scale = Self::wrap_axis(y, self.dim.h, self.wrap.y)?;
        Some(Loc::new(x, y))
    }

    /// Gets the `value` on an axis of the `size`, wrapped if it `wraps`.
    fn wrap_axis(value: i64, size: Scale, wraps: bool) -> Option<Scale> {
        let size: i64 = i64::from(size);
        if (0..size).contains(&value) {
            Some(value as Scale)
        } else if wraps {
            Some(value.rem_euclid(size) as Scale)
        } else {
            None
        }
    }
}

impl Shape {
    //! Copies

    /// Gets the copies of the `loc` a grid's width or height apart, across the edges that join.
    ///
    /// # Note
    /// - Each copy is its column and row, which may be past the grid's edges.
    pub(crate) fn copies(self, loc: Loc) -> impl Iterator<Item = [i64; 2]> {
        let (x, y): (i64, i64) = (i64::from(loc.x), i64::from(loc.y));
        let xs: [i64; 3] = Self::axis_copies(x, self.dim.w, self.wrap.x);
        let ys: [i64; 3] = Self::axis_copies(y, self.dim.h, self.wrap.y);
        xs.into_iter()
            .flat_map(move |x: i64| ys.map(|y: i64| [x, y]))
    }

    /// Gets the copies of the `value` on an axis of the `size`.
    ///
    /// # Note
    /// - An axis that doesn't wrap has the value thrice.
    fn axis_copies(value: i64, size: Scale, wraps: bool) -> [i64; 3] {
        let size: i64 = if wraps { i64::from(size) } else { 0 };
        [value - size, value, value + size]
    }
}

impl Debug for Shape {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for Shape {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let x: &str = if self.wrap.x { " wrap-x" } else { "" };
        let y: &str = if self.wrap.y { " wrap-y" } else { "" };
        write!(f, "{}{x}{y}", self.dim)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, Loc, Shape, Wrap};

    #[test]
    fn offset() {
        let dim: Dim = Dim::new(4, 4);
        let test_cases: &[(Wrap, Loc, i64, i64, Option<Loc>)] = &[
            (Wrap::NONE, Loc::new(1, 1), 2, 1, Some(Loc::new(3, 2))),
            (Wrap::NONE, Loc::new(0, 0), -1, 0, None),
            (Wrap::NONE, Loc::new(3, 3), 0, 1, None),
            (
                Wrap::new(true, false),
                Loc::new(0, 1),
                -1,
                0,
                Some(Loc::new(3, 1)),
            ),
            (
                Wrap::new(true, false),
                Loc::new(3, 1),
                6,
                0,
                Some(Loc::new(1, 1)),
            ),
            (Wrap::new(true, false), Loc::new(0, 0), 0, -1, None),
            (
                Wrap::new(false, true),
                Loc::new(1, 0),
                0,
                -1,
                Some(Loc::new(1, 3)),
            ),
            (Wrap::new(false, true), Loc::new(0, 1), -1, 0, None),
            (
                Wrap::new(true, true),
                Loc::new(0, 0),
                -1,
                -1,
                Some(Loc::new(3, 3)),
            ),
        ];
        for &(wrap, loc, dx, dy, expected) in test_cases {
            let shape: Shape = Shape::new(dim, wrap);
            assert_eq!(shape.offset(loc, dx, dy), expected, "{shape} loc={loc}");
        }
    }
}
