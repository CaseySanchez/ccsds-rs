/// Receives data units, blocking until one is available.
pub trait SyncReceiver {
    type Error;

    /// Receives one data unit into `buffer` and returns its length in octets.
    fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error>;
}
