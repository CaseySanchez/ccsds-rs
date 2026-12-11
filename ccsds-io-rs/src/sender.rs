use core::future::Future;

/// Sends data units.
pub trait Sender<DataUnit: ?Sized> {
    type Error;

    /// Returns a future that resolves once one data unit is accepted.
    fn send(&mut self, data_unit: &DataUnit) -> impl Future<Output = Result<(), Self::Error>>;
}
