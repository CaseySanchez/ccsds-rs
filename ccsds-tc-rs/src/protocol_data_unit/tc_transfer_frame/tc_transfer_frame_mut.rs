use crate::protocol_data_unit::tc_transfer_frame::TC_TRANSFER_FRAME_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

pub use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
pub struct TcTransferFrameMut<'a> {
    buffer: &'a mut [u8],
    transfer_frame_data_field_length: usize,
    frame_error_control_field_length: Option<usize>,
}

impl<'a> TcTransferFrameMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn new(buffer: &'a mut [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TcTransferFrameError> {
        let frame_error_control_field_length = if presence_of_frame_error_control_field { Some(FRAME_ERROR_CONTROL_FIELD_LENGTH) } else { None };
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length.unwrap_or(0);

        if buffer.len() < overhead_length || buffer.len() > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(TcTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        Ok(Self { buffer, transfer_frame_data_field_length, frame_error_control_field_length })
    }

    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header_mut(&mut self) -> TransferFramePrimaryHeaderMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn transfer_frame_data_field_mut(&mut self) -> TransferFrameDataFieldMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataFieldMut::new(&mut self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> Option<FrameErrorControlField<'_>> {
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

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn frame_error_control_field_mut(&mut self) -> Option<FrameErrorControlFieldMut<'_>> {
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

        match FrameErrorControlFieldMut::new(&mut self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4.3 Frame Error Control Field Decoding Procedure
    pub fn frame_error_control_field_decoding_procedure(&self) -> u16 {
        let mut shift_register = PRESETTING_POLYNOMIAL;

        for octet in &*self.buffer {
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
    pub fn into_transfer_frame_primary_header_mut(self) -> TransferFramePrimaryHeaderMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let buffer = self.buffer;

        match TransferFramePrimaryHeaderMut::new(&mut buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field_mut(self) -> TransferFrameDataFieldMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        let buffer = self.buffer;

        match TransferFrameDataFieldMut::new(&mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn into_frame_error_control_field_mut(self) -> Option<FrameErrorControlFieldMut<'a>> {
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

        let buffer = self.buffer;

        match FrameErrorControlFieldMut::new(&mut buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame_mut::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame_mut::TcTransferFrameMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;

    #[test]
    fn writes_fields() {
        let mut buffer = [0x00, 0x00, 0x00, 0x05, 0x00, 0x00];

        let mut tc_transfer_frame = match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        tc_transfer_frame.transfer_frame_primary_header_mut().set_transfer_frame_type(TransferFrameType::TypeBC);

        assert_eq!(tc_transfer_frame.transfer_frame_primary_header_mut().set_spacecraft_identifier(1), Ok(()));
        assert_eq!(tc_transfer_frame.transfer_frame_data_field_mut().set_control_command(ControlCommand::Unlock), Ok(()));
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().transfer_frame_type(), Ok(TransferFrameType::TypeBC));
        assert_eq!(tc_transfer_frame.validate(), Ok(()));
        assert_eq!(buffer, [0x30, 0x01, 0x00, 0x05, 0x00, 0x00]);
    }

    #[test]
    fn writes_frame_error_control_field() {
        let mut buffer = [0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00];

        let mut tc_transfer_frame = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        match tc_transfer_frame.frame_error_control_field_mut() {
            Some(mut frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0xBEEF),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(buffer, [0x00, 0x00, 0x00, 0x06, 0x00, 0xBE, 0xEF]);
    }

    #[test]
    fn rejects_inconsistent_frame_length() {
        let mut buffer = [0x00, 0x00, 0x00, 0x09, 0x00, 0x00];

        match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(tc_transfer_frame) => assert_eq!(tc_transfer_frame.validate(), Err(TcTransferFrameError::InvalidFrameLength)),
            Err(_) => panic!("invalid tc transfer frame length"),
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 8];

        let mut tc_transfer_frame = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert_eq!(tc_transfer_frame.buffer(), &[0u8; 8]);

        tc_transfer_frame.buffer_mut().fill(0xFF);

        assert_eq!(tc_transfer_frame.buffer(), &[0xFF; 8]);
        assert_eq!(buffer, [0xFF; 8]);
    }

    #[test]
    fn reads_fields() {
        let mut buffer = [0x00, 0x01, 0x04, 0x07, 0x03, 0xAA, 0x12, 0x34];

        match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => {
                assert_eq!(tc_transfer_frame.transfer_frame_primary_header().frame_sequence_number(), 3);
                assert_eq!(tc_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA]);
                assert_eq!(tc_transfer_frame.frame_error_control_field().map(|frame_error_control_field| frame_error_control_field.frame_error_control_field()), Some(0x1234));
                assert_ne!(tc_transfer_frame.frame_error_control_field_decoding_procedure(), 0);
            },
            Err(tc_transfer_frame_error) => panic!("{tc_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn omits_absent_frame_error_control_field() {
        let mut buffer = [0u8; 6];

        match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(mut tc_transfer_frame) => {
                assert!(tc_transfer_frame.frame_error_control_field().is_none());
                assert!(tc_transfer_frame.frame_error_control_field_mut().is_none());
            },
            Err(tc_transfer_frame_error) => panic!("{tc_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(TcTransferFrameMut::new(&mut [0u8; 4], false), Err(TcTransferFrameError::InvalidLength)));
        assert!(matches!(TcTransferFrameMut::new(&mut [0u8; 6], true), Err(TcTransferFrameError::InvalidLength)));
        assert!(matches!(TcTransferFrameMut::new(&mut [0u8; 1025], false), Err(TcTransferFrameError::InvalidLength)));
    }

    #[test]
    fn into_subfields_outlive_tc_transfer_frame_mut() {
        let mut buffer = [0u8; 8];

        let mut transfer_frame_primary_header = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_transfer_frame_primary_header_mut(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        transfer_frame_primary_header.buffer_mut().copy_from_slice(&[0x00, 0x01, 0x04, 0x07, 0x03]);

        let mut transfer_frame_data_field = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_transfer_frame_data_field_mut(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        transfer_frame_data_field.buffer_mut().copy_from_slice(&[0xAA]);

        let frame_error_control_field = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_frame_error_control_field_mut(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        match frame_error_control_field {
            Some(mut frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0x1234),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(buffer, [0x00, 0x01, 0x04, 0x07, 0x03, 0xAA, 0x12, 0x34]);

        let mut buffer = [0u8; 6];

        let frame_error_control_field = match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame.into_frame_error_control_field_mut(),
            Err(tc_transfer_frame_error) => panic!("invalid tc transfer frame: {:?}", tc_transfer_frame_error),
        };

        assert!(frame_error_control_field.is_none());
    }
}
