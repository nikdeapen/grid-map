pub use loc::*;

#[cfg(feature = "hex-flat")]
mod hex_flat;
#[cfg(feature = "hex-pointy")]
mod hex_pointy;
mod loc;
#[cfg(feature = "square")]
mod square;

#[cfg(test)]
mod test_util {
    use crate::{Dim, Dir, GridMap, Loc};
    use std::collections::VecDeque;

    /// Gets the fewest steps from the `start` to each location within the `dims`, by neighbors.
    pub fn steps(start: Loc, dims: Dim) -> GridMap<Option<usize>> {
        let mut steps: GridMap<Option<usize>> = GridMap::new_default(dims);
        steps.set(start, Some(0));
        let mut queue: VecDeque<Loc> = VecDeque::from([start]);
        while let Some(loc) = queue.pop_front() {
            let next: usize = steps.get(loc).unwrap() + 1;
            for neighbor in Dir::ALL
                .into_iter()
                .filter_map(|dir| loc.neighbor(dir, dims))
            {
                if steps.get(neighbor).is_none() {
                    steps.set(neighbor, Some(next));
                    queue.push_back(neighbor);
                }
            }
        }
        steps
    }
}
