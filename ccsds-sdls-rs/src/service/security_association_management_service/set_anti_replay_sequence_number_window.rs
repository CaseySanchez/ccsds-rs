use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.9.2 Set Anti-Replay Sequence Number Window PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetAntiReplaySequenceNumberWindow<'a> {
    pub security_parameter_index: u16,
    pub anti_replay_sequence_number_window: &'a [u8],
}

impl<'a> SetAntiReplaySequenceNumberWindow<'a> {
    /// CCSDS 355.1-B-1 - 5.5.1.9.2 Set Anti-Replay Sequence Number Window PDU
    pub fn decode(data_field: &'a [u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let anti_replay_sequence_number_window = data_field_reader.take_remaining();

        if anti_replay_sequence_number_window.is_empty() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        Ok(Self { security_parameter_index, anti_replay_sequence_number_window })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.9.2 Set Anti-Replay Sequence Number Window PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(self.anti_replay_sequence_number_window) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::set_anti_replay_sequence_number_window::SetAntiReplaySequenceNumberWindow;

    #[test]
    fn encodes_and_decodes_set_anti_replay_sequence_number_window() {
        let mut data_field = [0u8; 6];
        let value = SetAntiReplaySequenceNumberWindow { security_parameter_index: 7, anti_replay_sequence_number_window: &[0, 0, 1, 0] };

        assert_eq!(value.encode(&mut data_field), Ok(6));
        assert_eq!(data_field, [0, 7, 0, 0, 1, 0]);
        assert_eq!(SetAntiReplaySequenceNumberWindow::decode(&data_field), Ok(value));
        assert_eq!(SetAntiReplaySequenceNumberWindow::decode(&[0, 7]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(value.encode(&mut [0u8; 5]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
