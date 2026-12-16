//! General abstraction for microcontroller peripherals.
//! The traits and abstraction in this crate are designed with the mission to enabe easy driver implementation.

#![no_std]

#![allow(async_fn_in_trait)]

#[cfg(not(feature = "blocking-only"))]
pub mod asynchronous;

#[cfg(feature = "asynchronous-only")]
pub use asynchronous::*;

#[cfg(not(feature = "asynchronous-only"))]
pub mod blocking;

#[cfg(feature = "blocking-only")]
pub use blocking::*;

pub mod common;

#[cfg(all(feature = "asynchronous-only", feature = "blocking-only"))]
compile_error!("Features asynchronous-only and blocking-only cannot be enabled at the same time");
