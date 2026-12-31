use core::convert::Infallible;

use embedded_io_async::Read;

use crate::error_type::ErrorType;
use crate::framing::DataUnitLength;
use crate::framing::Framing;
use crate::receive::Receive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamReceiveError<ReadError = Infallible, FramingError = Infallible> {
    ReadError(ReadError),
    /// The framing rejected the octets read so far, which are discarded.
    FramingError(FramingError),
    /// The stream ended.
    EndOfStream,
    /// `LENGTH` is shorter than the framing's minimum buffer length.
    InvalidLength,
    /// The framing returned a length that the octets read so far contradict; those octets are discarded.
    InvalidDataUnitLength,
    /// The data unit is longer than `LENGTH`; its octets are discarded from the stream.
    DataUnitTooLong,
    /// The caller-supplied buffer is shorter than the data unit, which is kept for the next `receive`.
    BufferTooShort,
}

/// Receives data units from an `embedded-io-async` stream, each delimited by `DataUnitFraming`, through a buffer of `LENGTH` octets. It never reads past the end of the data unit being received. Dropping the future before it completes loses no octet when the reader's `read` is cancel-safe.
pub struct StreamReceive<Reader, DataUnitFraming, const LENGTH: usize> {
    reader: Reader,
    framing: DataUnitFraming,
    octets: [u8; LENGTH],
    filled: usize,
    discard: usize,
}

impl<Reader: Read, DataUnitFraming: Framing, const LENGTH: usize> StreamReceive<Reader, DataUnitFraming, LENGTH> {
    /// Returns `InvalidLength` when `LENGTH` is shorter than the framing's minimum buffer length.
    pub fn new(reader: Reader, framing: DataUnitFraming) -> Result<Self, StreamReceiveError<Reader::Error, DataUnitFraming::Error>> {
        if LENGTH < framing.minimum_buffer_length() {
            return Err(StreamReceiveError::InvalidLength);
        }

        Ok(Self { reader, framing, octets: [0u8; LENGTH], filled: 0, discard: 0 })
    }

    pub fn reader(&self) -> &Reader {
        &self.reader
    }

    pub fn reader_mut(&mut self) -> &mut Reader {
        &mut self.reader
    }

    pub fn framing(&self) -> &DataUnitFraming {
        &self.framing
    }

    async fn read_into_octets(&mut self, octets_end: usize) -> Result<usize, StreamReceiveError<Reader::Error, DataUnitFraming::Error>> {
        let octets_start = self.filled;

        let destination = match self.octets.get_mut(octets_start..octets_end) {
            Some(destination) => destination,
            None => unreachable!(),
        };

        match self.reader.read(destination).await {
            Ok(0) => Err(StreamReceiveError::EndOfStream),
            Ok(octets_read) => Ok(octets_read),
            Err(read_error) => Err(StreamReceiveError::ReadError(read_error)),
        }
    }
}

impl<Reader: Read, DataUnitFraming: Framing, const LENGTH: usize> ErrorType for StreamReceive<Reader, DataUnitFraming, LENGTH> {
    type Error = StreamReceiveError<Reader::Error, DataUnitFraming::Error>;
}

impl<Reader: Read, DataUnitFraming: Framing, const LENGTH: usize> Receive for StreamReceive<Reader, DataUnitFraming, LENGTH> {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        loop {
            if self.discard > 0 {
                let discard_end = self.discard.min(LENGTH);

                match self.read_into_octets(discard_end).await {
                    Ok(octets_read) => self.discard -= octets_read,
                    Err(stream_receive_error) => return Err(stream_receive_error),
                }

                continue;
            }

            let octets_start = 0;
            let octets_end = octets_start + self.filled;

            let octets = match self.octets.get(octets_start..octets_end) {
                Some(octets) => octets,
                None => unreachable!(),
            };

            let data_unit_length = match self.framing.data_unit_length(octets) {
                Ok(data_unit_length) => data_unit_length,
                Err(framing_error) => {
                    self.filled = 0;

                    return Err(StreamReceiveError::FramingError(framing_error));
                },
            };

            let (data_unit_end, complete) = match data_unit_length {
                DataUnitLength::Incomplete(minimum_length) => (minimum_length, false),
                DataUnitLength::Complete(length) => (length, true),
            };

