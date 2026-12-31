pub use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::StoreAndForwardOverlayReportError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::STORE_AND_FORWARD_OVERLAY_REPORT_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::STORE_AND_FORWARD_OVERLAY_REPORT_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFields;

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
pub struct StoreAndForwardOverlayReport<'a> {
    buffer: &'a [u8],
}

impl<'a> StoreAndForwardOverlayReport<'a> {
    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn new(buffer: &'a [u8]) -> Result<Self, StoreAndForwardOverlayReportError> {
        if buffer.len() < STORE_AND_FORWARD_OVERLAY_REPORT_MINIMUM_LENGTH || buffer.len() > STORE_AND_FORWARD_OVERLAY_REPORT_MAXIMUM_LENGTH {
            return Err(StoreAndForwardOverlayReportError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn validate(&self) -> Result<(), StoreAndForwardOverlayReportError> {
        let mut store_and_forward_overlay_report_length = STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;

        match self.request_label() {
            Ok(request_label) => store_and_forward_overlay_report_length += request_label.buffer().len(),
            Err(store_and_forward_overlay_report_error) => return Err(store_and_forward_overlay_report_error),
        }

        match self.source_entity_identifier() {
            Ok(source_entity_identifier) if EntityIdentifier::new(source_entity_identifier.value()).is_ok() => store_and_forward_overlay_report_length += source_entity_identifier.buffer().len(),
            Ok(_) => return Err(StoreAndForwardOverlayReportError::InvalidLength),
            Err(store_and_forward_overlay_report_error) => return Err(store_and_forward_overlay_report_error),
        }

        match self.destination_entity_identifier() {
            Ok(destination_entity_identifier) if EntityIdentifier::new(destination_entity_identifier.value()).is_ok() => store_and_forward_overlay_report_length += destination_entity_identifier.buffer().len(),
            Ok(_) => return Err(StoreAndForwardOverlayReportError::InvalidLength),
            Err(store_and_forward_overlay_report_error) => return Err(store_and_forward_overlay_report_error),
        }

        match self.reporting_entity_identifier() {
            Ok(reporting_entity_identifier) if EntityIdentifier::new(reporting_entity_identifier.value()).is_ok() => store_and_forward_overlay_report_length += reporting_entity_identifier.buffer().len(),
            Ok(_) => return Err(StoreAndForwardOverlayReportError::InvalidLength),
            Err(store_and_forward_overlay_report_error) => return Err(store_and_forward_overlay_report_error),
        }

        if store_and_forward_overlay_report_length != self.buffer.len() {
            return Err(StoreAndForwardOverlayReportError::LengthMismatch);
        }

        match self.fixed_fields() {
            Ok(fixed_fields) => match fixed_fields.validate() {
                Ok(()) => Ok(()),
                Err(fixed_fields_error) => Err(StoreAndForwardOverlayReportError::StoreAndForwardOverlayReportFixedFieldsError(fixed_fields_error)),
            },
            Err(store_and_forward_overlay_report_error) => Err(store_and_forward_overlay_report_error),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn request_label(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let request_label_buffer = match self.buffer.get(request_label_start..request_label_end) {
            Some(request_label_buffer) => request_label_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(request_label_buffer) {
            Ok(request_label) => Ok(request_label),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn source_entity_identifier(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn destination_entity_identifier(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn reporting_entity_identifier(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let reporting_entity_identifier_start = destination_entity_identifier_end;
        let reporting_entity_identifier_end = match self.buffer.get(reporting_entity_identifier_start) {
            Some(reporting_entity_identifier_length) => reporting_entity_identifier_start + 1 + usize::from(*reporting_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let reporting_entity_identifier_buffer = match self.buffer.get(reporting_entity_identifier_start..reporting_entity_identifier_end) {
            Some(reporting_entity_identifier_buffer) => reporting_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(reporting_entity_identifier_buffer) {
            Ok(reporting_entity_identifier) => Ok(reporting_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn fixed_fields(&self) -> Result<StoreAndForwardOverlayReportFixedFields<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let reporting_entity_identifier_start = destination_entity_identifier_end;
        let reporting_entity_identifier_end = match self.buffer.get(reporting_entity_identifier_start) {
            Some(reporting_entity_identifier_length) => reporting_entity_identifier_start + 1 + usize::from(*reporting_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let fixed_fields_start = reporting_entity_identifier_end;
        let fixed_fields_end = fixed_fields_start + STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;

        let fixed_fields_buffer = match self.buffer.get(fixed_fields_start..fixed_fields_end) {
            Some(fixed_fields_buffer) => fixed_fields_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match StoreAndForwardOverlayReportFixedFields::new(fixed_fields_buffer) {
            Ok(fixed_fields) => Ok(fixed_fields),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_request_label(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let request_label_buffer = match self.buffer.get(request_label_start..request_label_end) {
            Some(request_label_buffer) => request_label_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(request_label_buffer) {
            Ok(request_label) => Ok(request_label),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_source_entity_identifier(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_destination_entity_identifier(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_reporting_entity_identifier(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let reporting_entity_identifier_start = destination_entity_identifier_end;
        let reporting_entity_identifier_end = match self.buffer.get(reporting_entity_identifier_start) {
            Some(reporting_entity_identifier_length) => reporting_entity_identifier_start + 1 + usize::from(*reporting_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        let reporting_entity_identifier_buffer = match self.buffer.get(reporting_entity_identifier_start..reporting_entity_identifier_end) {
            Some(reporting_entity_identifier_buffer) => reporting_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match LengthValueObject::new(reporting_entity_identifier_buffer) {
            Ok(reporting_entity_identifier) => Ok(reporting_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_fixed_fields(self) -> Result<StoreAndForwardOverlayReportFixedFields<'a>, StoreAndForwardOverlayReportError> {
        let request_label_start = 0;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let reporting_entity_identifier_start = destination_entity_identifier_end;
        let reporting_entity_identifier_end = match self.buffer.get(reporting_entity_identifier_start) {
            Some(reporting_entity_identifier_length) => reporting_entity_identifier_start + 1 + usize::from(*reporting_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };
        let fixed_fields_start = reporting_entity_identifier_end;
        let fixed_fields_end = fixed_fields_start + STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;

        let fixed_fields_buffer = match self.buffer.get(fixed_fields_start..fixed_fields_end) {
            Some(fixed_fields_buffer) => fixed_fields_buffer,
            None => return Err(StoreAndForwardOverlayReportError::InvalidLength),
        };

        match StoreAndForwardOverlayReportFixedFields::new(fixed_fields_buffer) {
            Ok(fixed_fields) => Ok(fixed_fields),
            Err(_) => Err(StoreAndForwardOverlayReportError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::StoreAndForwardOverlayReportError;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::store_and_forward_overlay_report::StoreAndForwardOverlayReport;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFieldsError;

    const OCTETS: [u8; 12] = [0x01, 0x78, 0x01, 0x01, 0x01, 0x09, 0x01, 0x04, 0x00, 0x02, 0x03, 0x00];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let store_and_forward_overlay_report = StoreAndForwardOverlayReport::new(&buffer).unwrap();

        assert_eq!(store_and_forward_overlay_report.buffer(), &OCTETS);
        assert_eq!(store_and_forward_overlay_report.request_label().unwrap().value(), b"x");
        assert_eq!(store_and_forward_overlay_report.source_entity_identifier().unwrap().value(), &[1]);
        assert_eq!(store_and_forward_overlay_report.destination_entity_identifier().unwrap().value(), &[9]);
        assert_eq!(store_and_forward_overlay_report.reporting_entity_identifier().unwrap().value(), &[4]);
        assert_eq!(store_and_forward_overlay_report.fixed_fields().unwrap().prior_waypoints_count_of_request(), 2);
        assert_eq!(store_and_forward_overlay_report.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], StoreAndForwardOverlayReportError); 4] = [
            (&[0, 0, 1, 9, 1, 4, 0, 0, 3, 0], StoreAndForwardOverlayReportError::InvalidLength),
            (&[0, 1, 1, 1, 9, 1, 4, 0, 0, 3], StoreAndForwardOverlayReportError::LengthMismatch),
            (&[0, 1, 1, 1, 9, 1, 4, 0, 0, 3, 0, 0], StoreAndForwardOverlayReportError::LengthMismatch),
            (&[0, 1, 1, 1, 9, 1, 4, 0, 0, 0, 0], StoreAndForwardOverlayReportError::StoreAndForwardOverlayReportFixedFieldsError(StoreAndForwardOverlayReportFixedFieldsError::InvalidReportCode)),
        ];

        for (buffer, expected) in cases {
            assert_eq!(StoreAndForwardOverlayReport::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(StoreAndForwardOverlayReport::new(&[0u8; 0]).err(), Some(StoreAndForwardOverlayReportError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayReport::new(&[0u8; 7]).err(), Some(StoreAndForwardOverlayReportError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayReport::new(&[0u8; 251]).err(), Some(StoreAndForwardOverlayReportError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let request_label = StoreAndForwardOverlayReport::new(&buffer).unwrap().into_request_label().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(request_label.buffer(), StoreAndForwardOverlayReport::new(&expected_buffer).unwrap().request_label().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let source_entity_identifier = StoreAndForwardOverlayReport::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), StoreAndForwardOverlayReport::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_entity_identifier = StoreAndForwardOverlayReport::new(&buffer).unwrap().into_destination_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_entity_identifier.buffer(), StoreAndForwardOverlayReport::new(&expected_buffer).unwrap().destination_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let reporting_entity_identifier = StoreAndForwardOverlayReport::new(&buffer).unwrap().into_reporting_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(reporting_entity_identifier.buffer(), StoreAndForwardOverlayReport::new(&expected_buffer).unwrap().reporting_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let fixed_fields = StoreAndForwardOverlayReport::new(&buffer).unwrap().into_fixed_fields().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(fixed_fields.buffer(), StoreAndForwardOverlayReport::new(&expected_buffer).unwrap().fixed_fields().unwrap().buffer());
        }
    }
}
