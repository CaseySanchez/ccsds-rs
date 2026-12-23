use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;

pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OperationalControlFieldError;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::Type2Report;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::TypeFlag;

/// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
pub struct OperationalControlFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OperationalControlFieldMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, OperationalControlFieldError> {
        if buffer.len() != OPERATIONAL_CONTROL_FIELD_LENGTH {
            return Err(OperationalControlFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
    pub fn set_type_flag(&mut self, type_flag: TypeFlag) {
        let type_flag = u8::from(type_flag);

        self.buffer[0] &= !0b1000_0000;
        self.buffer[0] |= type_flag << 7;
    }

    /// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
    pub fn set_type_2_report(&mut self, type_2_report: Type2Report) -> Result<(), OperationalControlFieldError> {
        if self.type_flag() != TypeFlag::Type2Report {
            return Err(OperationalControlFieldError::NotType2Report);
        }

        let type_2_report = u8::from(type_2_report);

        self.buffer[0] &= !0b0100_0000;
        self.buffer[0] |= type_2_report << 6;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OperationalControlFieldError;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::Type2Report;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::TypeFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 4];

        let mut operational_control_field = match OperationalControlFieldMut::new(&mut buffer) {
            Ok(operational_control_field) => operational_control_field,
            Err(_) => panic!("invalid operational control field"),
        };

        assert_eq!(operational_control_field.set_type_2_report(Type2Report::FrameSecurityReport), Err(OperationalControlFieldError::NotType2Report));
        operational_control_field.set_type_flag(TypeFlag::Type2Report);
        assert_eq!(operational_control_field.set_type_2_report(Type2Report::FrameSecurityReport), Ok(()));
        assert_eq!(operational_control_field.type_flag(), TypeFlag::Type2Report);
        assert_eq!(operational_control_field.type_2_report(), Some(Type2Report::FrameSecurityReport));
        assert_eq!(buffer, [0xC0, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(OperationalControlFieldMut::new(&mut [0u8; 3]), Err(OperationalControlFieldError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; OPERATIONAL_CONTROL_FIELD_LENGTH];

        let mut operational_control_field = match OperationalControlFieldMut::new(&mut buffer) {
            Ok(operational_control_field) => operational_control_field,
            Err(operational_control_field_error) => panic!("invalid operational control field: {:?}", operational_control_field_error),
        };

        assert_eq!(operational_control_field.buffer(), &[0u8; OPERATIONAL_CONTROL_FIELD_LENGTH]);

        operational_control_field.buffer_mut().fill(0xFF);

        assert_eq!(operational_control_field.buffer(), &[0xFF; OPERATIONAL_CONTROL_FIELD_LENGTH]);
        assert_eq!(buffer, [0xFF; OPERATIONAL_CONTROL_FIELD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_operational_control_field_mut() {
        let mut buffer = [0u8; OPERATIONAL_CONTROL_FIELD_LENGTH];

        let octets = match OperationalControlFieldMut::new(&mut buffer) {
            Ok(operational_control_field) => operational_control_field.into_buffer_mut(),
            Err(operational_control_field_error) => panic!("invalid operational control field: {:?}", operational_control_field_error),
        };

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; OPERATIONAL_CONTROL_FIELD_LENGTH]);
    }
}
