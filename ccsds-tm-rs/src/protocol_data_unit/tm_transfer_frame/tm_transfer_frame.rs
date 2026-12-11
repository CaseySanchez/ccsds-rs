use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;

pub use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
pub use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;

/// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
pub struct TmTransferFrame<'a> {
    pub buffer: &'a [u8],
    pub transfer_frame_primary_header: TransferFramePrimaryHeader<'a>,
    pub transfer_frame_secondary_header: Option<TransferFrameSecondaryHeader<'a>>,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
    pub operational_control_field: Option<OperationalControlField<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlField<'a>>,
}

impl<'a> TmTransferFrame<'a> {
    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn new(buffer: &'a [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TmTransferFrameError> {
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

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_secondary_header_length;
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;
        let frame_error_control_field_start = operational_control_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(TmTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_secondary_header = if transfer_frame_secondary_header_length > 0 {
            match TransferFrameSecondaryHeader::new(&buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end]) {
                Ok(transfer_frame_secondary_header) => Some(transfer_frame_secondary_header),
                Err(transfer_frame_secondary_header_error) => return Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = TransferFrameDataField::new(&buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]);

        let operational_control_field = if operational_control_field_length > 0 {
            match OperationalControlField::new(&buffer[operational_control_field_start..operational_control_field_end]) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(TmTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control_field {
            match FrameErrorControlField::new(&buffer[frame_error_control_field_start..frame_error_control_field_end]) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(TmTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { buffer, transfer_frame_primary_header, transfer_frame_secondary_header, transfer_frame_data_field, operational_control_field, frame_error_control_field })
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

    /// CCSDS 132.0-B-3 - 4.1.6.3 Frame Error Control Field Decoding Procedure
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
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::TypeFlag;
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;

    #[test]
    fn views_fields() {
        let buffer = [0x00, 0x13, 0x01, 0x02, 0b1001_1000, 0x00, 0x01, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x12, 0x34];

        let tm_transfer_frame = match TmTransferFrame::new(&buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(_) => panic!("invalid tm transfer frame"),
        };

        assert_eq!(tm_transfer_frame.transfer_frame_primary_header.virtual_channel_identifier(), 1);

        match tm_transfer_frame.transfer_frame_secondary_header {
            Some(transfer_frame_secondary_header) => assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_data_field(), &[0xEE]),
            None => panic!("missing transfer frame secondary header"),
        }

        assert_eq!(tm_transfer_frame.transfer_frame_data_field.buffer, &[0xAA, 0xBB]);

        match tm_transfer_frame.operational_control_field {
            Some(operational_control_field) => assert_eq!(operational_control_field.type_flag(), TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match tm_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x1234),
            None => panic!("missing frame error control field"),
        }
    }

    #[test]
    fn views_fields_without_optional_fields() {
        let buffer = [0x00, 0x12, 0x01, 0x02, 0b0001_1000, 0x00, 0xAA];

        match TmTransferFrame::new(&buffer, false) {
            Ok(tm_transfer_frame) => {
                assert!(tm_transfer_frame.transfer_frame_secondary_header.is_none());
                assert_eq!(tm_transfer_frame.transfer_frame_data_field.buffer, &[0xAA]);
                assert!(tm_transfer_frame.operational_control_field.is_none());
                assert!(tm_transfer_frame.frame_error_control_field.is_none());
            },
            Err(_) => panic!("invalid tm transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(TmTransferFrame::new(&[0u8; 5], false), Err(TmTransferFrameError::InvalidLength)));
        assert!(matches!(TmTransferFrame::new(&[0u8; 7], true), Err(TmTransferFrameError::InvalidLength)));
        assert!(matches!(TmTransferFrame::new(&[0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], false), Err(TmTransferFrameError::InvalidLength)));
        assert!(matches!(TmTransferFrame::new(&[0x00, 0x00, 0x00, 0x00, 0x80, 0x00], false), Err(TmTransferFrameError::InvalidLength)));
        assert!(matches!(TmTransferFrame::new(&[0x00, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00], false), Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError::InvalidLength))));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x00, 0x10, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA, 0xBB], Ok(())),
            ([0x40, 0x10, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA, 0xBB], Err(TmTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::MasterChannelIdentifierError(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber)))),
            ([0x00, 0x10, 0x00, 0x00, 0b1001_1000, 0x00, 0x41, 0xBB], Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError::TransferFrameSecondaryHeaderIdentificationFieldError(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber)))),
        ];

        for (buffer, expected) in cases {
            match TmTransferFrame::new(&buffer, false) {
                Ok(tm_transfer_frame) => assert_eq!(tm_transfer_frame.validate(), expected),
                Err(_) => panic!("invalid tm transfer frame"),
            }
        }
    }

    #[test]
    fn decodes_frame_error_control_field() {
        let buffer = [0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x29, 0xB1];

        match TmTransferFrame::new(&buffer, true) {
            Ok(tm_transfer_frame) => assert_eq!(tm_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(_) => panic!("invalid tm transfer frame"),
        }
    }
}
