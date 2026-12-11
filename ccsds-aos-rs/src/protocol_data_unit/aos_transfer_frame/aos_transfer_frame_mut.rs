use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
pub use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
pub use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone_mut::TransferFrameInsertZoneMut;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

/// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
pub struct AosTransferFrameMut<'a> {
    pub transfer_frame_primary_header: TransferFramePrimaryHeaderMut<'a>,
    pub transfer_frame_insert_zone: Option<TransferFrameInsertZoneMut<'a>>,
    pub transfer_frame_data_field: TransferFrameDataFieldMut<'a>,
    pub operational_control_field: Option<OperationalControlFieldMut<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlFieldMut<'a>>,
}

impl<'a> AosTransferFrameMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn new(buffer: &'a mut [u8], presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_operational_control_field: bool, presence_of_frame_error_control: bool) -> Result<Self, AosTransferFrameError> {
        let transfer_frame_primary_header_length = if presence_of_frame_header_error_control { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH } else { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH };
        let transfer_frame_insert_zone_length = insert_zone_length.unwrap_or(0);
        let operational_control_field_length = if presence_of_operational_control_field { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let frame_error_control_field_length = if presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };
        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length > buffer.len() {
            return Err(AosTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        let (transfer_frame_primary_header, remainder) = match buffer.split_at_mut_checked(transfer_frame_primary_header_length) {
            Some(buffers) => buffers,
            None => return Err(AosTransferFrameError::InvalidLength),
        };

        let (transfer_frame_insert_zone, remainder) = match remainder.split_at_mut_checked(transfer_frame_insert_zone_length) {
            Some(buffers) => buffers,
            None => return Err(AosTransferFrameError::InvalidLength),
        };

        let (transfer_frame_data_field, remainder) = match remainder.split_at_mut_checked(transfer_frame_data_field_length) {
            Some(buffers) => buffers,
            None => return Err(AosTransferFrameError::InvalidLength),
        };

        let (operational_control_field, frame_error_control_field) = match remainder.split_at_mut_checked(operational_control_field_length) {
            Some(buffers) => buffers,
            None => return Err(AosTransferFrameError::InvalidLength),
        };

        let transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(AosTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_insert_zone = if insert_zone_length.is_some() {
            match TransferFrameInsertZoneMut::new(transfer_frame_insert_zone) {
                Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
                Err(transfer_frame_insert_zone_error) => return Err(AosTransferFrameError::TransferFrameInsertZoneError(transfer_frame_insert_zone_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = TransferFrameDataFieldMut::new(transfer_frame_data_field);

        let operational_control_field = if presence_of_operational_control_field {
            match OperationalControlFieldMut::new(operational_control_field) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(AosTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control {
            match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(AosTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { transfer_frame_primary_header, transfer_frame_insert_zone, transfer_frame_data_field, operational_control_field, frame_error_control_field })
    }

    /// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
    pub fn validate(&self) -> Result<(), AosTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(AosTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame_mut::AosTransferFrameMut;
    use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::TypeFlag;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 17];

        let mut aos_transfer_frame = match AosTransferFrameMut::new(&mut buffer, true, Some(1), true, true) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(_) => panic!("invalid aos transfer frame"),
        };

        assert_eq!(aos_transfer_frame.transfer_frame_primary_header.set_transfer_frame_version_number(0b01), Ok(()));
        assert_eq!(aos_transfer_frame.transfer_frame_primary_header.set_virtual_channel_identifier(1), Ok(()));

        match &mut aos_transfer_frame.transfer_frame_insert_zone {
            Some(transfer_frame_insert_zone) => transfer_frame_insert_zone.buffer.copy_from_slice(&[0xEE]),
            None => panic!("missing transfer frame insert zone"),
        }

        aos_transfer_frame.transfer_frame_data_field.buffer.copy_from_slice(&[0xAA, 0xBB]);

        match &mut aos_transfer_frame.operational_control_field {
            Some(operational_control_field) => operational_control_field.set_type_flag(TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match &mut aos_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0x1234),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(aos_transfer_frame.validate(), Ok(()));
        assert_eq!(buffer, [0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x12, 0x34]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(AosTransferFrameMut::new(&mut [0u8; 5], false, None, false, false), Err(AosTransferFrameError::InvalidLength)));
        assert!(matches!(AosTransferFrameMut::new(&mut [0u8; 13], false, Some(2), true, true), Err(AosTransferFrameError::InvalidLength)));
    }
}
