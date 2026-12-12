use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;

/// CCSDS 355.1-B-1 - 5.6.1.2.3 Log Status Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogStatusReply {
    pub number_of_events: u64,
    pub remaining_space: u64,
}

impl LogStatusReply {
    /// CCSDS 355.1-B-1 - 5.6.1.2.3.2 Log Status Reply PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let number_of_events = match data_field_reader.take_unsigned(managed_parameters.number_of_events_length) {
            Ok(number_of_events) => number_of_events,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let remaining_space = match data_field_reader.take_unsigned(managed_parameters.remaining_space_length) {
            Ok(remaining_space) => remaining_space,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self { number_of_events, remaining_space })
    }

    /// CCSDS 355.1-B-1 - 5.6.1.2.3.2 Log Status Reply PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(self.number_of_events, managed_parameters.number_of_events_length) {
            return Err(extended_procedures_data_field_error);
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(self.remaining_space, managed_parameters.remaining_space_length) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::monitoring_and_control_service::log_status::LogStatusReply;

    #[test]
    fn encodes_and_decodes_reply() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 6];
        let reply = LogStatusReply { number_of_events: 3, remaining_space: 0x0102_0304 };

        assert_eq!(reply.encode(&managed_parameters, &mut data_field), Ok(6));
        assert_eq!(data_field, [0, 3, 1, 2, 3, 4]);
        assert_eq!(LogStatusReply::decode(&data_field, &managed_parameters), Ok(reply));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let managed_parameters = managed_parameters();

        assert_eq!(LogStatusReply::decode(&[0, 3, 1, 2, 3], &managed_parameters), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(LogStatusReply::decode(&[0, 3, 1, 2, 3, 4, 5], &managed_parameters), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(LogStatusReply { number_of_events: 0x1_0000, remaining_space: 0 }.encode(&managed_parameters, &mut [0u8; 6]), Err(ExtendedProceduresDataFieldError::InvalidValue));
    }
}
