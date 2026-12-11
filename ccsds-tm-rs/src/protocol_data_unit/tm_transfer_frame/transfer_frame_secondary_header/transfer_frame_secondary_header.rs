use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationField;

/// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
pub struct TransferFrameSecondaryHeader<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TransferFrameSecondaryHeader<'a> {
    /// CCSDS 132.0-B-3 - 4.1.3.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameSecondaryHeaderError> {
        if buffer.len() < TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH || buffer.len() > TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH {
            return Err(TransferFrameSecondaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn validate(&self) -> Result<(), TransferFrameSecondaryHeaderError> {
        let transfer_frame_secondary_header_identification_field = self.transfer_frame_secondary_header_identification_field();

        if let Err(transfer_frame_secondary_header_identification_field_error) = transfer_frame_secondary_header_identification_field.validate() {
            return Err(TransferFrameSecondaryHeaderError::TransferFrameSecondaryHeaderIdentificationFieldError(transfer_frame_secondary_header_identification_field_error));
        }

        if usize::from(transfer_frame_secondary_header_identification_field.transfer_frame_secondary_header_length()) + 1 != self.buffer.len() {
            return Err(TransferFrameSecondaryHeaderError::InvalidTransferFrameSecondaryHeaderLength);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn transfer_frame_secondary_header_identification_field(&self) -> TransferFrameSecondaryHeaderIdentificationField<'a> {
        let transfer_frame_secondary_header_identification_field_start = 0usize;
        let transfer_frame_secondary_header_identification_field_end = transfer_frame_secondary_header_identification_field_start + TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

        TransferFrameSecondaryHeaderIdentificationField { buffer: &self.buffer[transfer_frame_secondary_header_identification_field_start..transfer_frame_secondary_header_identification_field_end] }
    }

    /// CCSDS 132.0-B-3 - 4.1.3.3 Transfer Frame Secondary Header Data Field
    pub fn transfer_frame_secondary_header_data_field(&self) -> &[u8] {
        let transfer_frame_secondary_header_data_field_start = TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
        let transfer_frame_secondary_header_data_field_end = self.buffer.len();

        &self.buffer[transfer_frame_secondary_header_data_field_start..transfer_frame_secondary_header_data_field_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0000_0010, 0xAB, 0xCD];

        let transfer_frame_secondary_header = match TransferFrameSecondaryHeader::new(&buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header,
            Err(_) => panic!("invalid transfer frame secondary header"),
        };

        assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_identification_field().transfer_frame_secondary_header_length(), 2);
        assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_data_field(), &[0xAB, 0xCD]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameSecondaryHeader::new(&[0u8; 1]), Err(TransferFrameSecondaryHeaderError::InvalidLength)));
        assert!(matches!(TransferFrameSecondaryHeader::new(&[0u8; 65]), Err(TransferFrameSecondaryHeaderError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0b0000_0010, 0x00, 0x00], Ok(())),
            ([0b0000_0011, 0x00, 0x00], Err(TransferFrameSecondaryHeaderError::InvalidTransferFrameSecondaryHeaderLength)),
            ([0b1000_0010, 0x00, 0x00], Err(TransferFrameSecondaryHeaderError::TransferFrameSecondaryHeaderIdentificationFieldError(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber))),
        ];

        for (buffer, expected) in cases {
            match TransferFrameSecondaryHeader::new(&buffer) {
                Ok(transfer_frame_secondary_header) => assert_eq!(transfer_frame_secondary_header.validate(), expected),
                Err(_) => panic!("invalid transfer frame secondary header"),
            }
        }
    }
}
