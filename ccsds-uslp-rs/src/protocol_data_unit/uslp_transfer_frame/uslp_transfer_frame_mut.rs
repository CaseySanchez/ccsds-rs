use crate::protocol_data_unit::uslp_transfer_frame::TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
pub use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
pub use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field::OperationalControlField;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone::TransferFrameInsertZone;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone_mut::TransferFrameInsertZoneMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

/// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
pub struct UslpTransferFrameMut<'a> {
    buffer: &'a mut [u8],
    transfer_frame_primary_header_length: usize,
    transfer_frame_insert_zone_length: Option<usize>,
    transfer_frame_data_field_length: usize,
    operational_control_field_length: Option<usize>,
    frame_error_control_field_length: Option<usize>,
}

impl<'a> UslpTransferFrameMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn new(buffer: &'a mut [u8], insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, UslpTransferFrameError> {
        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let mut virtual_channel_frame_count_length = 0u8;
        let mut operational_control_field_flag = 0u8;

        virtual_channel_frame_count_length |= buffer[6] & 0b0000_0111;
        operational_control_field_flag |= (buffer[6] & 0b0000_1000) >> 3;

        let transfer_frame_primary_header_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_frame_count_length);
        let transfer_frame_insert_zone_length = insert_zone_length;
        let operational_control_field_length = if operational_control_field_flag != 0 { Some(OPERATIONAL_CONTROL_FIELD_LENGTH) } else { None };
        let frame_error_control_field_length = if presence_of_frame_error_control { Some(FRAME_ERROR_CONTROL_FIELD_LENGTH) } else { None };

        if let Some(transfer_frame_insert_zone_length) = transfer_frame_insert_zone_length
            && transfer_frame_insert_zone_length < TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM
        {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length.unwrap_or(0) + operational_control_field_length.unwrap_or(0) + frame_error_control_field_length.unwrap_or(0);

        if overhead_length >= buffer.len() {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        Ok(Self { buffer, transfer_frame_primary_header_length, transfer_frame_insert_zone_length, transfer_frame_data_field_length, operational_control_field_length, frame_error_control_field_length })
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn validate(&self) -> Result<(), UslpTransferFrameError> {
        let transfer_frame_primary_header = self.transfer_frame_primary_header();

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.validate() {
            return Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        if transfer_frame_primary_header.operational_control_field_flag() != self.operational_control_field_length.is_some() {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        if usize::from(transfer_frame_primary_header.frame_length()) + 1 != self.buffer.len() {
            return Err(UslpTransferFrameError::InvalidFrameLength);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;

        match TransferFramePrimaryHeader::new(&self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header_mut(&mut self) -> TransferFramePrimaryHeaderMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;

        match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn transfer_frame_insert_zone(&self) -> Option<TransferFrameInsertZone<'_>> {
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

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn transfer_frame_insert_zone_mut(&mut self) -> Option<TransferFrameInsertZoneMut<'_>> {
        let transfer_frame_insert_zone_length = match self.transfer_frame_insert_zone_length {
            Some(transfer_frame_insert_zone_length) => transfer_frame_insert_zone_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + transfer_frame_insert_zone_length;

        match TransferFrameInsertZoneMut::new(&mut self.buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end]) {
            Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field_mut(&mut self) -> TransferFrameDataFieldMut<'_> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        match TransferFrameDataFieldMut::new(&mut self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn operational_control_field(&self) -> Option<OperationalControlField<'_>> {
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

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn operational_control_field_mut(&mut self) -> Option<OperationalControlFieldMut<'_>> {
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

        match OperationalControlFieldMut::new(&mut self.buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> Option<FrameErrorControlField<'_>> {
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

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field_mut(&mut self) -> Option<FrameErrorControlFieldMut<'_>> {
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

        match FrameErrorControlFieldMut::new(&mut self.buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - B1.2 CRC-16 FECF Decoding Procedure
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

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn into_transfer_frame_primary_header_mut(self) -> TransferFramePrimaryHeaderMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;

        let buffer = self.buffer;

        match TransferFramePrimaryHeaderMut::new(&mut buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn into_transfer_frame_insert_zone_mut(self) -> Option<TransferFrameInsertZoneMut<'a>> {
        let transfer_frame_insert_zone_length = match self.transfer_frame_insert_zone_length {
            Some(transfer_frame_insert_zone_length) => transfer_frame_insert_zone_length,
            None => return None,
        };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + transfer_frame_insert_zone_length;

        let buffer = self.buffer;

        match TransferFrameInsertZoneMut::new(&mut buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end]) {
            Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field_mut(self) -> TransferFrameDataFieldMut<'a> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_insert_zone_length.unwrap_or(0);
        let transfer_frame_data_field_start = transfer_frame_insert_zone_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_data_field_length;

        let buffer = self.buffer;

        match TransferFrameDataFieldMut::new(&mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
    pub fn into_operational_control_field_mut(self) -> Option<OperationalControlFieldMut<'a>> {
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

        let buffer = self.buffer;

        match OperationalControlFieldMut::new(&mut buffer[operational_control_field_start..operational_control_field_end]) {
            Ok(operational_control_field) => Some(operational_control_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn into_frame_error_control_field_mut(self) -> Option<FrameErrorControlFieldMut<'a>> {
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

        let buffer = self.buffer;

        match FrameErrorControlFieldMut::new(&mut buffer[frame_error_control_field_start..frame_error_control_field_end]) {
            Ok(frame_error_control_field) => Some(frame_error_control_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame_mut::UslpTransferFrameMut;

    #[test]
    fn writes_fields() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0x00, 0xE0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(mut uslp_transfer_frame) => {
                if let Some(transfer_frame_insert_zone) = uslp_transfer_frame.transfer_frame_insert_zone_mut().as_mut() {
                    transfer_frame_insert_zone.buffer_mut().copy_from_slice(&[0xEE]);
                }

                match uslp_transfer_frame.transfer_frame_data_field_mut().transfer_frame_data_zone_mut() {
                    Ok(transfer_frame_data_zone) => transfer_frame_data_zone.copy_from_slice(&[0xAA, 0xBB]),
                    Err(error) => panic!("{error:?}"),
                }

                if let Some(operational_control_field) = uslp_transfer_frame.operational_control_field_mut().as_mut() {
                    operational_control_field.buffer_mut().copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
                }

                assert_eq!(uslp_transfer_frame.validate(), Ok(()));
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 9];

        let mut uslp_transfer_frame = match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(uslp_transfer_frame_error) => panic!("invalid uslp transfer frame: {:?}", uslp_transfer_frame_error),
        };

        assert_eq!(uslp_transfer_frame.buffer(), &[0u8; 9]);

        uslp_transfer_frame.buffer_mut().fill(0xFF);

        assert_eq!(uslp_transfer_frame.buffer(), &[0xFF; 9]);
        assert_eq!(buffer, [0xFF; 9]);
    }

    #[test]
    fn reads_fields() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x12, 0x34];

        match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(mut uslp_transfer_frame) => {
                assert_eq!(uslp_transfer_frame.transfer_frame_primary_header_mut().virtual_channel_identifier(), 1);
                assert_eq!(uslp_transfer_frame.transfer_frame_primary_header().virtual_channel_frame_count(), 5);
                assert_eq!(uslp_transfer_frame.transfer_frame_insert_zone().map(|transfer_frame_insert_zone| transfer_frame_insert_zone.buffer()), Some([0xEE].as_slice()));
                assert_eq!(uslp_transfer_frame.transfer_frame_data_field().transfer_frame_data_zone(), Ok([0xAA, 0xBB].as_slice()));
                assert_eq!(uslp_transfer_frame.operational_control_field().map(|operational_control_field| operational_control_field.buffer()), Some([0x01, 0x02, 0x03, 0x04].as_slice()));
                assert_eq!(uslp_transfer_frame.frame_error_control_field().map(|frame_error_control_field| frame_error_control_field.frame_error_control_field()), Some(0x1234));
                assert!(uslp_transfer_frame.frame_error_control_field_mut().is_some());
                assert_ne!(uslp_transfer_frame.frame_error_control_field_decoding_procedure(), 0);
            },
            Err(uslp_transfer_frame_error) => panic!("{uslp_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn omits_absent_fields() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x08, 0x80, 0xE0, 0xAA];

        match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(mut uslp_transfer_frame) => {
                assert!(uslp_transfer_frame.transfer_frame_insert_zone().is_none());
                assert!(uslp_transfer_frame.transfer_frame_insert_zone_mut().is_none());
                assert!(uslp_transfer_frame.operational_control_field().is_none());
                assert!(uslp_transfer_frame.operational_control_field_mut().is_none());
                assert!(uslp_transfer_frame.frame_error_control_field().is_none());
                assert!(uslp_transfer_frame.frame_error_control_field_mut().is_none());
            },
            Err(uslp_transfer_frame_error) => panic!("{uslp_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn rejects_invalid_frames() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x09, 0x80, 0xE0, 0xAA];

        assert!(matches!(UslpTransferFrameMut::new(&mut [0u8; 6], None, false), Err(UslpTransferFrameError::InvalidLength)));
        assert!(matches!(UslpTransferFrameMut::new(&mut buffer, Some(0), false), Err(UslpTransferFrameError::InvalidLength)));
        assert!(matches!(UslpTransferFrameMut::new(&mut buffer, Some(2), false), Err(UslpTransferFrameError::InvalidLength)));

        match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(uslp_transfer_frame) => assert_eq!(uslp_transfer_frame.validate(), Err(UslpTransferFrameError::InvalidFrameLength)),
            Err(uslp_transfer_frame_error) => panic!("{uslp_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn into_subfields_outlive_uslp_transfer_frame_mut() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0x00, 0xE0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        let mut transfer_frame_primary_header = match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_transfer_frame_primary_header_mut(),
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(6), Ok(()));
        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x06, 0x00, 0xE0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        let transfer_frame_insert_zone = match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_transfer_frame_insert_zone_mut(),
            Err(error) => panic!("{error:?}"),
        };

        if let Some(mut transfer_frame_insert_zone) = transfer_frame_insert_zone {
            transfer_frame_insert_zone.buffer_mut().copy_from_slice(&[0xEE]);
        }

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x06, 0xEE, 0xE0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        let mut transfer_frame_data_field = match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_transfer_frame_data_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        transfer_frame_data_field.buffer_mut().copy_from_slice(&[0xE0, 0xAA, 0xBB]);

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x06, 0xEE, 0xE0, 0xAA, 0xBB, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        let operational_control_field = match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_operational_control_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        if let Some(mut operational_control_field) = operational_control_field {
            operational_control_field.buffer_mut().copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
        }

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x06, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00]);

        let frame_error_control_field = match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_frame_error_control_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        if let Some(mut frame_error_control_field) = frame_error_control_field {
            frame_error_control_field.buffer_mut().copy_from_slice(&[0x12, 0x34]);
        }

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x06, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x12, 0x34]);

        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x08, 0x80, 0xE0, 0xAA];

        let transfer_frame_insert_zone = match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_transfer_frame_insert_zone_mut(),
            Err(error) => panic!("{error:?}"),
        };

        assert!(transfer_frame_insert_zone.is_none());

        let operational_control_field = match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_operational_control_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        assert!(operational_control_field.is_none());

        let frame_error_control_field = match UslpTransferFrameMut::new(&mut buffer, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame.into_frame_error_control_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        assert!(frame_error_control_field.is_none());
    }
}
