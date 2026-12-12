use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;

/// CCSDS 355.1-B-1 - 5.6.1.3.3 Dump Log Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DumpLogReply<'a> {
    pub security_event_messages: &'a [u8],
}

impl<'a> DumpLogReply<'a> {
    /// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
    pub fn decode(data_field: &'a [u8]) -> Self {
        Self { security_event_messages: data_field }
    }

    /// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(self.security_event_messages) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::monitoring_and_control_service::dump_log::DumpLogReply;

    #[test]
    fn encodes_and_decodes_dump_log_reply() {
        let mut data_field = [0u8; 3];

        assert_eq!(DumpLogReply { security_event_messages: &[1, 2, 3] }.encode(&mut data_field), Ok(3));
        assert_eq!(DumpLogReply::decode(&data_field).security_event_messages, &[1, 2, 3]);
        assert_eq!(DumpLogReply { security_event_messages: &[1, 2, 3] }.encode(&mut [0u8; 2]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
