//! Digital Video Port interface abstraction.

use core::task::Waker;


pub trait DVPInput {
    type Error;

    /// Reads `n` frames into the given buffers. The implementation must validate that the buffers
    /// provide sufficient space to hold all the frames.
    async fn read(&mut self, buffer: &[&[u8]], n: usize) -> Result<usize, Self::Error>;
}

pub trait DVPInputContinuous: DVPInput {
    /// Lanuches the device to continously read out frames into the given buffers.
    /// The provided `waker` shall be called after every frame buffer is filled.
    /// The number of frame buffers provided shall be greater than 1.
    /// This method shall return and shall not block forever. The implementation is allowed
    /// to perform internal blocking or asynchronous operations for a bounded time.
    async fn launch(&mut self, buffer: &[&[u8]], waker: Waker) -> Result<(), Self::Error>;
}
