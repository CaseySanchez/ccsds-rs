use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;

pub use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
pub use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone::TransferFrameInsertZone;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

/// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
pub struct AosTransferFrame<'a> {
    pub buffer: &'a [u8],
    pub transfer_frame_primary_header: TransferFramePrimaryHeader<'a>,
    pub transfer_frame_insert_zone: Option<TransferFrameInsertZone<'a>>,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
    pub operational_control_field: Option<OperationalControlField<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlField<'a>>,
}

impl<'a> AosTransferFrame<'a> {
    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn new(buffer: &'a [u8], presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_operational_control_field: bool, presence_of_frame_error_control: bool) -> Result<Self, AosTransferFrameError> {
        let transfer_frame_primary_header_length = if presence_of_frame_header_error_control { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH } else { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH };
        let transfer_frame_insert_zone_length = insert_zone_length.unwrap_or(0);
        let operational_control_field_length = if presence_of_operational_control_field { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let frame_error_control_field_length = if presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };
        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length > buffer.len() {
            return Err(AosTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + transfer_frame_insert_zone_length;
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;
        let frame_error_control_field_start = operational_control_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        let transfer_frame_primary_header = &buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end];
        let transfer_frame_insert_zone = &buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end];
        let transfer_frame_data_field = &buffer[transfer_frame_data_field_start..transfer_frame_data_field_end];
        let operational_control_field = &buffer[operational_control_field_start..operational_control_field_end];
        let frame_error_control_field = &buffer[frame_error_control_field_start..frame_error_control_field_end];

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(AosTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_insert_zone = if insert_zone_length.is_some() {
            match TransferFrameInsertZone::new(transfer_frame_insert_zone) {
                Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
                Err(transfer_frame_insert_zone_error) => return Err(AosTransferFrameError::TransferFrameInsertZoneError(transfer_frame_insert_zone_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = TransferFrameDataField::new(transfer_frame_data_field);

        let operational_control_field = if presence_of_operational_control_field {
            match OperationalControlField::new(operational_control_field) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(AosTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control {
            match FrameErrorControlField::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(AosTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { buffer, transfer_frame_primary_header, transfer_frame_insert_zone, transfer_frame_data_field, operational_control_field, frame_error_control_field })
    }

    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn validate(&self) -> Result<(), AosTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(AosTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.6.3 Frame Error Control Field Decoding Procedure
    pub fn frame_error_control_field_decoding_procedure(&self) -> u16 {
        let mut shift_register = PRESETTING_POLYNOMIAL;

        for octet in self.buffer {
            shift_register ^= (*octet as u16) << 8;

            for _ in 0..8 {
                if shift_register & 0x8000 != 0 {
                    shift_register = (shift_register << 1) ^ GENERATING_POLYNOMIAL;
                } else {
                    shift_register <<= 1;
                }
            }
        }

        shift_register
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
    use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::TypeFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

    #[test]
    fn views_fields() {
        let buffer = [0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x12, 0x34, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x56, 0x78];

        let aos_transfer_frame = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(_) => panic!("invalid aos transfer frame"),
        };

        assert_eq!(aos_transfer_frame.transfer_frame_primary_header.virtual_channel_identifier(), 1);

        match aos_transfer_frame.transfer_frame_primary_header.frame_header_error_control() {
            Some(frame_header_error_control) => assert_eq!(frame_header_error_control.frame_header_error_control(), 0x1234),
            None => panic!("missing frame header error control"),
        }

        match aos_transfer_frame.transfer_frame_insert_zone {
            Some(transfer_frame_insert_zone) => assert_eq!(transfer_frame_insert_zone.buffer, &[0xEE]),
            None => panic!("missing transfer frame insert zone"),
        }

        assert_eq!(aos_transfer_frame.transfer_frame_data_field.buffer, &[0xAA, 0xBB]);

        match aos_transfer_frame.operational_control_field {
            Some(operational_control_field) => assert_eq!(operational_control_field.type_flag(), TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match aos_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x5678),
            None => panic!("missing frame error control field"),
        }
    }

    #[test]
    fn views_fields_without_optional_fields() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA];

        match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => {
                assert!(aos_transfer_frame.transfer_frame_primary_header.frame_header_error_control().is_none());
                assert!(aos_transfer_frame.transfer_frame_insert_zone.is_none());
                assert_eq!(aos_transfer_frame.transfer_frame_data_field.buffer, &[0xAA]);
                assert!(aos_transfer_frame.operational_control_field.is_none());
                assert!(aos_transfer_frame.frame_error_control_field.is_none());
            },
            Err(_) => panic!("invalid aos transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(AosTransferFrame::new(&[0u8; 5], false, None, false, false), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 7], true, None, false, false), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 13], false, Some(2), true, true), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 6], false, Some(0), false, false), Err(AosTransferFrameError::TransferFrameInsertZoneError(_))));
    }

    #[test]
    fn validates_fields() {
        for (buffer, expected) in [([0x40u8, 0, 0, 0, 0, 0, 0xAA], Ok(())), ([0x00, 0, 0, 0, 0, 0, 0xAA], Err(AosTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber)))] {
            match AosTransferFrame::new(&buffer, false, None, false, false) {
                Ok(aos_transfer_frame) => assert_eq!(aos_transfer_frame.validate(), expected),
                Err(_) => panic!("invalid aos transfer frame"),
            }
        }
    }

    #[test]
    fn decodes_frame_error_control_field() {
        let buffer = [0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x29, 0xB1];

        match AosTransferFrame::new(&buffer, false, None, false, true) {
            Ok(aos_transfer_frame) => assert_eq!(aos_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(_) => panic!("invalid aos transfer frame"),
        }
    }
}
