pub use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::StoreAndForwardOverlayRequestError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::STORE_AND_FORWARD_OVERLAY_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::STORE_AND_FORWARD_OVERLAY_REQUEST_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;

/// CCSDS 727.0-B-5 - B2.4.2 SFO Request
pub struct StoreAndForwardOverlayRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> StoreAndForwardOverlayRequest<'a> {
    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, StoreAndForwardOverlayRequestError> {
        if buffer.len() < STORE_AND_FORWARD_OVERLAY_REQUEST_MINIMUM_LENGTH || buffer.len() > STORE_AND_FORWARD_OVERLAY_REQUEST_MAXIMUM_LENGTH {
            return Err(StoreAndForwardOverlayRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn validate(&self) -> Result<(), StoreAndForwardOverlayRequestError> {
        if self.spare() != 0 {
            return Err(StoreAndForwardOverlayRequestError::InvalidSpare);
        }

        let mut store_and_forward_overlay_request_length = 2;

        match self.request_label() {
            Ok(request_label) => store_and_forward_overlay_request_length += request_label.buffer().len(),
            Err(store_and_forward_overlay_request_error) => return Err(store_and_forward_overlay_request_error),
        }

        match self.source_entity_identifier() {
            Ok(source_entity_identifier) if EntityIdentifier::new(source_entity_identifier.value()).is_ok() => store_and_forward_overlay_request_length += source_entity_identifier.buffer().len(),
            Ok(_) => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
            Err(store_and_forward_overlay_request_error) => return Err(store_and_forward_overlay_request_error),
        }

        match self.destination_entity_identifier() {
            Ok(destination_entity_identifier) if EntityIdentifier::new(destination_entity_identifier.value()).is_ok() => store_and_forward_overlay_request_length += destination_entity_identifier.buffer().len(),
            Ok(_) => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
            Err(store_and_forward_overlay_request_error) => return Err(store_and_forward_overlay_request_error),
        }

        match self.source_file_name() {
            Ok(source_file_name) => store_and_forward_overlay_request_length += source_file_name.buffer().len(),
            Err(store_and_forward_overlay_request_error) => return Err(store_and_forward_overlay_request_error),
        }

        match self.destination_file_name() {
            Ok(destination_file_name) => store_and_forward_overlay_request_length += destination_file_name.buffer().len(),
            Err(store_and_forward_overlay_request_error) => return Err(store_and_forward_overlay_request_error),
        }

        if store_and_forward_overlay_request_length != self.buffer.len() {
            return Err(StoreAndForwardOverlayRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn trace_control_flag(&self) -> TraceControlFlag {
        let mut trace_control_flag = 0u8;

        trace_control_flag |= (self.buffer[0] & 0b1100_0000) >> 6;

        match TraceControlFlag::try_from(trace_control_flag) {
            Ok(trace_control_flag) => trace_control_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn transmission_mode(&self) -> TransmissionMode {
        let mut transmission_mode = 0u8;

        transmission_mode |= (self.buffer[0] & 0b0010_0000) >> 5;

        match TransmissionMode::try_from(transmission_mode) {
            Ok(transmission_mode) => transmission_mode,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn segmentation_control(&self) -> SegmentationControl {
        let mut segmentation_control = 0u8;

        segmentation_control |= (self.buffer[0] & 0b0001_0000) >> 4;

        match SegmentationControl::try_from(segmentation_control) {
            Ok(segmentation_control) => segmentation_control,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn closure_request(&self) -> ClosureRequested {
        let mut closure_request = 0u8;

        closure_request |= (self.buffer[0] & 0b0000_1000) >> 3;

        match ClosureRequested::try_from(closure_request) {
            Ok(closure_request) => closure_request,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= self.buffer[0] & 0b0000_0111;

        spare
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn prior_waypoints_count(&self) -> u8 {
        let mut prior_waypoints_count = 0u8;

        prior_waypoints_count |= self.buffer[1];

        prior_waypoints_count
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn request_label(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let request_label_buffer = match self.buffer.get(request_label_start..request_label_end) {
            Some(request_label_buffer) => request_label_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(request_label_buffer) {
            Ok(request_label) => Ok(request_label),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn source_entity_identifier(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn destination_entity_identifier(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn source_file_name(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn destination_file_name(&self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn into_request_label(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let request_label_buffer = match self.buffer.get(request_label_start..request_label_end) {
            Some(request_label_buffer) => request_label_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(request_label_buffer) {
            Ok(request_label) => Ok(request_label),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn into_source_entity_identifier(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn into_destination_entity_identifier(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn into_source_file_name(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn into_destination_file_name(self) -> Result<LengthValueObject<'a>, StoreAndForwardOverlayRequestError> {
        let request_label_start = 2;
        let request_label_end = match self.buffer.get(request_label_start) {
            Some(request_label_length) => request_label_start + 1 + usize::from(*request_label_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_entity_identifier_start = request_label_end;
        let source_entity_identifier_end = match self.buffer.get(source_entity_identifier_start) {
            Some(source_entity_identifier_length) => source_entity_identifier_start + 1 + usize::from(*source_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_entity_identifier_start = source_entity_identifier_end;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(StoreAndForwardOverlayRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(StoreAndForwardOverlayRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::StoreAndForwardOverlayRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::store_and_forward_overlay_request::StoreAndForwardOverlayRequest;

    const OCTETS: [u8; 13] = [0xF8, 0x04, 0x01, 0x78, 0x01, 0x01, 0x01, 0x09, 0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let store_and_forward_overlay_request = StoreAndForwardOverlayRequest::new(&buffer).unwrap();

        assert_eq!(store_and_forward_overlay_request.buffer(), &OCTETS);
        assert_eq!(store_and_forward_overlay_request.trace_control_flag(), TraceControlFlag::TraceInBothDirections);
        assert_eq!(store_and_forward_overlay_request.transmission_mode(), TransmissionMode::Unacknowledged);
        assert_eq!(store_and_forward_overlay_request.segmentation_control(), SegmentationControl::RecordBoundariesPreserved);
        assert_eq!(store_and_forward_overlay_request.closure_request(), ClosureRequested::Requested);
        assert_eq!(store_and_forward_overlay_request.spare(), 0);
        assert_eq!(store_and_forward_overlay_request.prior_waypoints_count(), 4);
        assert_eq!(store_and_forward_overlay_request.request_label().unwrap().value(), b"x");
        assert_eq!(store_and_forward_overlay_request.source_entity_identifier().unwrap().value(), &[1]);
        assert_eq!(store_and_forward_overlay_request.destination_entity_identifier().unwrap().value(), &[9]);
        assert_eq!(store_and_forward_overlay_request.source_file_name().unwrap().value(), b"a");
        assert_eq!(store_and_forward_overlay_request.destination_file_name().unwrap().value(), b"bc");
        assert_eq!(store_and_forward_overlay_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], StoreAndForwardOverlayRequestError); 4] = [
            (&[1, 0, 0, 1, 1, 1, 9, 0, 0], StoreAndForwardOverlayRequestError::InvalidSpare),
            (&[0, 0, 0, 0, 1, 9, 0, 0], StoreAndForwardOverlayRequestError::InvalidLength),
            (&[0, 0, 0, 1, 1, 1, 9, 0, 1], StoreAndForwardOverlayRequestError::InvalidLength),
            (&[0, 0, 0, 1, 1, 1, 9, 0, 0, 0], StoreAndForwardOverlayRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(StoreAndForwardOverlayRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(StoreAndForwardOverlayRequest::new(&[0u8; 0]).err(), Some(StoreAndForwardOverlayRequestError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayRequest::new(&[0u8; 6]).err(), Some(StoreAndForwardOverlayRequestError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayRequest::new(&[0u8; 251]).err(), Some(StoreAndForwardOverlayRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let request_label = StoreAndForwardOverlayRequest::new(&buffer).unwrap().into_request_label().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(request_label.buffer(), StoreAndForwardOverlayRequest::new(&expected_buffer).unwrap().request_label().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let source_entity_identifier = StoreAndForwardOverlayRequest::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), StoreAndForwardOverlayRequest::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_entity_identifier = StoreAndForwardOverlayRequest::new(&buffer).unwrap().into_destination_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_entity_identifier.buffer(), StoreAndForwardOverlayRequest::new(&expected_buffer).unwrap().destination_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let source_file_name = StoreAndForwardOverlayRequest::new(&buffer).unwrap().into_source_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_file_name.buffer(), StoreAndForwardOverlayRequest::new(&expected_buffer).unwrap().source_file_name().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_file_name = StoreAndForwardOverlayRequest::new(&buffer).unwrap().into_destination_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_file_name.buffer(), StoreAndForwardOverlayRequest::new(&expected_buffer).unwrap().destination_file_name().unwrap().buffer());
        }
    }
}
