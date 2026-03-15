use crate::{Dim, Loc};

impl Dim {
    //! Iteration

    /// Returns an iterator over all locations in the dimensions
    pub fn locs(self) -> DimLocs {
        DimLocs::from(self)
    }
}

/// An iterator over all `Loc`s in a `Dim`.
#[derive(Clone, Debug)]
pub struct DimLocs {
    dims: Dim,
    current: Loc,
}

impl From<Dim> for DimLocs {
    fn from(dims: Dim) -> Self {
        Self {
            dims,
            current: Loc::default(),
        }
    }
}

impl Iterator for DimLocs {
    type Item = Loc;

    fn next(&mut self) -> Option<Loc> {
        if self.current.x < self.dims.w && self.current.y < self.dims.h {
            let loc: Loc = Loc::new(self.current.x, self.current.y);
            self.current.x += 1;
            if self.current.x >= self.dims.w {
                self.current.x = 0;
                self.current.y += 1;
            }
            Some(loc)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining: usize = self.dims.size()
            - (self.current.y as usize * self.dims.w as usize + self.current.x as usize);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for DimLocs {}

#[cfg(test)]
mod tests {
    use crate::{Dim, Loc};

    #[test]
    fn locs_order() {
        let dim: Dim = Dim::new(2, 2);
        let locs: Vec<Loc> = dim.locs().collect();
        assert_eq!(
            locs,
            vec![
                Loc::new(0, 0),
                Loc::new(1, 0),
                Loc::new(0, 1),
                Loc::new(1, 1),
            ]
        );
    }

    #[test]
    fn locs_count() {
        let dim: Dim = Dim::new(4, 3);
        assert_eq!(dim.locs().count(), 12);
    }

    #[test]
    fn locs_empty() {
        let dim: Dim = Dim::new(0, 5);
        assert_eq!(dim.locs().count(), 0);
    }

    #[test]
    fn locs_exact_size() {
        let dim: Dim = Dim::new(3, 3);
        let mut iter = dim.locs();
        assert_eq!(iter.len(), 9);
        iter.next();
        assert_eq!(iter.len(), 8);
    }
}
