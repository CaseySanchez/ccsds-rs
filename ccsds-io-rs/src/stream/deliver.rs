use embedded_io_async::Write;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;

/// Delivers each data unit by writing all of its octets to an `embedded-io-async` stream and flushing it. Dropping the future before it completes may leave part of the data unit written.
pub struct StreamDeliver<Writer> {
    writer: Writer,
}

impl<Writer: Write> StreamDeliver<Writer> {
    pub fn new(writer: Writer) -> Self {
        Self { writer }
    }

    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    pub fn writer_mut(&mut self) -> &mut Writer {
        &mut self.writer
    }
}

impl<Writer: Write> ErrorType for StreamDeliver<Writer> {
    type Error = Writer::Error;
}

impl<'r, DataUnit: AsRef<[u8]> + ?Sized, Writer: Write> Deliver<&'r DataUnit> for StreamDeliver<Writer> {
    async fn deliver(&mut self, primitive: &'r DataUnit) -> Result<(), Self::Error> {
        if let Err(write_error) = self.writer.write_all(primitive.as_ref()).await {
            return Err(write_error);
        }

        self.writer.flush().await
    }
}

#[cfg(test)]
mod test {
    use crate::deliver::Deliver;
    use crate::stream::deliver::StreamDeliver;
    use crate::test_support::block_on;

    const FIRST_DATA_UNIT: [u8; 3] = [0x02, 0xDE, 0xAD];
    const SECOND_DATA_UNIT: [u8; 2] = [0x01, 0xBE];

    #[test]
    fn delivers_data_units_to_stream() {
        let mut stream = [0u8; 8];

        {
            let mut stream_deliver = StreamDeliver::new(&mut stream[..]);

            assert_eq!(block_on(stream_deliver.deliver(&FIRST_DATA_UNIT)), Ok(()));
            assert_eq!(block_on(stream_deliver.deliver(&SECOND_DATA_UNIT)), Ok(()));
            assert_eq!(stream_deliver.writer().len(), 3);
            assert_eq!(stream_deliver.writer_mut().len(), 3);
        }

        assert_eq!(&stream[..3], &FIRST_DATA_UNIT);
        assert_eq!(&stream[3..5], &SECOND_DATA_UNIT);
    }

    #[test]
    fn returns_write_error() {
        let mut stream = [0u8; 2];
        let mut stream_deliver = StreamDeliver::new(&mut stream[..]);

        assert!(block_on(stream_deliver.deliver(&FIRST_DATA_UNIT)).is_err());
    }
}
