use crate::{GridMap, Loc, Shape};

impl Shape {
    //! Regions

    /// Gets the connected regions of tiles that the `is_in` check picks.
    ///
    /// # Note
    /// - Each region is the tiles reached from its first over picked neighbors.
    /// - Regions connect across the edges of the shape that join.
    pub fn regions(self, is_in: impl Fn(Loc) -> bool) -> Vec<Vec<Loc>> {
        let mut seen: GridMap<bool> = GridMap::new(self.dim(), |loc: Loc| !is_in(loc));
        let mut regions: Vec<Vec<Loc>> = Vec::default();
        for start in self.dim().locs() {
            if !*seen.get(start) {
                regions.push(self.region(start, &mut seen));
            }
        }
        regions
    }

    /// Gets the tiles reached from the `start` over tiles not yet `seen`, and marks them seen.
    ///
    /// # Note
    /// - The start is the first of them, and traversal crosses the edges that join.
    pub fn region(self, start: Loc, seen: &mut GridMap<bool>) -> Vec<Loc> {
        debug_assert_eq!(seen.dims(), self.dim());
        debug_assert!(self.dim().contains(start));

        let mut region: Vec<Loc> = vec![start];
        seen.set(start, true);
        let mut index: usize = 0;
        while let Some(loc) = region.get(index).copied() {
            for next in loc.neighbors(self) {
                if !*seen.get(next) {
                    seen.set(next, true);
                    region.push(next);
                }
            }
            index += 1;
        }
        region
    }

    /// Gets a map giving each tile its index among the `regions`, or `None` if it is in none.
    pub fn region_ids(self, regions: &[Vec<Loc>]) -> GridMap<Option<usize>> {
        let mut ids: GridMap<Option<usize>> =
            GridMap::new_clone(self.dim(), None).with_wrap(self.wrap());
        for (id, region) in regions.iter().enumerate() {
            for loc in region {
                ids.set(*loc, Some(id));
            }
        }
        ids
    }
}

#[cfg(test)]
mod tests {
    use crate::{Dim, GridMap, Loc, Shape, Wrap};

    #[test]
    fn regions_and_region_ids() {
        let dim: Dim = Dim::new(6, 4);
        let unwrapped: Shape = Shape::new(dim, Wrap::NONE);
        let split: Vec<Vec<Loc>> = unwrapped.regions(|loc: Loc| loc.x == 0 || loc.x == 5);
        assert_eq!(split.len(), 2);

        let wrapped_x: Shape = Shape::new(dim, Wrap::new(true, false));
        let joined: Vec<Vec<Loc>> = wrapped_x.regions(|loc: Loc| loc.x == 0 || loc.x == 5);
        assert_eq!(joined.len(), 1);
        assert_eq!(joined[0].len(), 8);

        let ids: GridMap<Option<usize>> = unwrapped.region_ids(&split);
        assert_eq!(ids.shape(), unwrapped);
        for (expected, region) in split.iter().enumerate() {
            for loc in region {
                assert_eq!(*ids.get(*loc), Some(expected));
            }
        }
        assert_eq!(*ids.get(Loc::new(2, 1)), None);
    }

    #[test]
    fn neighbors_match_neighbor() {
        let shapes: [Shape; 4] = [
            Wrap::NONE,
            Wrap::new(true, false),
            Wrap::new(false, true),
            Wrap::new(true, true),
        ]
        .map(|wrap: Wrap| Shape::new(Dim::new(6, 4), wrap));

        for shape in shapes {
            for loc in shape.dim().locs() {
                let all: Vec<Loc> = loc.neighbors(shape).collect();
                for next in &all {
                    assert!(next.neighbors(shape).any(|back: Loc| back == loc));
                }
            }
        }
    }
}
