/// Sends data units, blocking until each is accepted.
pub trait SyncSender<DataUnit: ?Sized> {
    type Error;

    /// Sends one data unit.
    fn send(&mut self, data_unit: &DataUnit) -> Result<(), Self::Error>;
}
