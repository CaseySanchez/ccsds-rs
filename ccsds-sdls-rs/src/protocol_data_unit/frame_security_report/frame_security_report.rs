pub use crate::protocol_data_unit::frame_security_report::FrameSecurityReportError;

use crate::protocol_data_unit::frame_security_report::CONTROL_WORD_TYPE_FRAME_SECURITY_REPORT;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_VERSION_NUMBER_VERSION_1;

/// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
pub struct FrameSecurityReport<'a> {
    buffer: &'a [u8],
}

impl<'a> FrameSecurityReport<'a> {
    /// CCSDS 355.1-B-1 - 4.2.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, FrameSecurityReportError> {
        if buffer.len() != FRAME_SECURITY_REPORT_LENGTH {
            return Err(FrameSecurityReportError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn buffer(&self) -> &'a [u8] {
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

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
    use crate::protocol_data_unit::frame_security_report::FrameSecurityReportError;
    use crate::protocol_data_unit::frame_security_report::frame_security_report::FrameSecurityReport;

    #[test]
    fn reads_each_field() {
        let buffer = [0b1100_1101, 0x12, 0x34, 0x56];

        match FrameSecurityReport::new(&buffer) {
            Ok(frame_security_report) => {
                assert_eq!(frame_security_report.validate(), Ok(()));
                assert_eq!(frame_security_report.control_word_type(), 1);
                assert_eq!(frame_security_report.frame_security_report_version_number(), 0b100);
                assert!(frame_security_report.alarm_flag());
                assert!(frame_security_report.bad_sequence_number_flag());
                assert!(!frame_security_report.bad_message_authentication_code_flag());
                assert!(frame_security_report.bad_security_association_flag());
                assert_eq!(frame_security_report.last_security_parameter_index_used(), 0x1234);
                assert_eq!(frame_security_report.sequence_number_value(), 0x56);
            },
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(FrameSecurityReport::new(&[0xC0, 0, 0]).err(), Some(FrameSecurityReportError::InvalidLength));
        assert_eq!(FrameSecurityReport::new(&[0xC0, 0, 0, 0, 0]).err(), Some(FrameSecurityReportError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_control_word_type_and_version_number() {
        let control_word_type_buffer = [0b0100_0000, 0, 0, 0];
        let version_number_buffer = [0b1010_0000, 0, 0, 0];

        match (FrameSecurityReport::new(&control_word_type_buffer), FrameSecurityReport::new(&version_number_buffer)) {
            (Ok(control_word_type), Ok(version_number)) => {
                assert_eq!(control_word_type.validate(), Err(FrameSecurityReportError::InvalidControlWordType));
                assert_eq!(version_number.validate(), Err(FrameSecurityReportError::InvalidFrameSecurityReportVersionNumber));
            },
            _ => panic!("invalid frame security report"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; FRAME_SECURITY_REPORT_LENGTH];

        let octets = match FrameSecurityReport::new(&buffer) {
            Ok(frame_security_report) => frame_security_report.buffer(),
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_frame_security_report() {
        let buffer = [0b1100_1101, 0x12, 0x34, 0x56];

        let octets = match FrameSecurityReport::new(&buffer) {
            Ok(frame_security_report) => frame_security_report.into_buffer(),
            Err(frame_security_report_error) => panic!("invalid frame security report: {:?}", frame_security_report_error),
        };

        assert_eq!(octets, &[0b1100_1101, 0x12, 0x34, 0x56]);
    }
}
