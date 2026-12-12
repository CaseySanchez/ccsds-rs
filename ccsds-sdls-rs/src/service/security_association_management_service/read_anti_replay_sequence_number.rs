use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.11.2 Read Anti-Replay Sequence Number Command PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadAntiReplaySequenceNumber {
    pub security_parameter_index: u16,
}

impl ReadAntiReplaySequenceNumber {
    /// CCSDS 355.1-B-1 - 5.5.1.11.2 Read Anti-Replay Sequence Number Command PDU
    pub fn decode(data_field: &[u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self { security_parameter_index })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.11.2 Read Anti-Replay Sequence Number Command PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

/// CCSDS 355.1-B-1 - 5.5.1.11.3 Read Anti-Replay Sequence Number Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadAntiReplaySequenceNumberReply<'a> {
    pub security_parameter_index: u16,
    pub anti_replay_sequence_number: &'a [u8],
}

impl<'a> ReadAntiReplaySequenceNumberReply<'a> {
    /// CCSDS 355.1-B-1 - 5.5.1.11.3 Read Anti-Replay Sequence Number Reply PDU
    pub fn decode(data_field: &'a [u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let anti_replay_sequence_number = data_field_reader.take_remaining();

        if anti_replay_sequence_number.is_empty() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        Ok(Self { security_parameter_index, anti_replay_sequence_number })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.11.3 Read Anti-Replay Sequence Number Reply PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(self.anti_replay_sequence_number) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumber;
    use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumberReply;

    #[test]
    fn encodes_and_decodes_read_anti_replay_sequence_number() {
        let mut data_field = [0u8; 2];

        assert_eq!(ReadAntiReplaySequenceNumber { security_parameter_index: 0x0102 }.encode(&mut data_field), Ok(2));
        assert_eq!(data_field, [0x01, 0x02]);
        assert_eq!(ReadAntiReplaySequenceNumber::decode(&data_field), Ok(ReadAntiReplaySequenceNumber { security_parameter_index: 0x0102 }));
        assert_eq!(ReadAntiReplaySequenceNumber::decode(&[0x01]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(ReadAntiReplaySequenceNumber::decode(&[0x01, 0x02, 0x03]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(ReadAntiReplaySequenceNumber { security_parameter_index: 1 }.encode(&mut [0u8; 1]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }

    #[test]
    fn encodes_and_decodes_read_anti_replay_sequence_number_reply() {
        let mut data_field = [0u8; 6];
        let value = ReadAntiReplaySequenceNumberReply { security_parameter_index: 7, anti_replay_sequence_number: &[0, 0, 1, 0] };

        assert_eq!(value.encode(&mut data_field), Ok(6));
        assert_eq!(data_field, [0, 7, 0, 0, 1, 0]);
        assert_eq!(ReadAntiReplaySequenceNumberReply::decode(&data_field), Ok(value));
        assert_eq!(ReadAntiReplaySequenceNumberReply::decode(&[0, 7]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(value.encode(&mut [0u8; 5]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
