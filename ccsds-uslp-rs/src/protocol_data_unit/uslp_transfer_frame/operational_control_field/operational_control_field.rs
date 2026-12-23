use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;

pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OperationalControlFieldError;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::Type2Report;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::TypeFlag;

/// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
pub struct OperationalControlField<'a> {
    buffer: &'a [u8],
}

impl<'a> OperationalControlField<'a> {
    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, OperationalControlFieldError> {
        if buffer.len() != OPERATIONAL_CONTROL_FIELD_LENGTH {
            return Err(OperationalControlFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
    pub fn type_flag(&self) -> TypeFlag {
        let mut type_flag = 0u8;

        type_flag |= (self.buffer[0] & 0b1000_0000) >> 7;

        match TypeFlag::try_from(type_flag) {
            Ok(type_flag) => type_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
    pub fn type_2_report(&self) -> Option<Type2Report> {
        if self.type_flag() != TypeFlag::Type2Report {
            return None;
        }

        let mut type_2_report = 0u8;

        type_2_report |= (self.buffer[0] & 0b0100_0000) >> 6;

        match Type2Report::try_from(type_2_report) {
            Ok(type_2_report) => Some(type_2_report),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OperationalControlFieldError;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::Type2Report;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::TypeFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;

    #[test]
    fn decodes_fields() {
        let cases = [([0x01, 0x00, 0x00, 0x00], TypeFlag::Type1Report, None), ([0x80, 0x00, 0x00, 0x00], TypeFlag::Type2Report, Some(Type2Report::ProjectSpecific)), ([0xC0, 0x00, 0x00, 0x00], TypeFlag::Type2Report, Some(Type2Report::FrameSecurityReport))];

        for (buffer, type_flag, type_2_report) in cases {
            match OperationalControlField::new(&buffer) {
                Ok(operational_control_field) => {
                    assert_eq!(operational_control_field.type_flag(), type_flag);
                    assert_eq!(operational_control_field.type_2_report(), type_2_report);
                },
                Err(_) => panic!("invalid operational control field"),
            }
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(OperationalControlField::new(&[0u8; 3]), Err(OperationalControlFieldError::InvalidLength)));
        assert!(matches!(OperationalControlField::new(&[0u8; 5]), Err(OperationalControlFieldError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; OPERATIONAL_CONTROL_FIELD_LENGTH];

        let octets = match OperationalControlField::new(&buffer) {
            Ok(operational_control_field) => operational_control_field.buffer(),
            Err(operational_control_field_error) => panic!("invalid operational control field: {:?}", operational_control_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_operational_control_field() {
        let buffer = [0xFFu8; OPERATIONAL_CONTROL_FIELD_LENGTH];

        let octets = match OperationalControlField::new(&buffer) {
            Ok(operational_control_field) => operational_control_field.into_buffer(),
            Err(operational_control_field_error) => panic!("invalid operational control field: {:?}", operational_control_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