            let consistent = if complete {
                data_unit_end > 0 && data_unit_end >= self.filled
            } else {
                data_unit_end > self.filled
            };

            if !consistent {
                self.filled = 0;

                return Err(StreamReceiveError::InvalidDataUnitLength);
            }

            if data_unit_end > LENGTH {
                self.discard = if complete {
                    data_unit_end - self.filled
                } else {
                    0
                };

                self.filled = 0;

                return Err(StreamReceiveError::DataUnitTooLong);
            }

            if complete && data_unit_end == self.filled {
                let data_unit_start = 0;

                let destination = match buffer.get_mut(data_unit_start..data_unit_end) {
                    Some(destination) => destination,
                    None => return Err(StreamReceiveError::BufferTooShort),
                };

                let data_unit = match self.octets.get(data_unit_start..data_unit_end) {
                    Some(data_unit) => data_unit,
                    None => unreachable!(),
                };

                destination.copy_from_slice(data_unit);
                self.filled = 0;

                return Ok(destination);
            }

            match self.read_into_octets(data_unit_end).await {
                Ok(octets_read) => self.filled += octets_read,
                Err(stream_receive_error) => return Err(stream_receive_error),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use embedded_io_async::ErrorKind;
    use embedded_io_async::ErrorType;
    use embedded_io_async::Read;

    use crate::framing::DataUnitLength;
    use crate::framing::FixedLengthFraming;
    use crate::framing::Framing;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::stream::receive::StreamReceive;
    use crate::stream::receive::StreamReceiveError;
    use crate::test_support::block_on;

    const FIRST_DATA_UNIT: [u8; 3] = [0x02, 0xDE, 0xAD];
    const SECOND_DATA_UNIT: [u8; 2] = [0x01, 0xBE];
    const LONG_DATA_UNIT: [u8; 7] = [0x06, 1, 2, 3, 4, 5, 6];
    const FRAMING_ERROR_PREFIX: u8 = 0xFF;
    const INCONSISTENT_PREFIX: u8 = 0xFE;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct TestFramingError;

    /// Frames data units whose first octet is the number of octets that follow it, rejecting `FRAMING_ERROR_PREFIX` and returning a zero length for `INCONSISTENT_PREFIX`.
    struct LengthPrefixFraming;

    impl Framing for LengthPrefixFraming {
        type Error = TestFramingError;

        fn minimum_buffer_length(&self) -> usize {
            1
        }

        fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
            match octets.first() {
                None => Ok(DataUnitLength::Incomplete(1)),
                Some(&FRAMING_ERROR_PREFIX) => Err(TestFramingError),
                Some(&INCONSISTENT_PREFIX) => Ok(DataUnitLength::Complete(0)),
                Some(&prefix) => Ok(DataUnitLength::Complete(1 + usize::from(prefix))),
            }
        }
    }

    /// Reads at most `chunk` octets per `read`, failing once `fail_at` octets were read.
    struct ChunkedReader<'s> {
        stream: &'s [u8],
        chunk: usize,
        fail_at: Option<usize>,
        read: usize,
    }

