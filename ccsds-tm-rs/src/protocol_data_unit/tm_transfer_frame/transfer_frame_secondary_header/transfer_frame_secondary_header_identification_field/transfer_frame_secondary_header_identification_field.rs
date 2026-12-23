use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_VERSION_1;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;

/// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
pub struct TransferFrameSecondaryHeaderIdentificationField<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameSecondaryHeaderIdentificationField<'a> {
    /// CCSDS 132.0-B-3 - 4.1.3.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameSecondaryHeaderIdentificationFieldError> {
        if buffer.len() != TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH {
            return Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn validate(&self) -> Result<(), TransferFrameSecondaryHeaderIdentificationFieldError> {
        if self.transfer_frame_secondary_header_version_number() != TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_VERSION_1 {
            return Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2.2 Transfer Frame Secondary Header Version Number
    pub fn transfer_frame_secondary_header_version_number(&self) -> u8 {
        let mut transfer_frame_secondary_header_version_number = 0u8;

        transfer_frame_secondary_header_version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        transfer_frame_secondary_header_version_number
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2.3 Transfer Frame Secondary Header Length
    pub fn transfer_frame_secondary_header_length(&self) -> u8 {
        let mut transfer_frame_secondary_header_length = 0u8;

        transfer_frame_secondary_header_length |= self.buffer[0] & 0b0011_1111;

        transfer_frame_secondary_header_length
    }


    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationField;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0011_1111];

        let transfer_frame_secondary_header_identification_field = match TransferFrameSecondaryHeaderIdentificationField::new(&buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(_) => panic!("invalid transfer frame secondary header identification field"),
        };

        assert_eq!(transfer_frame_secondary_header_identification_field.transfer_frame_secondary_header_version_number(), 0);
        assert_eq!(transfer_frame_secondary_header_identification_field.transfer_frame_secondary_header_length(), 63);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameSecondaryHeaderIdentificationField::new(&[0u8; 0]), Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidLength)));
        assert!(matches!(TransferFrameSecondaryHeaderIdentificationField::new(&[0u8; 2]), Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [([0b0000_0001], Ok(())), ([0b0100_0001], Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber))];

        for (buffer, expected) in cases {
            match TransferFrameSecondaryHeaderIdentificationField::new(&buffer) {
                Ok(transfer_frame_secondary_header_identification_field) => assert_eq!(transfer_frame_secondary_header_identification_field.validate(), expected),
                Err(_) => panic!("invalid transfer frame secondary header identification field"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH];

        let octets = match TransferFrameSecondaryHeaderIdentificationField::new(&buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field.buffer(),
            Err(transfer_frame_secondary_header_identification_field_error) => panic!("invalid transfer frame secondary header identification field: {:?}", transfer_frame_secondary_header_identification_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_secondary_header_identification_field() {
        let buffer = [0b0011_1111];

        let octets = match TransferFrameSecondaryHeaderIdentificationField::new(&buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field.into_buffer(),
            Err(transfer_frame_secondary_header_identification_field_error) => panic!("invalid transfer frame secondary header identification field: {:?}", transfer_frame_secondary_header_identification_field_error),
        };

        assert_eq!(octets, &[0b0011_1111]);
    }
}
