use core::future::Future;

/// Receives data units asynchronously.
pub trait AsyncReceiver {
    type Error;

    /// Returns a future that resolves once one data unit is received into `buffer`, yielding its length in octets.
    fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>>;
}
