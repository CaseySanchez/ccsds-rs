use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT;

pub use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
pub use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_mut::TransferFrameSecondaryHeaderMut;

/// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
pub struct TmTransferFrameMut<'a> {
    pub transfer_frame_primary_header: TransferFramePrimaryHeaderMut<'a>,
    pub transfer_frame_secondary_header: Option<TransferFrameSecondaryHeaderMut<'a>>,
    pub transfer_frame_data_field: TransferFrameDataFieldMut<'a>,
    pub operational_control_field: Option<OperationalControlFieldMut<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlFieldMut<'a>>,
}

impl<'a> TmTransferFrameMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn new(buffer: &'a mut [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TmTransferFrameError> {
        let frame_error_control_field_length = if presence_of_frame_error_control_field { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length {
            return Err(TmTransferFrameError::InvalidLength);
        }

        let mut transfer_frame_secondary_header_flag = 0u8;

        transfer_frame_secondary_header_flag |= (buffer[4] & 0b1000_0000) >> 7;

        let transfer_frame_secondary_header_length = if transfer_frame_secondary_header_flag == TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT {
            let mut transfer_frame_secondary_header_length = 0u8;

            match buffer.get(TRANSFER_FRAME_PRIMARY_HEADER_LENGTH) {
                Some(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_length |= transfer_frame_secondary_header_identification_field & 0b0011_1111,
                None => return Err(TmTransferFrameError::InvalidLength),
            }

            usize::from(transfer_frame_secondary_header_length) + 1
        } else {
            0
        };

        let mut operational_control_field_flag = 0u8;

        operational_control_field_flag |= buffer[1] & 0b0000_0001;

        let operational_control_field_length = if operational_control_field_flag == OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };

        if TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + transfer_frame_secondary_header_length + operational_control_field_length + frame_error_control_field_length > buffer.len() {
            return Err(TmTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - transfer_frame_secondary_header_length - operational_control_field_length - frame_error_control_field_length;

        let (transfer_frame_primary_header, remainder) = match buffer.split_at_mut_checked(TRANSFER_FRAME_PRIMARY_HEADER_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(TmTransferFrameError::InvalidLength),
        };

        let (transfer_frame_secondary_header, remainder) = match remainder.split_at_mut_checked(transfer_frame_secondary_header_length) {
            Some(buffers) => buffers,
            None => return Err(TmTransferFrameError::InvalidLength),
        };

        let (transfer_frame_data_field, remainder) = match remainder.split_at_mut_checked(transfer_frame_data_field_length) {
            Some(buffers) => buffers,
            None => return Err(TmTransferFrameError::InvalidLength),
        };

        let (operational_control_field, frame_error_control_field) = match remainder.split_at_mut_checked(operational_control_field_length) {
            Some(buffers) => buffers,
            None => return Err(TmTransferFrameError::InvalidLength),
        };

        let transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(TmTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_secondary_header = if transfer_frame_secondary_header_length > 0 {
            match TransferFrameSecondaryHeaderMut::new(transfer_frame_secondary_header) {
                Ok(transfer_frame_secondary_header) => Some(transfer_frame_secondary_header),
                Err(transfer_frame_secondary_header_error) => return Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = TransferFrameDataFieldMut::new(transfer_frame_data_field);

        let operational_control_field = if operational_control_field_length > 0 {
            match OperationalControlFieldMut::new(operational_control_field) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(TmTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control_field {
            match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(TmTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { transfer_frame_primary_header, transfer_frame_secondary_header, transfer_frame_data_field, operational_control_field, frame_error_control_field })
    }

    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn validate(&self) -> Result<(), TmTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(TmTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        if let Some(transfer_frame_secondary_header) = &self.transfer_frame_secondary_header
            && let Err(transfer_frame_secondary_header_error) = transfer_frame_secondary_header.validate()
        {
            return Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::TypeFlag;
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame_mut::TmTransferFrameMut;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0x00, 0x01, 0x00, 0x00, 0b1001_1000, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        let mut tm_transfer_frame = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(_) => panic!("invalid tm transfer frame"),
        };

        assert_eq!(tm_transfer_frame.transfer_frame_primary_header.set_virtual_channel_identifier(1), Ok(()));
        assert_eq!(tm_transfer_frame.transfer_frame_primary_header.transfer_frame_data_field_status().transfer_frame_secondary_header_flag(), TransferFrameSecondaryHeaderFlag::Present);
        assert_eq!(tm_transfer_frame.transfer_frame_primary_header.operational_control_field_flag(), OperationalControlFieldFlag::Present);

        match &mut tm_transfer_frame.transfer_frame_secondary_header {
            Some(transfer_frame_secondary_header) => transfer_frame_secondary_header.transfer_frame_secondary_header_data_field_mut().copy_from_slice(&[0xEE]),
            None => panic!("missing transfer frame secondary header"),
        }

        tm_transfer_frame.transfer_frame_data_field.buffer.copy_from_slice(&[0xAA, 0xBB]);

        match &mut tm_transfer_frame.operational_control_field {
            Some(operational_control_field) => operational_control_field.set_type_flag(TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match &mut tm_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0x1234),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(tm_transfer_frame.validate(), Ok(()));
        assert_eq!(buffer, [0x00, 0x03, 0x00, 0x00, 0b1001_1000, 0x00, 0x01, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x12, 0x34]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(TmTransferFrameMut::new(&mut [0u8; 5], false), Err(TmTransferFrameError::InvalidLength)));
        assert!(matches!(TmTransferFrameMut::new(&mut [0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], false), Err(TmTransferFrameError::InvalidLength)));
    }
}
