pub use crate::protocol_data_unit::frame_security_report::FrameSecurityReportError;

use crate::protocol_data_unit::frame_security_report::CONTROL_WORD_TYPE_FRAME_SECURITY_REPORT;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_VERSION_NUMBER_VERSION_1;

/// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
pub struct FrameSecurityReportMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FrameSecurityReportMut<'a> {
    /// CCSDS 355.1-B-1 - 4.2.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FrameSecurityReportError> {
        if buffer.len() != FRAME_SECURITY_REPORT_LENGTH {
            return Err(FrameSecurityReportError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn validate(&self) -> Result<(), FrameSecurityReportError> {
        if self.control_word_type() != CONTROL_WORD_TYPE_FRAME_SECURITY_REPORT {
            return Err(FrameSecurityReportError::InvalidControlWordType);
        }

        if self.frame_security_report_version_number() != FRAME_SECURITY_REPORT_VERSION_NUMBER_VERSION_1 {
            return Err(FrameSecurityReportError::InvalidFrameSecurityReportVersionNumber);
        }

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 4.2.2.2 Control Word Type
    pub fn control_word_type(&self) -> u8 {
        let mut control_word_type = 0u8;

        control_word_type |= (self.buffer[0] & 0b1000_0000) >> 7;

        control_word_type
    }

    /// CCSDS 355.1-B-1 - 4.2.2.3 FSR Version Number
    pub fn frame_security_report_version_number(&self) -> u8 {
        let mut frame_security_report_version_number = 0u8;

        frame_security_report_version_number |= (self.buffer[0] & 0b0111_0000) >> 4;

        frame_security_report_version_number
    }

    /// CCSDS 355.1-B-1 - 4.2.2.4 Alarm Field
    pub fn alarm_flag(&self) -> bool {
        let mut alarm_flag = 0u8;

        alarm_flag |= self.buffer[0] & 0b0000_1000;

        alarm_flag != 0
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.2 Bad Sequence Number Flag
    pub fn bad_sequence_number_flag(&self) -> bool {
        let mut bad_sequence_number_flag = 0u8;

        bad_sequence_number_flag |= self.buffer[0] & 0b0000_0100;

        bad_sequence_number_flag != 0
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.3 Bad MAC Flag
    pub fn bad_message_authentication_code_flag(&self) -> bool {
        let mut bad_message_authentication_code_flag = 0u8;

        bad_message_authentication_code_flag |= self.buffer[0] & 0b0000_0010;

        bad_message_authentication_code_flag != 0
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.4 Bad SA Flag
    pub fn bad_security_association_flag(&self) -> bool {
        let mut bad_security_association_flag = 0u8;

        bad_security_association_flag |= self.buffer[0] & 0b0000_0001;

        bad_security_association_flag != 0
    }

    /// CCSDS 355.1-B-1 - 4.2.2.6 Last SPI used
    pub fn last_security_parameter_index_used(&self) -> u16 {
        let mut last_security_parameter_index_used = 0u16;

        last_security_parameter_index_used |= u16::from(self.buffer[1]) << 8;
        last_security_parameter_index_used |= u16::from(self.buffer[2]);

        last_security_parameter_index_used
    }

    /// CCSDS 355.1-B-1 - 4.2.2.6.2 Sequence Number Value (LSB)
    pub fn sequence_number_value(&self) -> u8 {
        let mut sequence_number_value = 0u8;

        sequence_number_value |= self.buffer[3];

        sequence_number_value
    }

    /// CCSDS 355.1-B-1 - 4.2.2.2 Control Word Type
    pub fn set_control_word_type(&mut self, control_word_type: u8) -> Result<(), FrameSecurityReportError> {
        if control_word_type != CONTROL_WORD_TYPE_FRAME_SECURITY_REPORT {
            return Err(FrameSecurityReportError::InvalidControlWordType);
        }

        self.buffer[0] = (self.buffer[0] & 0b0111_1111) | (control_word_type << 7);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 4.2.2.3 FSR Version Number
    pub fn set_frame_security_report_version_number(&mut self, frame_security_report_version_number: u8) -> Result<(), FrameSecurityReportError> {
        if frame_security_report_version_number != FRAME_SECURITY_REPORT_VERSION_NUMBER_VERSION_1 {
            return Err(FrameSecurityReportError::InvalidFrameSecurityReportVersionNumber);
        }

        self.buffer[0] = (self.buffer[0] & 0b1000_1111) | (frame_security_report_version_number << 4);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 4.2.2.4 Alarm Field
    pub fn set_alarm_flag(&mut self, alarm_flag: bool) {
        self.buffer[0] = (self.buffer[0] & 0b1111_0111) | (u8::from(alarm_flag) << 3);
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.2 Bad Sequence Number Flag
    pub fn set_bad_sequence_number_flag(&mut self, bad_sequence_number_flag: bool) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1011) | (u8::from(bad_sequence_number_flag) << 2);
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.3 Bad MAC Flag
    pub fn set_bad_message_authentication_code_flag(&mut self, bad_message_authentication_code_flag: bool) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1101) | (u8::from(bad_message_authentication_code_flag) << 1);
    }

    /// CCSDS 355.1-B-1 - 4.2.2.5.4 Bad SA Flag
    pub fn set_bad_security_association_flag(&mut self, bad_security_association_flag: bool) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(bad_security_association_flag);
    }

    /// CCSDS 355.1-B-1 - 4.2.2.6 Last SPI used
    pub fn set_last_security_parameter_index_used(&mut self, last_security_parameter_index_used: u16) {
        let last_security_parameter_index_used_start = 1usize;
        let last_security_parameter_index_used_end = last_security_parameter_index_used_start + 2;

        self.buffer[last_security_parameter_index_used_start..last_security_parameter_index_used_end].copy_from_slice(&last_security_parameter_index_used.to_be_bytes());
    }

    /// CCSDS 355.1-B-1 - 4.2.2.6.2 Sequence Number Value (LSB)
    pub fn set_sequence_number_value(&mut self, sequence_number_value: u8) {
        self.buffer[3] = sequence_number_value;
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
    use crate::protocol_data_unit::frame_security_report::FrameSecurityReportError;
    use crate::protocol_data_unit::frame_security_report::frame_security_report_mut::FrameSecurityReportMut;

    #[test]
    fn writes_each_field() {
        let mut buffer = [0u8; 4];

        match FrameSecurityReportMut::new(&mut buffer) {
            Ok(mut frame_security_report) => {
                assert_eq!(frame_security_report.validate(), Err(FrameSecurityReportError::InvalidControlWordType));
                assert_eq!(frame_security_report.set_control_word_type(1), Ok(()));
                assert_eq!(frame_security_report.validate(), Err(FrameSecurityReportError::InvalidFrameSecurityReportVersionNumber));
                assert_eq!(frame_security_report.set_frame_security_report_version_number(0b100), Ok(()));
                assert_eq!(frame_security_report.validate(), Ok(()));
                frame_security_report.set_alarm_flag(true);
                frame_security_report.set_bad_sequence_number_flag(true);
                frame_security_report.set_bad_message_authentication_code_flag(true);
                frame_security_report.set_bad_security_association_flag(true);
                frame_security_report.set_bad_message_authentication_code_flag(false);
                frame_security_report.set_last_security_parameter_index_used(0xABCD);
                frame_security_report.set_sequence_number_value(0xEF);
                assert!(frame_security_report.alarm_flag());
                assert!(frame_security_report.bad_sequence_number_flag());
                assert!(!frame_security_report.bad_message_authentication_code_flag());
                assert!(frame_security_report.bad_security_association_flag());
                assert_eq!(frame_security_report.last_security_parameter_index_used(), 0xABCD);
                assert_eq!(frame_security_report.sequence_number_value(), 0xEF);
            },
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        }

        assert_eq!(buffer, [0b1100_1101, 0xAB, 0xCD, 0xEF]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 4];

        match FrameSecurityReportMut::new(&mut buffer) {
            Ok(mut frame_security_report) => {
                assert_eq!(frame_security_report.set_control_word_type(0), Err(FrameSecurityReportError::InvalidControlWordType));
                assert_eq!(frame_security_report.set_frame_security_report_version_number(0b000), Err(FrameSecurityReportError::InvalidFrameSecurityReportVersionNumber));
            },
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        }

        assert_eq!(FrameSecurityReportMut::new(&mut [0u8; 3]).err(), Some(FrameSecurityReportError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; FRAME_SECURITY_REPORT_LENGTH];

        let mut frame_security_report = match FrameSecurityReportMut::new(&mut buffer) {
            Ok(frame_security_report) => frame_security_report,
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        };

        assert_eq!(frame_security_report.buffer(), &[0u8; FRAME_SECURITY_REPORT_LENGTH]);

        frame_security_report.buffer_mut().fill(0xFF);

        assert_eq!(frame_security_report.buffer(), &[0xFF; FRAME_SECURITY_REPORT_LENGTH]);
        assert_eq!(buffer, [0xFF; FRAME_SECURITY_REPORT_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_frame_security_report_mut() {
        let mut buffer = [0u8; FRAME_SECURITY_REPORT_LENGTH];

        let octets = match FrameSecurityReportMut::new(&mut buffer) {
            Ok(frame_security_report) => frame_security_report.into_buffer_mut(),
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        };

        octets.copy_from_slice(&[0b1100_1101, 0xAB, 0xCD, 0xEF]);

        assert_eq!(buffer, [0b1100_1101, 0xAB, 0xCD, 0xEF]);
    }
}
