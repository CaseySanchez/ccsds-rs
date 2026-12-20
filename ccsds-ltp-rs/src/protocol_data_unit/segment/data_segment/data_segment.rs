use crate::protocol_data_unit::segment::data_segment::CHECKPOINT_SERIAL_NUMBER_MINIMUM;
use crate::protocol_data_unit::segment::data_segment::DataSegmentError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.2.1 Data Segment (DS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataSegment<'a> {
    pub client_service_identifier: u64,
    pub offset: u64,
    pub checkpoint_serial_number: Option<u64>,
    pub report_serial_number: Option<u64>,
    pub client_service_data: &'a [u8],
}

impl<'a> DataSegment<'a> {
    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn new(client_service_identifier: u64, offset: u64, checkpoint_serial_number: Option<u64>, report_serial_number: Option<u64>, client_service_data: &'a [u8]) -> Self {
        Self {
            client_service_identifier,
            offset,
            checkpoint_serial_number,
            report_serial_number,
            client_service_data,
        }
    }

    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn decode(checkpoint: bool, buffer: &'a [u8]) -> Result<(Self, usize), DataSegmentError> {
        let client_service_identifier_start = 0;

        let (client_service_identifier, client_service_identifier_length) = match SelfDelimitingNumericValue::decode(&buffer[client_service_identifier_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let client_service_identifier_end = client_service_identifier_start + client_service_identifier_length;

        let offset_start = client_service_identifier_end;

        let (offset, offset_length) = match SelfDelimitingNumericValue::decode(&buffer[offset_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let offset_end = offset_start + offset_length;

        let length_start = offset_end;

        let (length, length_length) = match SelfDelimitingNumericValue::decode(&buffer[length_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let length_end = length_start + length_length;

        let mut checkpoint_serial_number = None;
        let mut report_serial_number = None;
        let mut client_service_data_start = length_end;

        if checkpoint {
            let checkpoint_serial_number_start = length_end;

            let (decoded_checkpoint_serial_number, checkpoint_serial_number_length) = match SelfDelimitingNumericValue::decode(&buffer[checkpoint_serial_number_start..]) {
                Ok(decoded) => decoded,
                Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
            };

            let checkpoint_serial_number_end = checkpoint_serial_number_start + checkpoint_serial_number_length;

            let report_serial_number_start = checkpoint_serial_number_end;

            let (decoded_report_serial_number, report_serial_number_length) = match SelfDelimitingNumericValue::decode(&buffer[report_serial_number_start..]) {
                Ok(decoded) => decoded,
                Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
            };

            let report_serial_number_end = report_serial_number_start + report_serial_number_length;

            checkpoint_serial_number = Some(decoded_checkpoint_serial_number.value);
            report_serial_number = Some(decoded_report_serial_number.value);
            client_service_data_start = report_serial_number_end;
        }

        let client_service_data_end = match usize::try_from(length.value) {
            Ok(client_service_data_length) => match client_service_data_start.checked_add(client_service_data_length) {
                Some(client_service_data_end) => client_service_data_end,
                None => return Err(DataSegmentError::InvalidLength),
            },
            Err(_) => return Err(DataSegmentError::InvalidLength),
        };

        if buffer.len() < client_service_data_end {
            return Err(DataSegmentError::InvalidLength);
        }

        Ok((
            Self {
                client_service_identifier: client_service_identifier.value,
                offset: offset.value,
                checkpoint_serial_number,
                report_serial_number,
                client_service_data: &buffer[client_service_data_start..client_service_data_end],
            },
            client_service_data_end,
        ))
    }

    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn length(&self) -> u64 {
        self.client_service_data.len() as u64
    }

    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn validate(&self) -> Result<(), DataSegmentError> {
        if let Some(checkpoint_serial_number) = self.checkpoint_serial_number
            && checkpoint_serial_number < CHECKPOINT_SERIAL_NUMBER_MINIMUM
        {
            return Err(DataSegmentError::InvalidCheckpointSerialNumber);
        }

        Ok(())
    }

    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn encoded_length(&self) -> usize {
        let mut encoded_length = SelfDelimitingNumericValue::new(self.client_service_identifier).encoded_length()
            + SelfDelimitingNumericValue::new(self.offset).encoded_length()
            + SelfDelimitingNumericValue::new(self.length()).encoded_length()
            + self.client_service_data.len();

        if let Some(checkpoint_serial_number) = self.checkpoint_serial_number {
            encoded_length += SelfDelimitingNumericValue::new(checkpoint_serial_number).encoded_length();
        }

        if let Some(report_serial_number) = self.report_serial_number {
            encoded_length += SelfDelimitingNumericValue::new(report_serial_number).encoded_length();
        }

        encoded_length
    }

    /// RFC 5326 - 3.2.1 Data Segment (DS)
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, DataSegmentError> {
        if self.checkpoint_serial_number.is_some() != self.report_serial_number.is_some() {
            return Err(DataSegmentError::InconsistentSerialNumbers);
        }

        if buffer.len() < self.encoded_length() {
            return Err(DataSegmentError::InvalidLength);
        }

        let mut position = 0;
        let fields = [Some(self.client_service_identifier), Some(self.offset), Some(self.length()), self.checkpoint_serial_number, self.report_serial_number];

        for field in fields.iter().flatten() {
            let field_start = position;

            match SelfDelimitingNumericValue::new(*field).encode(&mut buffer[field_start..]) {
                Ok(field_length) => position = field_start + field_length,
                Err(error) => return Err(DataSegmentError::SelfDelimitingNumericValueError(error)),
            }
        }

        let client_service_data_start = position;
        let client_service_data_end = client_service_data_start + self.client_service_data.len();

        buffer[client_service_data_start..client_service_data_end].copy_from_slice(self.client_service_data);

        Ok(client_service_data_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::data_segment::DataSegmentError;
    use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_data_segment() {
        let data_segment = DataSegment::new(1, 1000, None, None, &[0xAA, 0xBB]);
        let mut buffer = [0u8; 16];

        assert_eq!(data_segment.length(), 2);
        assert_eq!(data_segment.encode(&mut buffer), Ok(6));
        assert_eq!(&buffer[..6], &[0x01, 0x87, 0x68, 0x02, 0xAA, 0xBB]);
        assert_eq!(DataSegment::decode(false, &buffer), Ok((data_segment, 6)));
        assert_eq!(data_segment.validate(), Ok(()));
    }

    #[test]
    fn encodes_and_decodes_a_checkpoint() {
        let data_segment = DataSegment::new(1, 0, Some(5), Some(0), &[0xAA]);
        let mut buffer = [0u8; 16];

        assert_eq!(data_segment.encode(&mut buffer), Ok(6));
        assert_eq!(&buffer[..6], &[0x01, 0x00, 0x01, 0x05, 0x00, 0xAA]);
        assert_eq!(DataSegment::decode(true, &buffer[..6]), Ok((data_segment, 6)));
        assert_eq!(data_segment.validate(), Ok(()));
    }

    #[test]
    fn rejects_a_zero_checkpoint_serial_number() {
        assert_eq!(DataSegment::new(1, 0, Some(0), Some(0), &[]).validate(), Err(DataSegmentError::InvalidCheckpointSerialNumber));
    }

    #[test]
    fn rejects_inconsistent_serial_numbers() {
        let mut buffer = [0u8; 16];

        assert_eq!(DataSegment::new(1, 0, Some(1), None, &[]).encode(&mut buffer), Err(DataSegmentError::InconsistentSerialNumbers));
    }

    #[test]
    fn rejects_a_truncated_data_segment() {
        assert_eq!(DataSegment::decode(false, &[0x01, 0x00, 0x02, 0xAA]), Err(DataSegmentError::InvalidLength));
        assert_eq!(DataSegment::decode(true, &[0x01, 0x00, 0x00, 0x01]), Err(DataSegmentError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength)));
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 4];

        assert_eq!(DataSegment::new(1, 0, None, None, &[1, 2]).encode(&mut buffer), Err(DataSegmentError::InvalidLength));
    }
}
