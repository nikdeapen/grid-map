# grid-map

[![Crates.io](https://img.shields.io/crates/v/grid-map.svg)](https://crates.io/crates/grid-map)
[![Docs.rs](https://docs.rs/grid-map/badge.svg)](https://docs.rs/grid-map)
[![License: MIT](https://img.shields.io/crates/l/grid-map.svg)](https://opensource.org/licenses/MIT)

This library provides two-dimensional grid maps.

There is support for square and hexagonal grids as well as multiple coordinate integer sizes.

## Features

You must choose the scale and grid type, or use the default.

Map Configuration Examples:

```toml
# 32-bit square map
grid-map = "0.1.0-rc.5"

# 16-bit hexagonal map (with flat tops)
world-map = { package = "grid-map", version = "0.1.0-rc.5", features = ["scale-16", "hex-flat"] }

# 8-bit hexagonal map with pointy tops
city-map = { package = "grid-map", version = "0.1.0-rc.5", features = ["scale-8", "hex-pointy"] } 
```

### Scale (mutually exclusive, default: `scale-32`)

- `scale-8` -- `u8` coordinates
- `scale-16` -- `u16` coordinates
- `scale-32` -- `u32` coordinates

### Grid Type (mutually exclusive, default: `square`)

- `square` -- 4 directions (North, East, South, West)
- `hex-flat` -- 6 directions, flat-top hex (North, NorthEast, SouthEast, South, SouthWest, NorthWest)
- `hex-pointy` -- 6 directions, pointy-top hex (NorthEast, East, SouthEast, SouthWest, West, NorthWest)

## Types

- `Scale` -- the coordinate type (`u8`, `u16`, or `u32`)
- `Dim` -- grid dimensions (width, height)
- `Loc` -- grid location (x, y)
- `Dir` -- cardinal directions (varies by grid type)
- `Edge` -- an undirected edge between 2 adjacent tiles
- `Corner` -- a corner where adjacent tiles meet
- `GridMap<T>` -- a two-dimensional grid map
- `Wrap` -- which edges of a grid join the opposite ones
- `Shape` -- the dimensions of a grid and its wrap
- `Layout` -- where the tiles of a grid lie in space
- `Point` -- a point on a grid, in tiles

## Wrapping

A grid can wrap around its edges, like a map of the world that wraps east to west.

```rust
let map: GridMap<u8> = GridMap::new_default(Dim::new(80, 50)).with_wrap(Wrap::new(true, false));
```

- `Loc::neighbor`, `Loc::neighbors` and `Loc::distance` take the `Shape`, and cross the edges that join.
- `Shape::offset`, `Shape::regions`, `Shape::region` and `Shape::region_ids` cross the edges that join.
- `Edge` and `Corner` provide canonical tile-edge and tile-corner topology for any `Shape`.
- A pointy-top hex grid wraps `y` only with an even height, and a flat-top one wraps `x` only with an even width.

## Geometry

A `Layout` places the tiles of a grid in space, for drawing it. It's the only part that uses floats.

```rust
let layout: Layout = Layout::new(map.shape());
let middle: Point = layout.middle(loc);
```

- The tiles are a tile across, with x running east and y running south.
- `middle`, `corner` and `step` place a tile, a corner and the step to its neighbor, and `span` is the grid's size.
- `loc_at` finds the tile a point is in, across the edges that join.
- `wrap` and `nearest_copy` move a point between its copies, across the edges that join.
