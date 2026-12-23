use crate::protocol_data_unit::tc_transfer_frame::TC_TRANSFER_FRAME_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

pub use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
pub struct TcTransferFrame<'a> {
    buffer: &'a [u8],
    transfer_frame_data_field_length: usize,
    frame_error_control_field_length: Option<usize>,
}

impl<'a> TcTransferFrame<'a> {
    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn new(buffer: &'a [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TcTransferFrameError> {
        let frame_error_control_field_length = if presence_of_frame_error_control_field { Some(FRAME_ERROR_CONTROL_FIELD_LENGTH) } else { None };
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length.unwrap_or(0);

        if buffer.len() < overhead_length || buffer.len() > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(TcTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        Ok(Self { buffer, transfer_frame_data_field_length, frame_error_control_field_length })
    }

    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn validate(&self) -> Result<(), TcTransferFrameError> {
        let transfer_frame_primary_header = self.transfer_frame_primary_header();

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.validate() {
            return Err(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        if usize::from(transfer_frame_primary_header.frame_length()) + 1 != self.buffer.len() {
            return Err(TcTransferFrameError::InvalidFrameLength);
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> Option<FrameErrorControlField<'a>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let frame_error_control_field_start = transfer_frame_data_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        match FrameErrorControlField::new(&self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4.3 Frame Error Control Field Decoding Procedure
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

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn into_transfer_frame_primary_header(self) -> TransferFramePrimaryHeader<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field(self) -> TransferFrameDataField<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn into_frame_error_control_field(self) -> Option<FrameErrorControlField<'a>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let frame_error_control_field_start = transfer_frame_data_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        match FrameErrorControlField::new(&self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

    #[test]
    fn views_fields() {
        let buffer = [0x00, 0x01, 0x04, 0x07, 0x03, 0xAA, 0x12, 0x34];

        let tc_transfer_frame = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().spacecraft_identifier(), 1);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().virtual_channel_identifier(), 1);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().frame_sequence_number(), 3);
        assert_eq!(tc_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA]);

        match tc_transfer_frame.frame_error_control_field() {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x1234),
            None => panic!("missing frame error control field"),
        }
    }

    #[test]
    fn views_fields_without_frame_error_control_field() {
        let buffer = [0x00, 0x01, 0x04, 0x05, 0x03, 0xAA];

        match TcTransferFrame::new(&buffer, false) {
            Ok(tc_transfer_frame) => {
                assert_eq!(tc_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA]);
                assert!(tc_transfer_frame.frame_error_control_field().is_none());
            },
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(TcTransferFrame::new(&[0u8; 4], false), Err(TcTransferFrameError::InvalidLength)));
        assert!(matches!(TcTransferFrame::new(&[0u8; 6], true), Err(TcTransferFrameError::InvalidLength)));
        assert!(matches!(TcTransferFrame::new(&[0u8; 1025], false), Err(TcTransferFrameError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x00, 0x01, 0x04, 0x05, 0x03, 0xAA], Ok(())),
            ([0x40, 0x01, 0x04, 0x05, 0x03, 0xAA], Err(TcTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber))),
            ([0x00, 0x01, 0x04, 0x06, 0x03, 0xAA], Err(TcTransferFrameError::InvalidFrameLength)),
        ];

        for (buffer, expected) in cases {
            match TcTransferFrame::new(&buffer, false) {
                Ok(tc_transfer_frame) => assert_eq!(tc_transfer_frame.validate(), expected),
                Err(_) => panic!("invalid tc transfer frame length"),
            }
        }
    }

    #[test]
    fn decodes_zero_syndrome_for_error_free_frame() {
        let mut buffer = [0x00, 0x01, 0x00, 0x07, 0x00, 0xAB, 0x00, 0x00];
        let protected_start = 0usize;
        let protected_end = 6usize;

        let (protected, frame_error_control_field) = buffer.split_at_mut(protected_end);

        match FrameErrorControlFieldMut::new(frame_error_control_field) {
            Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(&protected[protected_start..protected_end]),
            Err(_) => panic!("invalid frame error control field"),
        }

        match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => assert_eq!(tc_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(_) => panic!("invalid tc transfer frame"),
        }

        buffer[5] ^= 0x01;

        match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => assert_ne!(tc_transfer_frame.frame_error_control_field_decoding_procedure(), 0),
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 8];

        let octets = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.buffer(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_tc_transfer_frame() {
        let buffer = [0x00, 0x01, 0x04, 0x07, 0x03, 0xAA, 0x12, 0x34];

        let transfer_frame_primary_header = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_transfer_frame_primary_header(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert_eq!(transfer_frame_primary_header.buffer(), &[0x00, 0x01, 0x04, 0x07, 0x03]);

        let transfer_frame_data_field = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_transfer_frame_data_field(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert_eq!(transfer_frame_data_field.buffer(), &[0xAA]);

        let frame_error_control_field = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_frame_error_control_field(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        match frame_error_control_field {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.buffer(), &[0x12, 0x34]),
            None => panic!("missing frame error control field"),
        }

        let buffer = [0x00, 0x01, 0x04, 0x05, 0x03, 0xAA];

        let frame_error_control_field = match TcTransferFrame::new(&buffer, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_frame_error_control_field(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert!(frame_error_control_field.is_none());
    }
}
