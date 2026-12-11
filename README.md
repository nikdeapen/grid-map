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
grid-map = "0.1.0-rc.3"

# 16-bit hexagonal map (with flat tops)
world-map = { package = "grid-map", version = "0.1.0-rc.3", features = ["scale-16", "hex-flat"] }

# 8-bit hexagonal map with pointy tops
city-map = { package = "grid-map", version = "0.1.0-rc.3", features = ["scale-8", "hex-pointy"] } 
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
- `GridMap<T>` -- a two-dimensional grid map
- `Wrap` -- which edges of a grid join the opposite ones
- `Shape` -- the dimensions of a grid and its wrap

## Wrapping

A grid can wrap around its edges, like a map of the world that wraps east to west.

```rust
let map: GridMap<u8> = GridMap::new_default(Dim::new(80, 50)).with_wrap(Wrap::new(true, false));
```

- `Loc::neighbor` and `Loc::distance` take the `Shape`, and cross the edges that join.
- `Shape::offset` moves a location by columns and rows, across the edges that join.
- A pointy-top hex grid wraps `y` only with an even height, and a flat-top one wraps `x` only with an even width.

## Geometry

The tiles are a tile across, with x running east and y running south.

- `Loc::middle` -- the middle of a tile
- `Dir::step` -- the step from the middle of a tile to its neighbor's
- `Loc::CORNER_RADIUS` -- the distance from the middle of a tile to its corners
- `Loc::ROW_SPACING` (`hex-pointy`) and `Loc::COLUMN_SPACING` (`hex-flat`) -- the distance between rows or columns
