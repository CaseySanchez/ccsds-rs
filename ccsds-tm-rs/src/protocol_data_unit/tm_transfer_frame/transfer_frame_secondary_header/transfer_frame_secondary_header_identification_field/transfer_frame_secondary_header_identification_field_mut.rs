use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_VERSION_1;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;

/// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
pub struct TransferFrameSecondaryHeaderIdentificationFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameSecondaryHeaderIdentificationFieldMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.3.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameSecondaryHeaderIdentificationFieldError> {
        if buffer.len() != TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH {
            return Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 132.0-B-3 - 4.1.3.2.2 Transfer Frame Secondary Header Version Number
    pub fn set_transfer_frame_secondary_header_version_number(&mut self, transfer_frame_secondary_header_version_number: u8) -> Result<(), TransferFrameSecondaryHeaderIdentificationFieldError> {
        if transfer_frame_secondary_header_version_number > TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_MAXIMUM {
            return Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= transfer_frame_secondary_header_version_number << 6;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2.3 Transfer Frame Secondary Header Length
    pub fn set_transfer_frame_secondary_header_length(&mut self, transfer_frame_secondary_header_length: u8) -> Result<(), TransferFrameSecondaryHeaderIdentificationFieldError> {
        if transfer_frame_secondary_header_length > TRANSFER_FRAME_SECONDARY_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderLength);
        }

        self.buffer[0] &= !0b0011_1111;
        self.buffer[0] |= transfer_frame_secondary_header_length;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::transfer_frame_secondary_header_identification_field_mut::TransferFrameSecondaryHeaderIdentificationFieldMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 1];

        let mut transfer_frame_secondary_header_identification_field = match TransferFrameSecondaryHeaderIdentificationFieldMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(_) => panic!("invalid transfer frame secondary header identification field"),
        };

        assert_eq!(transfer_frame_secondary_header_identification_field.set_transfer_frame_secondary_header_version_number(0b01), Ok(()));
        assert_eq!(transfer_frame_secondary_header_identification_field.set_transfer_frame_secondary_header_length(0b10_1010), Ok(()));
        assert_eq!(transfer_frame_secondary_header_identification_field.transfer_frame_secondary_header_version_number(), 0b01);
        assert_eq!(transfer_frame_secondary_header_identification_field.transfer_frame_secondary_header_length(), 0b10_1010);
        assert_eq!(transfer_frame_secondary_header_identification_field.validate(), Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber));
        assert_eq!(transfer_frame_secondary_header_identification_field.set_transfer_frame_secondary_header_version_number(0b100), Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber));
        assert_eq!(transfer_frame_secondary_header_identification_field.set_transfer_frame_secondary_header_length(0b100_0000), Err(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderLength));
        assert_eq!(buffer, [0b0110_1010]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH];

        let mut transfer_frame_secondary_header_identification_field = match TransferFrameSecondaryHeaderIdentificationFieldMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(transfer_frame_secondary_header_identification_field_error) => panic!("invalid transfer frame secondary header identification field: {:?}", transfer_frame_secondary_header_identification_field_error),
        };

        assert_eq!(transfer_frame_secondary_header_identification_field.buffer(), &[0u8; TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH]);

        transfer_frame_secondary_header_identification_field.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_secondary_header_identification_field.buffer(), &[0xFF; TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_secondary_header_identification_field_mut() {
        let mut buffer = [0u8; 1];

        let octets = match TransferFrameSecondaryHeaderIdentificationFieldMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field.into_buffer_mut(),
            Err(transfer_frame_secondary_header_identification_field_error) => panic!("invalid transfer frame secondary header identification field: {:?}", transfer_frame_secondary_header_identification_field_error),
        };

        octets.copy_from_slice(&[0b0110_1010]);

        assert_eq!(buffer, [0b0110_1010]);
    }
}
