pub use crate::agency_defined_time_code::agency_defined_time_code::AgencyDefinedTimeCode;
pub use crate::ccsds_calendar_segmented_time_code::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCode;
pub use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCode;
pub use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
pub use crate::time_code_field::TimeCodeError;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

/// CCSDS 301.0-B-4 - 3 Time Code Formats
pub enum TimeCode<'a> {
    CcsdsUnsegmentedTimeCode(CcsdsUnsegmentedTimeCode<'a>),
    CcsdsDaySegmentedTimeCode(CcsdsDaySegmentedTimeCode<'a>),
    CcsdsCalendarSegmentedTimeCode(CcsdsCalendarSegmentedTimeCode<'a>),
    AgencyDefinedTimeCode(AgencyDefinedTimeCode<'a>),
}

impl<'a> TimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodeError> {
        if buffer.is_empty() {
            return Err(TimeCodeError::InvalidLength);
        }

        match time_code_preamble_field_octet(buffer, 0).time_code_identification() {
            TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch | TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch => {
                match CcsdsUnsegmentedTimeCode::new(buffer) {
                    Ok(ccsds_unsegmented_time_code) => Ok(TimeCode::CcsdsUnsegmentedTimeCode(ccsds_unsegmented_time_code)),
                    Err(ccsds_unsegmented_time_code_error) => Err(TimeCodeError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
                }
            },
            TimeCodeIdentification::CcsdsDaySegmentedTimeCode => {
                match CcsdsDaySegmentedTimeCode::new(buffer) {
                    Ok(ccsds_day_segmented_time_code) => Ok(TimeCode::CcsdsDaySegmentedTimeCode(ccsds_day_segmented_time_code)),
                    Err(ccsds_day_segmented_time_code_error) => Err(TimeCodeError::CcsdsDaySegmentedTimeCodeError(ccsds_day_segmented_time_code_error)),
                }
            },
            TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode => {
                match CcsdsCalendarSegmentedTimeCode::new(buffer) {
                    Ok(ccsds_calendar_segmented_time_code) => Ok(TimeCode::CcsdsCalendarSegmentedTimeCode(ccsds_calendar_segmented_time_code)),
                    Err(ccsds_calendar_segmented_time_code_error) => Err(TimeCodeError::CcsdsCalendarSegmentedTimeCodeError(ccsds_calendar_segmented_time_code_error)),
                }
            },
            TimeCodeIdentification::AgencyDefinedTimeCode => {
                match AgencyDefinedTimeCode::new(buffer) {
                    Ok(agency_defined_time_code) => Ok(TimeCode::AgencyDefinedTimeCode(agency_defined_time_code)),
                    Err(agency_defined_time_code_error) => Err(TimeCodeError::AgencyDefinedTimeCodeError(agency_defined_time_code_error)),
                }
            },
            TimeCodeIdentification::Reserved(_) => Err(TimeCodeError::InvalidTimeCodeIdentification),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::time_code_field::TimeCodeError;
    use crate::time_code_field::time_code::TimeCode;

    #[test]
    fn identifies_each_time_code() {
        assert!(matches!(TimeCode::new(&[0b0001_0000, 0x01]), Ok(TimeCode::CcsdsUnsegmentedTimeCode(_))));
        assert!(matches!(TimeCode::new(&[0b0010_0000, 0x01]), Ok(TimeCode::CcsdsUnsegmentedTimeCode(_))));
        assert!(matches!(TimeCode::new(&[0b0100_0000, 0, 0, 0, 0, 0, 0]), Ok(TimeCode::CcsdsDaySegmentedTimeCode(_))));
        assert!(matches!(TimeCode::new(&[0b0101_0000, 0x20, 0x24, 0x01, 0x01, 0, 0, 0]), Ok(TimeCode::CcsdsCalendarSegmentedTimeCode(_))));
        assert!(matches!(TimeCode::new(&[0b0110_0000, 0xFF]), Ok(TimeCode::AgencyDefinedTimeCode(_))));
    }

    #[test]
    fn rejects_reserved_time_code_identifications() {
        assert_eq!(TimeCode::new(&[]).err(), Some(TimeCodeError::InvalidLength));

        for time_code_identification in [0b000u8, 0b011, 0b111] {
            assert_eq!(TimeCode::new(&[time_code_identification << 4, 0]).err(), Some(TimeCodeError::InvalidTimeCodeIdentification));
        }
    }
}
