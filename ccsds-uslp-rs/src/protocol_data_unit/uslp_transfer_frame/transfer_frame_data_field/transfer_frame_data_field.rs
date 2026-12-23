use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header::TransferFrameDataFieldHeader;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

/// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameDataField<'a> {
    /// CCSDS 732.1-B-3 - 4.1.4.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameDataFieldError> {
        if buffer.len() < TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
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
    pub fn transfer_frame_data_field_header(&self) -> Result<TransferFrameDataFieldHeader<'a>, TransferFrameDataFieldError> {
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
    pub fn transfer_frame_data_zone(&self) -> Result<&'a [u8], TransferFrameDataFieldError> {
        match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => {
                let transfer_frame_data_field_header_start = 0usize;
                let transfer_frame_data_field_header_end = transfer_frame_data_field_header_start + transfer_frame_data_field_header_length;
                let transfer_frame_data_zone_start = transfer_frame_data_field_header_end;
                let transfer_frame_data_zone_end = self.buffer.len();

                Ok(&self.buffer[transfer_frame_data_zone_start..transfer_frame_data_zone_end])
            },
            Err(transfer_frame_data_field_error) => Err(transfer_frame_data_field_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn into_transfer_frame_data_field_header(self) -> Result<TransferFrameDataFieldHeader<'a>, TransferFrameDataFieldError> {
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
    pub fn into_transfer_frame_data_zone(self) -> Result<&'a [u8], TransferFrameDataFieldError> {
        match self.transfer_frame_data_field_header_length() {
            Ok(transfer_frame_data_field_header_length) => {
                let transfer_frame_data_field_header_start = 0usize;
                let transfer_frame_data_field_header_end = transfer_frame_data_field_header_start + transfer_frame_data_field_header_length;
                let transfer_frame_data_zone_start = transfer_frame_data_field_header_end;
                let transfer_frame_data_zone_end = self.buffer.len();

                Ok(&self.buffer[transfer_frame_data_zone_start..transfer_frame_data_zone_end])
            },
            Err(transfer_frame_data_field_error) => Err(transfer_frame_data_field_error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;

    #[test]
    fn splits_header_and_zone() {
        let buffer = [0b0000_0000, 0x00, 0x01, 0xAA, 0xBB];

        let transfer_frame_data_field = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(error) => panic!("{error:?}"),
        };

        match transfer_frame_data_field.transfer_frame_data_field_header() {
            Ok(transfer_frame_data_field_header) => {
                assert_eq!(transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules(), TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames);
                assert_eq!(transfer_frame_data_field_header.first_header_or_last_valid_octet_pointer(), Some(1));
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(transfer_frame_data_field.transfer_frame_data_zone(), Ok(&buffer[3..]));

        let buffer = [0b1110_0000, 0xAA];

        assert_eq!(TransferFrameDataField { buffer: &buffer }.transfer_frame_data_zone(), Ok(&buffer[1..]));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(TransferFrameDataField::new(&[]), Err(TransferFrameDataFieldError::InvalidLength)));
        assert_eq!(TransferFrameDataField { buffer: &[0x00, 0x00] }.transfer_frame_data_zone(), Err(TransferFrameDataFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM];

        let octets = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.buffer(),
            Err(transfer_frame_data_field_error) => panic!("invalid transfer frame data field: {:?}", transfer_frame_data_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_data_field() {
        let buffer = [0b0000_0000, 0x00, 0x01, 0xAA, 0xBB];

        let transfer_frame_data_field_header = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_transfer_frame_data_field_header(),
            Err(error) => panic!("{error:?}"),
        };

        match transfer_frame_data_field_header {
            Ok(transfer_frame_data_field_header) => assert_eq!(transfer_frame_data_field_header.buffer(), &buffer[..3]),
            Err(error) => panic!("{error:?}"),
        }

        let transfer_frame_data_zone = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_transfer_frame_data_zone(),
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_data_zone, Ok(&buffer[3..]));

        let buffer = [0x00, 0x00];

        let transfer_frame_data_field_header = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_transfer_frame_data_field_header(),
            Err(error) => panic!("{error:?}"),
        };

        assert!(matches!(transfer_frame_data_field_header, Err(TransferFrameDataFieldError::InvalidLength)));

        let transfer_frame_data_zone = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_transfer_frame_data_zone(),
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_data_zone, Err(TransferFrameDataFieldError::InvalidLength));
    }
}
