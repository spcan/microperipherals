//! Impementation contract.
//! None of the methods in this abstraction shall block for longer than necessary to configure the clock signal.
//! This abstraction shall never be implemented as a CPU controlled toggle of GPIOs.
//! The implementations shall accept a duty cycle of 50%. Other dutycycles may be implemented, at the discretion of the implementors.
//! The implementations shall accept a frequency of at least 1 Hz. Higher frequencies may be implemented, at the discretion of the implementors.
//! The implementations' output shall be either [`Kind::Single`] or [`Kind::Differential`].
//! The implementations shall contain the GPIO configuration necessary to output the signal.
//! No restrictions are placed on the typing of the implementations. The underlying GPIO types may or may not be type erased.

use crate::common::Frequency;

/// A [`ClockOutput`] is a peripheral that can output a clock-like signal through a GPIO.
pub trait ClockOutput {
    /// Configures the [`ClockOutput`] with the given frequency and duty cycle.
    /// Returns an [`Error`] if the requested duty cycle or [`Frequency`] is outside of what is achievable by the implementor.
    /// Returns the duty cycle and [`Frequency`] achieved. The user must decide if the achieved configuration is valid.
    fn configure(&mut self, duty: u8, frequency: Frequency) -> Result<(u8, Frequency), Error>;

    /// Enables the [`ClockOutput`] and starts generating the external signal.
    fn enable(&mut self);

    /// Disables the [`ClockOutput`] and stops generating the external signal.
    fn disable(&mut self);

    /// The [`ClockOutput::duty`] function shall return the current dutycycle of the clock as a percentage.
    fn duty(&self) -> u8;

    /// The [`ClockOutput::frequency`] function shall return the current frequency of the clock in `Hz`.
    fn frequency(&self) -> Frequency;

    /// Returns the [`Signal`] type of GPIO output of this [`ClockOutput`].
    fn signal(&self) -> Signal;
}

/// Errors associated with [`ClockOutput`].
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// The duty cycle requested cannot be provided.
    InvalidDutyCycle,

    /// The frequency requested cannot be provided.
    InvalidFrequency,
}

/// The kind of signal a [`ClockOutput`] can generate.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Signal {
    /// Single ended signal.
    Single,

    /// Differential signal.
    Differential,
}
