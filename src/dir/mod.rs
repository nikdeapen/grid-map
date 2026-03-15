#[cfg(any(
    all(feature = "square", feature = "hex-flat"),
    all(feature = "square", feature = "hex-pointy"),
    all(feature = "hex-flat", feature = "hex-pointy"),
))]
compile_error!("features `square`, `hex-flat`, and `hex-pointy` are mutually exclusive");

#[cfg(not(any(feature = "square", feature = "hex-flat", feature = "hex-pointy")))]
compile_error!("one of `square`, `hex-flat`, or `hex-pointy` must be enabled");

#[cfg(feature = "hex-flat")]
pub use hex_flat::*;
#[cfg(feature = "hex-pointy")]
pub use hex_pointy::*;
#[cfg(feature = "square")]
pub use square::*;

#[cfg(feature = "hex-flat")]
mod hex_flat;
#[cfg(feature = "hex-pointy")]
mod hex_pointy;
#[cfg(feature = "square")]
mod square;
