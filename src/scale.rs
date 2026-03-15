#[cfg(any(
    all(feature = "scale-8", feature = "scale-16"),
    all(feature = "scale-8", feature = "scale-32"),
    all(feature = "scale-16", feature = "scale-32"),
))]
compile_error!("features `scale-8`, `scale-16`, and `scale-32` are mutually exclusive");

#[cfg(not(any(feature = "scale-8", feature = "scale-16", feature = "scale-32")))]
compile_error!("one of `scale-8`, `scale-16`, or `scale-32` must be enabled");

/// The scale type for grid coordinates.
#[cfg(feature = "scale-8")]
pub type Scale = u8;

/// The scale type for grid coordinates.
#[cfg(feature = "scale-16")]
pub type Scale = u16;

/// The scale type for grid coordinates.
#[cfg(feature = "scale-32")]
pub type Scale = u32;
