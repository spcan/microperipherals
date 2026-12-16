//! Pulse input.
//! The implementation's minimum resolution shall be 1 millisecond.
//! The [`PulseInput::Measurement`] shall be a strictly positive integer quantities.

/// Helper struct to represent the duty cycle output by a implementation as a fraction of its MAX value.
#[repr(transparent)]
pub struct DutyCyle<U: Div<Self, Output = Self> + Sized, const MAX: U>(U);

/// Helper struct to represent the high time and low time of a pulse.
#[repr(transparent)]
pub struct HighLow<U: Div<Self, Output = Self> + Sized>([U; 2]);

/// Helper struct to represent the high time of a pulse.
#[repr(transparent)]
pub struct High<U: Sized>(U);

/// Helper struct to represent the low time of a pulse.
#[repr(transparent)]
pub struct Low<U: Sized>(U);

pub trait PulseInput {
    type Measurement;

    /// Measures the configured characteristics from incoming pulses until the given buffer is filled.
    async fn measure(&mut self, data: &mut [Self::Measurement]) -> Result<(), Self::Error>;

    /// Configures the [`PulseInput`] to measure the given [`Characteristic`]s.
    fn configure(&mut self, characteristics: Characteristic) -> Result<(), Error>;

    /// Returns the [`Characteristic`]s that are measured by the [`PuylseInput`] in its current configuration.
    fn characteristics(&self) -> Characteristic;

    /// Returns the resolution of this [`PulseInput`] in nanoseconds.
    fn resolution(&self);
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Characteristic {
    /// Time spent by a pulse in high level.
    TimeHigh,

    /// Time spend by a pulse in low level.
    TimeLow,

    /// The duty cycle of a pulse.
    DutyCycle,
}
