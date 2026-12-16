//! Common abstraction for representing frequency units.

/// Clock frequency in `Hz`.
#[cfg(not(target_pointer_width = "16"))]
pub type Frequency = usize;

/// Clock frequency in `Hz`.
/// Utilizes`u32` as the underlying type on 16-bit and 8-bit targets, as `usize` could only hold up to 65.535 Hz.
#[cfg(target_pointer_width = "16")]
pub type Frequency = u32;
