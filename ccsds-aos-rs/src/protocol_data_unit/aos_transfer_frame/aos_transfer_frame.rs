use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
pub use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone::TransferFrameInsertZone;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

/// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
pub struct AosTransferFrame<'a> {
    buffer: &'a [u8],
    transfer_frame_primary_header_length: usize,
    transfer_frame_insert_zone_length: Option<usize>,
    transfer_frame_data_field_length: usize,
    operational_control_field_length: Option<usize>,
    frame_error_control_field_length: Option<usize>,
}

impl<'a> AosTransferFrame<'a> {
    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn new(buffer: &'a [u8], presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_operational_control_field: bool, presence_of_frame_error_control: bool) -> Result<Self, AosTransferFrameError> {
        let transfer_frame_primary_header_length = if presence_of_frame_header_error_control { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH } else { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH };
        let transfer_frame_insert_zone_length = insert_zone_length;
        let operational_control_field_length = if presence_of_operational_control_field { Some(OPERATIONAL_CONTROL_FIELD_LENGTH) } else { None };
        let frame_error_control_field_length = if presence_of_frame_error_control { Some(FRAME_ERROR_CONTROL_FIELD_LENGTH) } else { None };

        if let Some(transfer_frame_insert_zone_length) = transfer_frame_insert_zone_length
            && !(TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM..=buffer.len()).contains(&transfer_frame_insert_zone_length)
        {
            return Err(AosTransferFrameError::InvalidLength);
        }

        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length.unwrap_or(0) + operational_control_field_length.unwrap_or(0) + frame_error_control_field_length.unwrap_or(0);

        if overhead_length > buffer.len() {
            return Err(AosTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        Ok(Self { buffer, transfer_frame_primary_header_length, transfer_frame_insert_zone_length, transfer_frame_data_field_length, operational_control_field_length, frame_error_control_field_length })
    }

    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn validate(&self) -> Result<(), AosTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header().validate() {
            return Err(AosTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn transfer_frame_insert_zone(&self) -> Option<TransferFrameInsertZone<'a>> {
        let transfer_frame_insert_zone_length = match self.transfer_frame_insert_zone_length {
            Some(transfer_frame_insert_zone_length) => transfer_frame_insert_zone_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + transfer_frame_insert_zone_length;

        match TransferFrameInsertZone::new(&self.buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end]) {
            Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
    }

    /// CCSDS 732.0-B-5 - 4.1.5 Operational Control Field
    pub fn operational_control_field(&self) -> Option<OperationalControlField<'a>> {
        let operational_control_field_length = match self.operational_control_field_length {
            Some(operational_control_field_length) => operational_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;

        match OperationalControlField::new(&self.buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> Option<FrameErrorControlField<'a>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + self.operational_control_field_length.unwrap_or(0);
        let frame_error_control_field_start = operational_control_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        match FrameErrorControlField::new(&self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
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

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn into_transfer_frame_primary_header(self) -> TransferFramePrimaryHeader<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn into_transfer_frame_insert_zone(self) -> Option<TransferFrameInsertZone<'a>> {
        let transfer_frame_insert_zone_length = match self.transfer_frame_insert_zone_length {
            Some(transfer_frame_insert_zone_length) => transfer_frame_insert_zone_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + transfer_frame_insert_zone_length;

        match TransferFrameInsertZone::new(&self.buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end]) {
            Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field(self) -> TransferFrameDataField<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
    }

    /// CCSDS 732.0-B-5 - 4.1.5 Operational Control Field
    pub fn into_operational_control_field(self) -> Option<OperationalControlField<'a>> {
        let operational_control_field_length = match self.operational_control_field_length {
            Some(operational_control_field_length) => operational_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;

        match OperationalControlField::new(&self.buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn into_frame_error_control_field(self) -> Option<FrameErrorControlField<'a>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + self.operational_control_field_length.unwrap_or(0);
        let frame_error_control_field_start = operational_control_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        match FrameErrorControlField::new(&self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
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

        assert_eq!(aos_transfer_frame.transfer_frame_primary_header().virtual_channel_identifier(), 1);

        match aos_transfer_frame.transfer_frame_primary_header().frame_header_error_control() {
            Some(frame_header_error_control) => assert_eq!(frame_header_error_control.frame_header_error_control(), 0x1234),
            None => panic!("missing frame header error control"),
        }

        match aos_transfer_frame.transfer_frame_insert_zone() {
            Some(transfer_frame_insert_zone) => assert_eq!(transfer_frame_insert_zone.buffer(), &[0xEE]),
            None => panic!("missing transfer frame insert zone"),
        }

        assert_eq!(aos_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA, 0xBB]);

        match aos_transfer_frame.operational_control_field() {
            Some(operational_control_field) => assert_eq!(operational_control_field.type_flag(), TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match aos_transfer_frame.frame_error_control_field() {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x5678),
            None => panic!("missing frame error control field"),
        }
    }

    #[test]
    fn views_fields_without_optional_fields() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA];

        match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => {
                assert!(aos_transfer_frame.transfer_frame_primary_header().frame_header_error_control().is_none());
                assert!(aos_transfer_frame.transfer_frame_insert_zone().is_none());
                assert_eq!(aos_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA]);
                assert!(aos_transfer_frame.operational_control_field().is_none());
                assert!(aos_transfer_frame.frame_error_control_field().is_none());
            },
            Err(_) => panic!("invalid aos transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(AosTransferFrame::new(&[0u8; 5], false, None, false, false), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 7], true, None, false, false), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 13], false, Some(2), true, true), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrame::new(&[0u8; 6], false, Some(0), false, false), Err(AosTransferFrameError::InvalidLength)));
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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 17];

        let octets = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.buffer(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_aos_transfer_frame() {
        let buffer = [0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x12, 0x34, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x56, 0x78];

        let transfer_frame_primary_header = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_transfer_frame_primary_header(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        assert_eq!(transfer_frame_primary_header.buffer(), &[0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x12, 0x34]);

        let transfer_frame_insert_zone = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_transfer_frame_insert_zone(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        match transfer_frame_insert_zone {
            Some(transfer_frame_insert_zone) => assert_eq!(transfer_frame_insert_zone.buffer(), &[0xEE]),
            None => panic!("missing transfer frame insert zone"),
        }

        let transfer_frame_data_field = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_transfer_frame_data_field(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        assert_eq!(transfer_frame_data_field.buffer(), &[0xAA, 0xBB]);

        let operational_control_field = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_operational_control_field(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        match operational_control_field {
            Some(operational_control_field) => assert_eq!(operational_control_field.buffer(), &[0x80, 0x00, 0x00, 0x00]),
            None => panic!("missing operational control field"),
        }

        let frame_error_control_field = match AosTransferFrame::new(&buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_frame_error_control_field(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        match frame_error_control_field {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.buffer(), &[0x56, 0x78]),
            None => panic!("missing frame error control field"),
        }

        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA];

        let transfer_frame_insert_zone = match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_transfer_frame_insert_zone(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        let operational_control_field = match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_operational_control_field(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        let frame_error_control_field = match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => aos_transfer_frame.into_frame_error_control_field(),
            Err(aos_transfer_frame_error) => panic!("invalid aos transfer frame: {:?}", aos_transfer_frame_error),
        };

        assert!(transfer_frame_insert_zone.is_none());
        assert!(operational_control_field.is_none());
        assert!(frame_error_control_field.is_none());
    }
}
