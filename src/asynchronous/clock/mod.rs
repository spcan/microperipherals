//! Abstractions over peripherals that can handle a clock-like signal (oscillating between high and low).

mod output;

pub use crate::common::Frequency;

pub use output::{ClockOutput, Signal};
