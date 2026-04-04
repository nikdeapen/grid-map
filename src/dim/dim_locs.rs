use crate::{Dim, Loc};
use std::iter::FusedIterator;

/// Responsible for iterating over locations within dimensions.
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

impl FusedIterator for DimLocs {}

#[cfg(test)]
mod tests {
    use crate::{Dim, Loc};

    #[test]
    fn order() {
        let dims: Dim = Dim::new(2, 2);
        let locs: Vec<Loc> = dims.locs().collect();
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
    fn count() {
        let dims: Dim = Dim::new(4, 3);
        assert_eq!(dims.locs().count(), dims.size());
    }

    #[test]
    fn empty() {
        let dims: Dim = Dim::new(0, 5);
        assert_eq!(dims.locs().count(), 0);
    }

    #[test]
    fn exact_size() {
        let dims: Dim = Dim::new(3, 3);
        let mut iter = dims.locs();
        assert_eq!(iter.len(), 9);
        iter.next();
        assert_eq!(iter.len(), 8);
    }
}
