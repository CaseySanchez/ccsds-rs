use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header::TransferFrameDataFieldHeader;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header_mut::TransferFrameDataFieldHeaderMut;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

/// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.4.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameDataFieldError> {
        if buffer.len() < TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.1 General
    pub fn transfer_frame_data_field_header_length(&self) -> Result<usize, TransferFrameDataFieldError> {
        let mut transfer_frame_data_zone_construction_rules = 0u8;

        transfer_frame_data_zone_construction_rules |= (self.buffer[0] & 0b1110_0000) >> 5;

        let transfer_frame_data_field_header_length = match TransferFrameDataZoneConstructionRules::try_from(transfer_frame_data_zone_construction_rules) {
            Ok(transfer_frame_data_zone_construction_rules) => transfer_frame_data_zone_construction_rules.transfer_frame_data_field_header_length(),
            Err(_) => unreachable!(),
        };

        if transfer_frame_data_field_header_length > self.buffer.len() {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        Ok(transfer_frame_data_field_header_length)
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn transfer_frame_data_field_header(&self) -> Result<TransferFrameDataFieldHeader<'_>, TransferFrameDataFieldError> {
        let transfer_frame_data_field_header_start = 0usize;
        let transfer_frame_data_field_header_end = match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => transfer_frame_data_field_header_start + transfer_frame_data_field_header_length,
            Err(transfer_frame_data_field_error) => return Err(transfer_frame_data_field_error),
        };

        match TransferFrameDataFieldHeader::new(&self.buffer[transfer_frame_data_field_header_start..transfer_frame_data_field_header_end]) {
            Ok(transfer_frame_data_field_header) => Ok(transfer_frame_data_field_header),
            Err(transfer_frame_data_field_header_error) => Err(TransferFrameDataFieldError::TransferFrameDataFieldHeaderError(transfer_frame_data_field_header_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    pub fn transfer_frame_data_zone(&self) -> Result<&[u8], TransferFrameDataFieldError> {
        match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => Ok(&self.buffer[transfer_frame_data_field_header_length..]),
            Err(transfer_frame_data_field_error) => Err(transfer_frame_data_field_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn transfer_frame_data_field_header_mut(&mut self) -> Result<TransferFrameDataFieldHeaderMut<'_>, TransferFrameDataFieldError> {
        let transfer_frame_data_field_header_start = 0usize;
        let transfer_frame_data_field_header_end = match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => transfer_frame_data_field_header_start + transfer_frame_data_field_header_length,
            Err(transfer_frame_data_field_error) => return Err(transfer_frame_data_field_error),
        };

        match TransferFrameDataFieldHeaderMut::new(&mut self.buffer[transfer_frame_data_field_header_start..transfer_frame_data_field_header_end]) {
            Ok(transfer_frame_data_field_header) => Ok(transfer_frame_data_field_header),
            Err(transfer_frame_data_field_header_error) => Err(TransferFrameDataFieldError::TransferFrameDataFieldHeaderError(transfer_frame_data_field_header_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    pub fn transfer_frame_data_zone_mut(&mut self) -> Result<&mut [u8], TransferFrameDataFieldError> {
        match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => Ok(&mut self.buffer[transfer_frame_data_field_header_length..]),
            Err(transfer_frame_data_field_error) => Err(transfer_frame_data_field_error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;

    #[test]
    fn writes_header_and_zone() {
        let mut buffer = [0b0010_0000, 0x00, 0x00, 0x00, 0x00];
        let mut transfer_frame_data_field = match TransferFrameDataFieldMut::new(&mut buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(error) => panic!("{error:?}"),
        };

        match transfer_frame_data_field.transfer_frame_data_field_header_mut() {
            Ok(mut transfer_frame_data_field_header) => {
                transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit);
                assert_eq!(transfer_frame_data_field_header.set_first_header_or_last_valid_octet_pointer(1), Ok(()));
            },
            Err(error) => panic!("{error:?}"),
        }

        match transfer_frame_data_field.transfer_frame_data_zone_mut() {
            Ok(transfer_frame_data_zone) => transfer_frame_data_zone.copy_from_slice(&[0xAA, 0xBB]),
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(transfer_frame_data_field.transfer_frame_data_zone(), Ok(&[0xAA, 0xBB][..]));
        assert_eq!(buffer, [0b0100_0000, 0x00, 0x01, 0xAA, 0xBB]);
    }
}