    impl ErrorType for ChunkedReader<'_> {
        type Error = ErrorKind;
    }

    impl Read for ChunkedReader<'_> {
        async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            if self.fail_at == Some(self.read) {
                return Err(ErrorKind::Other);
            }

            let octets_read = buffer.len().min(self.chunk).min(self.stream.len());

            buffer[..octets_read].copy_from_slice(&self.stream[..octets_read]);
            self.stream = &self.stream[octets_read..];
            self.read += octets_read;

            Ok(octets_read)
        }
    }

    fn stream_of(data_units: &[&[u8]], stream: &mut [u8; 64]) -> usize {
        let mut length = 0;

        for data_unit in data_units {
            stream[length..length + data_unit.len()].copy_from_slice(data_unit);
            length += data_unit.len();
        }

        length
    }

    fn stream_receive<const LENGTH: usize>(chunked_reader: ChunkedReader<'_>) -> StreamReceive<ChunkedReader<'_>, LengthPrefixFraming, LENGTH> {
        match StreamReceive::new(chunked_reader, LengthPrefixFraming) {
            Ok(stream_receive) => stream_receive,
            Err(error) => panic!("invalid length: {:?}", error),
        }
    }

    #[test]
    fn rejects_length_shorter_than_minimum_buffer_length() {
        assert_eq!(StreamReceive::<&[u8], _, 0>::new(&[][..], LengthPrefixFraming).err(), Some(StreamReceiveError::InvalidLength));
        assert!(StreamReceive::<&[u8], _, 1>::new(&[][..], LengthPrefixFraming).is_ok());
    }

    #[test]
    fn receives_data_units_in_chunks() {
        for chunk in [1, 2, 64] {
            let mut stream = [0u8; 64];
            let length = stream_of(&[&FIRST_DATA_UNIT, &SECOND_DATA_UNIT], &mut stream);
            let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &stream[..length], chunk, fail_at: None, read: 0 });
            let mut buffer = [0u8; 8];

            assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&FIRST_DATA_UNIT[..]));
            assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&SECOND_DATA_UNIT[..]));
            assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::EndOfStream));
            assert_eq!(stream_receive.reader().read, length);
            assert_eq!(stream_receive.reader_mut().stream.len(), 0);
        }
    }

    #[test]
    fn discards_data_unit_too_long() {
        let mut stream = [0u8; 64];
        let length = stream_of(&[&LONG_DATA_UNIT, &SECOND_DATA_UNIT], &mut stream);
        let mut stream_receive = stream_receive::<4>(ChunkedReader { stream: &stream[..length], chunk: 2, fail_at: None, read: 0 });
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::DataUnitTooLong));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&SECOND_DATA_UNIT[..]));
    }

    #[test]
    fn keeps_data_unit_for_buffer_too_short() {
        let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &FIRST_DATA_UNIT, chunk: 64, fail_at: None, read: 0 });
        let mut short_buffer = [0u8; 2];
        let mut buffer = [0u8; 3];

        assert_eq!(block_on(stream_receive.receive(&mut short_buffer)), Err(StreamReceiveError::BufferTooShort));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&FIRST_DATA_UNIT[..]));
    }

    #[test]
    fn returns_read_error_and_resumes() {
        let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &FIRST_DATA_UNIT, chunk: 1, fail_at: Some(2), read: 0 });
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::ReadError(ErrorKind::Other)));

        stream_receive.reader_mut().fail_at = None;

        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&FIRST_DATA_UNIT[..]));
    }

    #[test]
    fn returns_end_of_stream_mid_data_unit() {
        let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &FIRST_DATA_UNIT[..2], chunk: 64, fail_at: None, read: 0 });
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::EndOfStream));
    }

    #[test]
    fn returns_framing_error_and_resumes() {
        let mut stream = [0u8; 64];
        let length = stream_of(&[&[FRAMING_ERROR_PREFIX], &SECOND_DATA_UNIT], &mut stream);
        let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &stream[..length], chunk: 64, fail_at: None, read: 0 });
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::FramingError(TestFramingError)));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&SECOND_DATA_UNIT[..]));
    }

    #[test]
    fn rejects_inconsistent_data_unit_length() {
        let mut stream = [0u8; 64];
        let length = stream_of(&[&[INCONSISTENT_PREFIX], &SECOND_DATA_UNIT], &mut stream);
        let mut stream_receive = stream_receive::<8>(ChunkedReader { stream: &stream[..length], chunk: 64, fail_at: None, read: 0 });
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::InvalidDataUnitLength));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&SECOND_DATA_UNIT[..]));
    }

    #[test]
    fn receives_fixed_length_data_units() {
        let fixed_length_framing = match FixedLengthFraming::new(2) {
            Ok(fixed_length_framing) => fixed_length_framing,
            Err(error) => panic!("invalid length: {:?}", error),
        };

        let mut stream_receive = match StreamReceive::<_, _, 2>::new(&[1u8, 2, 3, 4, 5][..], fixed_length_framing) {
            Ok(stream_receive) => stream_receive,
            Err(error) => panic!("invalid length: {:?}", error),
        };

        let mut buffer = [0u8; 2];

        assert_eq!(stream_receive.framing(), &fixed_length_framing);
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[1, 2][..]));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[3, 4][..]));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)), Err(StreamReceiveError::EndOfStream));
    }
}
