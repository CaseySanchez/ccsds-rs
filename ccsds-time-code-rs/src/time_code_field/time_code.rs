pub use crate::agency_defined_time_code::agency_defined_time_code::AgencyDefinedTimeCode;
pub use crate::ccsds_calendar_segmented_time_code::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCode;
pub use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCode;
pub use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
pub use crate::time_code_field::TimeCodeError;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;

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

        let mut time_code_identification = 0u8;

        time_code_identification |= (buffer[0] & 0b01110000) >> 4;

        match TimeCodeIdentification::from(time_code_identification) {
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

    /// CCSDS 301.0-B-4 - 3 Time Code Formats
    pub fn validate(&self) -> Result<(), TimeCodeError> {
        match self {
            TimeCode::CcsdsUnsegmentedTimeCode(ccsds_unsegmented_time_code) => {
                if let Err(ccsds_unsegmented_time_code_error) = ccsds_unsegmented_time_code.validate() {
                    return Err(TimeCodeError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error));
                }
            },
            TimeCode::CcsdsDaySegmentedTimeCode(ccsds_day_segmented_time_code) => {
                if let Err(ccsds_day_segmented_time_code_error) = ccsds_day_segmented_time_code.validate() {
                    return Err(TimeCodeError::CcsdsDaySegmentedTimeCodeError(ccsds_day_segmented_time_code_error));
                }
            },
            TimeCode::CcsdsCalendarSegmentedTimeCode(ccsds_calendar_segmented_time_code) => {
                if let Err(ccsds_calendar_segmented_time_code_error) = ccsds_calendar_segmented_time_code.validate() {
                    return Err(TimeCodeError::CcsdsCalendarSegmentedTimeCodeError(ccsds_calendar_segmented_time_code_error));
                }
            },
            TimeCode::AgencyDefinedTimeCode(agency_defined_time_code) => {
                if let Err(agency_defined_time_code_error) = agency_defined_time_code.validate() {
                    return Err(TimeCodeError::AgencyDefinedTimeCodeError(agency_defined_time_code_error));
                }
            },
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
    use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError as DaySegmentedTimeCodePreambleFieldError;
    use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError as UnsegmentedTimeCodePreambleFieldError;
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

    #[test]
    fn validates_each_time_code() {
        let cases: [(&[u8], Result<(), TimeCodeError>); 9] = [
            (&[0b0001_0000, 0x01], Ok(())),
            (&[0b0100_0000, 0, 0, 0, 0, 0, 0], Ok(())),
            (&[0b0101_0000, 0x20, 0x24, 0x01, 0x01, 0, 0, 0], Ok(())),
            (&[0b0110_0000, 0xFF], Ok(())),
            (&[0b1001_0000, 0x80, 0x01], Err(TimeCodeError::CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(UnsegmentedTimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension)))),
            (&[0b1100_0000, 0, 0, 0, 0, 0, 0], Err(TimeCodeError::CcsdsDaySegmentedTimeCodeError(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(DaySegmentedTimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension)))),
            (&[0b0101_0000, 0x00, 0x00, 0x01, 0x01, 0, 0, 0], Err(TimeCodeError::CcsdsCalendarSegmentedTimeCodeError(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidYear)))),
            (&[0b0110_0001, 0xFF], Err(TimeCodeError::AgencyDefinedTimeCodeError(AgencyDefinedTimeCodeError::InvalidLength))),
            (&[0b0010_0000, 0x01], Ok(())),
        ];

        for (buffer, expected) in cases {
            match TimeCode::new(buffer) {
                Ok(time_code) => assert_eq!(time_code.validate(), expected),
                Err(time_code_error) => panic!("invalid time code: {:?}", time_code_error),
            }
        }
    }
}
