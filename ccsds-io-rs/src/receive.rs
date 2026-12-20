use crate::error_type::ErrorType;

/// Produces one received data unit in a caller-supplied buffer.
pub trait Receive: ErrorType {
    /// The received data unit, borrowing from the buffer passed to `receive`.
    type Item<'b>;

    /// Completes when a data unit has been written into `buffer`. When a wrapper races this future against others, dropping it before it completes must not lose a data unit.
    fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> impl Future<Output = Result<Self::Item<'b>, Self::Error>>;
}

#[cfg(test)]
mod test {
    use crate::error_type::ErrorType;
    use crate::receive::Receive;
    use crate::test_support::block_on;

    struct Constant {
        octet: u8,
        length: usize,
    }

    impl ErrorType for Constant {
        type Error = usize;
    }

    impl Receive for Constant {
        type Item<'b> = &'b [u8];

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
            let data_unit = match buffer.get_mut(..self.length) {
                Some(data_unit) => data_unit,
                None => return Err(self.length),
            };

            data_unit.fill(self.octet);

            Ok(data_unit)
        }
    }

    async fn receive_octets<'b, Lower>(lower: &mut Lower, buffer: &'b mut [u8]) -> Result<&'b [u8], Lower::Error>
    where
        Lower: for<'c> Receive<Item<'c> = &'c [u8]>,
    {
        lower.receive(buffer).await
    }

    #[test]
    fn receives_into_buffer() {
        let mut constant = Constant { octet: 0xAB, length: 2 };
        let mut buffer = [0u8; 4];

        assert_eq!(block_on(receive_octets(&mut constant, &mut buffer)), Ok(&[0xAB, 0xAB][..]));
    }

    #[test]
    fn returns_error() {
        let mut constant = Constant { octet: 0xAB, length: 8 };
        let mut buffer = [0u8; 4];

        assert_eq!(block_on(receive_octets(&mut constant, &mut buffer)), Err(8));
    }
}
