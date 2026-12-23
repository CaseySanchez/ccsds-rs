use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
pub use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_mut::TransferFrameSecondaryHeaderMut;

/// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
pub struct TmTransferFrameMut<'a> {
    buffer: &'a mut [u8],
    transfer_frame_secondary_header_length: Option<usize>,
    transfer_frame_data_field_length: usize,
    operational_control_field_length: Option<usize>,
    frame_error_control_field_length: Option<usize>,
}

impl<'a> TmTransferFrameMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn new(buffer: &'a mut [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TmTransferFrameError> {
        let frame_error_control_field_length = if presence_of_frame_error_control_field { Some(FRAME_ERROR_CONTROL_FIELD_LENGTH) } else { None };

        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TmTransferFrameError::InvalidLength);
        }

        let mut transfer_frame_secondary_header_flag = 0u8;
        let mut operational_control_field_flag = 0u8;

        transfer_frame_secondary_header_flag |= (buffer[4] & 0b1000_0000) >> 7;
        operational_control_field_flag |= buffer[1] & 0b0000_0001;

        let transfer_frame_secondary_header_length = if transfer_frame_secondary_header_flag == TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT {
            let mut transfer_frame_secondary_header_length = 0u8;

            match buffer.get(TRANSFER_FRAME_PRIMARY_HEADER_LENGTH) {
                Some(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_length |= transfer_frame_secondary_header_identification_field & 0b0011_1111,
                None => return Err(TmTransferFrameError::InvalidLength),
            }

            let transfer_frame_secondary_header_length = usize::from(transfer_frame_secondary_header_length) + 1;

            if transfer_frame_secondary_header_length < TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH {
                return Err(TmTransferFrameError::InvalidLength);
            }

            Some(transfer_frame_secondary_header_length)
        } else {
            None
        };

        let operational_control_field_length = if operational_control_field_flag == OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT { Some(OPERATIONAL_CONTROL_FIELD_LENGTH) } else { None };
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + transfer_frame_secondary_header_length.unwrap_or(0) + operational_control_field_length.unwrap_or(0) + frame_error_control_field_length.unwrap_or(0);

        if overhead_length > buffer.len() {
            return Err(TmTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        Ok(Self { buffer, transfer_frame_secondary_header_length, transfer_frame_data_field_length, operational_control_field_length, frame_error_control_field_length })
    }

    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
    pub fn validate(&self) -> Result<(), TmTransferFrameError> {
        let transfer_frame_primary_header = self.transfer_frame_primary_header();

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.validate() {
            return Err(TmTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        let transfer_frame_secondary_header_present = transfer_frame_primary_header.transfer_frame_data_field_status().transfer_frame_secondary_header_flag() == TransferFrameSecondaryHeaderFlag::Present;
        let operational_control_field_present = transfer_frame_primary_header.operational_control_field_flag() == OperationalControlFieldFlag::Present;

        if transfer_frame_secondary_header_present != self.transfer_frame_secondary_header_length.is_some() || operational_control_field_present != self.operational_control_field_length.is_some() {
            return Err(TmTransferFrameError::InvalidLength);
        }

        if let Some(transfer_frame_secondary_header) = self.transfer_frame_secondary_header()
            && let Err(transfer_frame_secondary_header_error) = transfer_frame_secondary_header.validate()
        {
            return Err(TmTransferFrameError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error));
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header_mut(&mut self) -> TransferFramePrimaryHeaderMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn transfer_frame_secondary_header(&self) -> Option<TransferFrameSecondaryHeader<'_>> {
        let transfer_frame_secondary_header_length = match self.transfer_frame_secondary_header_length {
            Some(transfer_frame_secondary_header_length) => transfer_frame_secondary_header_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_secondary_header_length;

        match TransferFrameSecondaryHeader::new(&self.buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end]) {
            Ok(transfer_frame_secondary_header) => Some(transfer_frame_secondary_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn transfer_frame_secondary_header_mut(&mut self) -> Option<TransferFrameSecondaryHeaderMut<'_>> {
        let transfer_frame_secondary_header_length = match self.transfer_frame_secondary_header_length {
            Some(transfer_frame_secondary_header_length) => transfer_frame_secondary_header_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_secondary_header_length;

        match TransferFrameSecondaryHeaderMut::new(&mut self.buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end]) {
            Ok(transfer_frame_secondary_header) => Some(transfer_frame_secondary_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field_mut(&mut self) -> TransferFrameDataFieldMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        TransferFrameDataFieldMut::new(&mut self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
    }

    /// CCSDS 132.0-B-3 - 4.1.5 Operational Control Field
    pub fn operational_control_field(&self) -> Option<OperationalControlField<'_>> {
        let operational_control_field_length = match self.operational_control_field_length {
            Some(operational_control_field_length) => operational_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;

        match OperationalControlField::new(&self.buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.5 Operational Control Field
    pub fn operational_control_field_mut(&mut self) -> Option<OperationalControlFieldMut<'_>> {
        let operational_control_field_length = match self.operational_control_field_length {
            Some(operational_control_field_length) => operational_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;

        match OperationalControlFieldMut::new(&mut self.buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> Option<FrameErrorControlField<'_>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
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

    /// CCSDS 132.0-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field_mut(&mut self) -> Option<FrameErrorControlFieldMut<'_>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + self.operational_control_field_length.unwrap_or(0);
        let frame_error_control_field_start = operational_control_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;

        match FrameErrorControlFieldMut::new(&mut self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.6.3 Frame Error Control Field Decoding Procedure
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

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn into_transfer_frame_primary_header_mut(self) -> TransferFramePrimaryHeaderMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let buffer = self.buffer;

        match TransferFramePrimaryHeaderMut::new(&mut buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn into_transfer_frame_secondary_header_mut(self) -> Option<TransferFrameSecondaryHeaderMut<'a>> {
        let transfer_frame_secondary_header_length = match self.transfer_frame_secondary_header_length {
            Some(transfer_frame_secondary_header_length) => transfer_frame_secondary_header_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_secondary_header_length;

        let buffer = self.buffer;

        match TransferFrameSecondaryHeaderMut::new(&mut buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end]) {
            Ok(transfer_frame_secondary_header) => Some(transfer_frame_secondary_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field_mut(self) -> TransferFrameDataFieldMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        let buffer = self.buffer;

        TransferFrameDataFieldMut::new(&mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
    }

    /// CCSDS 132.0-B-3 - 4.1.5 Operational Control Field
    pub fn into_operational_control_field_mut(self) -> Option<OperationalControlFieldMut<'a>> {
        let operational_control_field_length = match self.operational_control_field_length {
            Some(operational_control_field_length) => operational_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + operational_control_field_length;

        let buffer = self.buffer;

        match OperationalControlFieldMut::new(&mut buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.6 Frame Error Control Field
    pub fn into_frame_error_control_field_mut(self) -> Option<FrameErrorControlFieldMut<'a>> {
        let frame_error_control_field_length = match self.frame_error_control_field_length {
            Some(frame_error_control_field_length) => frame_error_control_field_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_secondary_header_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_secondary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;
        let operational_control_field_start = transfer_frame_data_field_end;
        let operational_control_field_end = operational_control_field_start + self.operational_control_field_length.unwrap_or(0);
        let frame_error_control_field_start = operational_control_field_end;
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

        assert_eq!(tm_transfer_frame.transfer_frame_primary_header_mut().set_virtual_channel_identifier(1), Ok(()));
        assert_eq!(tm_transfer_frame.transfer_frame_primary_header().transfer_frame_data_field_status().transfer_frame_secondary_header_flag(), TransferFrameSecondaryHeaderFlag::Present);
        assert_eq!(tm_transfer_frame.transfer_frame_primary_header().operational_control_field_flag(), OperationalControlFieldFlag::Present);

        match tm_transfer_frame.transfer_frame_secondary_header_mut() {
            Some(mut transfer_frame_secondary_header) => transfer_frame_secondary_header.transfer_frame_secondary_header_data_field_mut().copy_from_slice(&[0xEE]),
            None => panic!("missing transfer frame secondary header"),
        }

        tm_transfer_frame.transfer_frame_data_field_mut().buffer_mut().copy_from_slice(&[0xAA, 0xBB]);

        match tm_transfer_frame.operational_control_field_mut() {
            Some(mut operational_control_field) => operational_control_field.set_type_flag(TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        match tm_transfer_frame.frame_error_control_field_mut() {
            Some(mut frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0x1234),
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 9];

        let mut tm_transfer_frame = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        assert_eq!(tm_transfer_frame.buffer(), &[0u8; 9]);

        tm_transfer_frame.buffer_mut().fill(0xFF);

        assert_eq!(tm_transfer_frame.buffer(), &[0xFF; 9]);
        assert_eq!(buffer, [0xFF; 9]);
    }

    #[test]
    fn reads_fields() {
        let mut buffer = [0x00, 0x13, 0x01, 0x02, 0b1001_1000, 0x00, 0x01, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x12, 0x34];

        match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => {
                assert_eq!(tm_transfer_frame.transfer_frame_primary_header().virtual_channel_identifier(), 1);
                assert_eq!(tm_transfer_frame.transfer_frame_secondary_header().map(|transfer_frame_secondary_header| transfer_frame_secondary_header.buffer()), Some([0x01, 0xEE].as_slice()));
                assert_eq!(tm_transfer_frame.transfer_frame_data_field().buffer(), &[0xAA, 0xBB]);
                assert_eq!(tm_transfer_frame.operational_control_field().map(|operational_control_field| operational_control_field.type_flag()), Some(TypeFlag::Type2Report));
                assert_eq!(tm_transfer_frame.frame_error_control_field().map(|frame_error_control_field| frame_error_control_field.frame_error_control_field()), Some(0x1234));
                assert_ne!(tm_transfer_frame.frame_error_control_field_decoding_procedure(), 0);
            },
            Err(tm_transfer_frame_error) => panic!("{tm_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn omits_absent_fields() {
        let mut buffer = [0x00, 0x12, 0x01, 0x02, 0b0001_1000, 0x00, 0xAA];

        match TmTransferFrameMut::new(&mut buffer, false) {
            Ok(mut tm_transfer_frame) => {
                assert!(tm_transfer_frame.transfer_frame_secondary_header().is_none());
                assert!(tm_transfer_frame.transfer_frame_secondary_header_mut().is_none());
                assert!(tm_transfer_frame.operational_control_field().is_none());
                assert!(tm_transfer_frame.operational_control_field_mut().is_none());
                assert!(tm_transfer_frame.frame_error_control_field().is_none());
                assert!(tm_transfer_frame.frame_error_control_field_mut().is_none());
            },
            Err(tm_transfer_frame_error) => panic!("{tm_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn into_subfields_outlive_tm_transfer_frame_mut() {
        let mut buffer = [0x00, 0x01, 0x00, 0x00, 0b1001_1000, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut absent = [0x00, 0x12, 0x01, 0x02, 0b0001_1000, 0x00, 0xAA];

        let mut transfer_frame_primary_header = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_transfer_frame_primary_header_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(1), Ok(()));

        let transfer_frame_secondary_header = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_transfer_frame_secondary_header_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        match transfer_frame_secondary_header {
            Some(mut transfer_frame_secondary_header) => transfer_frame_secondary_header.transfer_frame_secondary_header_data_field_mut().copy_from_slice(&[0xEE]),
            None => panic!("missing transfer frame secondary header"),
        }

        let mut transfer_frame_data_field = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_transfer_frame_data_field_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        transfer_frame_data_field.buffer_mut().copy_from_slice(&[0xAA, 0xBB]);

        let operational_control_field = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_operational_control_field_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        match operational_control_field {
            Some(mut operational_control_field) => operational_control_field.set_type_flag(TypeFlag::Type2Report),
            None => panic!("missing operational control field"),
        }

        let frame_error_control_field = match TmTransferFrameMut::new(&mut buffer, true) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_frame_error_control_field_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        match frame_error_control_field {
            Some(mut frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0x1234),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(buffer, [0x00, 0x03, 0x00, 0x00, 0b1001_1000, 0x00, 0x01, 0xEE, 0xAA, 0xBB, 0x80, 0x00, 0x00, 0x00, 0x12, 0x34]);

        let absent_transfer_frame_secondary_header = match TmTransferFrameMut::new(&mut absent, false) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_transfer_frame_secondary_header_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        assert!(absent_transfer_frame_secondary_header.is_none());

        let absent_operational_control_field = match TmTransferFrameMut::new(&mut absent, false) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_operational_control_field_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        assert!(absent_operational_control_field.is_none());

        let absent_frame_error_control_field = match TmTransferFrameMut::new(&mut absent, false) {
            Ok(tm_transfer_frame) => tm_transfer_frame.into_frame_error_control_field_mut(),
            Err(tm_transfer_frame_error) => panic!("invalid tm transfer frame: {:?}", tm_transfer_frame_error),
        };

        assert!(absent_frame_error_control_field.is_none());

        assert_eq!(absent, [0x00, 0x12, 0x01, 0x02, 0b0001_1000, 0x00, 0xAA]);
    }
}
