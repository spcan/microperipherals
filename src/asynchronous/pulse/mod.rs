//! Abstractions over peripherals that can output or measure pulses.

mod output;

pub use crate::common::Frequency;

pub use output::PulseOutput;

/// All variants that can define a [`Pulse`].
pub enum Pulse {
    /// Generates a [`Pulse`] from a [`Frequency`] and a duty cycle (as a percentage).
    /// Duty cycle values over 100 shall be clamped to 100.
    Frequency(Frequency, u8),

    /// Defines a [`Pulse`] from the time in nanoseconds of the high and low sections of the [`Pulse`].
    Timing(usize, usize),
}
