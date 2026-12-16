

use super::Pulse;

pub trait PulseOutput {
    type Error;

    /// Generates the [`Pulse`] given the amount of times defined in [`Execute`].
    fn oneshot(&mut self, pulse: Pulse, execute: Execute) -> Result<(), Self::Error>;

    /// Generates all the [`Pulse`]s in the given list, each one the amount of times defined by the paired [`Execute`].
    fn generate(&mut self, list: &[(Pulse, Execute)]) -> Result<(), Self::Error>;
}

/// Determines the amount of times that a [`Pulse`] will be executed.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Execute {
    /// The [`Pulse`] will execute once and then stop.
    /// This is equivalent to [`Execute::Repeat(1)`].
    Once,

    /// The [`Pulse`] will execute the given amount of times and then stop.
    /// If the [`Pulse::Repeat`] value is `0`, the [`Pulse`] shall NOT execute.
    Repeat(usize),

    /// The [`Pulse`] will execute continuously.
    Forever,
}
