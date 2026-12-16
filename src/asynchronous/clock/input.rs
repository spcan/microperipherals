//! Impementation contract.

use crate::common::Frequency;

/// A [`ClockInput`] is a peripheral that can receive a clock-like signal through a GPIO.
pub trait ClockInput {
    /// Waits for the next tick of the [`ClockInput`]'s GPIOs.
    ///
    /// <div class="warning">
    ///
    /// Only ticks that happen while this function is being awaited are observed.
    /// Ticks between two calls to [`ClockInput::tick`] may be missed, so this method must not be used
    /// to count ticks of a signal whose period is shorter than the caller's wake-up latency.
    /// This method may never return if the clock signal does not produce an oscillation.
    ///
    /// </div>
    async fn tick(&mut self);

    /// Sets the [`Polarity`] that this [`ClockInput`] receives.
    /// Returns an [`Error`] if the [`Polarity`] is not valid for this [`ClockInput`].
    fn configure(&mut self, polarity: Polarity) -> Result<(), Error>;

    /// Returns the current [`Polarity`] of this [`ClockInput`].
    fn polarity(&self) -> Polarity;
}

/// The kind of polarity a [`ClockInput`] can receive.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Polarity {
    /// The clock ticks on a all transitions, from low to high and from high to low.
    AllTransitions,

    /// The clock ticks on a transition from low to high.
    HighTransition,

    /// The clock ticks on a transition from high to low.
    LowTransition,
}
