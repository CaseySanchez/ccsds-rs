use crate::protocol_data_unit::uslp_transfer_frame::TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;

pub use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
pub use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone::TransferFrameInsertZone;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

/// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
pub struct UslpTransferFrame<'a> {
    pub buffer: &'a [u8],
    pub transfer_frame_primary_header: TransferFramePrimaryHeader<'a>,
    pub transfer_frame_insert_zone: Option<TransferFrameInsertZone<'a>>,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
    pub operational_control_field: Option<OperationalControlField<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlField<'a>>,
}

impl<'a> UslpTransferFrame<'a> {
    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn new(buffer: &'a [u8], insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, UslpTransferFrameError> {
        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let mut virtual_channel_frame_count_length = 0u8;
        let mut operational_control_field_flag = 0u8;

        virtual_channel_frame_count_length |= buffer[6] & 0b0000_0111;
        operational_control_field_flag |= buffer[6] & 0b0000_1000;

        let transfer_frame_primary_header_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_frame_count_length);
        let transfer_frame_insert_zone_length = insert_zone_length.unwrap_or(0);
        let operational_control_field_length = if operational_control_field_flag != 0 { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let frame_error_control_field_length = if presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };
        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length >= buffer.len() {
            return Err(UslpTransferFrameError::InvalidLength);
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
            Err(transfer_frame_primary_header_error) => return Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_insert_zone = if insert_zone_length.is_some() {
            match TransferFrameInsertZone::new(transfer_frame_insert_zone) {
                Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
                Err(transfer_frame_insert_zone_error) => return Err(UslpTransferFrameError::TransferFrameInsertZoneError(transfer_frame_insert_zone_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = match TransferFrameDataField::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(UslpTransferFrameError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let operational_control_field = if operational_control_field_length != 0 {
            match OperationalControlField::new(operational_control_field) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(UslpTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control {
            match FrameErrorControlField::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(UslpTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { buffer, transfer_frame_primary_header, transfer_frame_insert_zone, transfer_frame_data_field, operational_control_field, frame_error_control_field })
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn validate(&self) -> Result<(), UslpTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        let transfer_frame_length = self.transfer_frame_primary_header.buffer.len() + self.transfer_frame_insert_zone.as_ref().map_or(0, |transfer_frame_insert_zone| transfer_frame_insert_zone.buffer.len()) + self.transfer_frame_data_field.buffer.len() + self.operational_control_field.as_ref().map_or(0, |operational_control_field| operational_control_field.buffer.len()) + self.frame_error_control_field.as_ref().map_or(0, |frame_error_control_field| frame_error_control_field.buffer.len());

        if usize::from(self.transfer_frame_primary_header.frame_length()) + 1 != transfer_frame_length {
            return Err(UslpTransferFrameError::InvalidFrameLength);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - B1.2 CRC-16 FECF Decoding Procedure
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
    use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;

    const BUFFER: [u8; 18] = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00];

    #[test]
    fn views_fields() {
        let uslp_transfer_frame = match UslpTransferFrame::new(&BUFFER, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(uslp_transfer_frame.validate(), Ok(()));
        assert_eq!(uslp_transfer_frame.transfer_frame_primary_header.virtual_channel_identifier(), 1);
        assert_eq!(uslp_transfer_frame.transfer_frame_primary_header.virtual_channel_frame_count(), 5);
        assert_eq!(uslp_transfer_frame.transfer_frame_insert_zone.map(|transfer_frame_insert_zone| transfer_frame_insert_zone.buffer), Some(&[0xEE][..]));
        assert_eq!(uslp_transfer_frame.transfer_frame_data_field.transfer_frame_data_zone(), Ok(&[0xAA, 0xBB][..]));
        assert_eq!(uslp_transfer_frame.operational_control_field.map(|operational_control_field| operational_control_field.buffer), Some(&[0x01, 0x02, 0x03, 0x04][..]));
        assert_eq!(uslp_transfer_frame.frame_error_control_field.map(|frame_error_control_field| frame_error_control_field.buffer), Some(&[0x00, 0x00][..]));
    }

    #[test]
    fn rejects_invalid_frames() {
        assert!(matches!(UslpTransferFrame::new(&BUFFER[..6], None, false), Err(UslpTransferFrameError::InvalidLength)));
        assert!(matches!(UslpTransferFrame::new(&BUFFER[..14], Some(1), true), Err(UslpTransferFrameError::InvalidLength)));

        let mut buffer = BUFFER;

        buffer[5] = 0x10;

        match UslpTransferFrame::new(&buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => assert_eq!(uslp_transfer_frame.validate(), Err(UslpTransferFrameError::InvalidFrameLength)),
            Err(error) => panic!("{error:?}"),
        }

        buffer = BUFFER;
        buffer[6] = 0x49;

        match UslpTransferFrame::new(&buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => assert_eq!(uslp_transfer_frame.validate(), Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::ReservedFlagCombination))),
            Err(error) => panic!("{error:?}"),
        }
    }

    #[test]
    fn decodes_frame_error_control_field() {
        let mut buffer = BUFFER;

        buffer[16] = 0x08;
        buffer[17] = 0x66;

        match UslpTransferFrame::new(&buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => assert_eq!(uslp_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(error) => panic!("{error:?}"),
        }

        match UslpTransferFrame::new(&BUFFER, Some(1), true) {
            Ok(uslp_transfer_frame) => assert_ne!(uslp_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(error) => panic!("{error:?}"),
        }
    }
}
