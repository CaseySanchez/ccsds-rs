use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationField;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::transfer_frame_secondary_header_identification_field_mut::TransferFrameSecondaryHeaderIdentificationFieldMut;

/// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
pub struct TransferFrameSecondaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameSecondaryHeaderMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.3.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameSecondaryHeaderError> {
        if buffer.len() < TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH || buffer.len() > TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH {
            return Err(TransferFrameSecondaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.3 Transfer Frame Secondary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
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
    pub fn transfer_frame_secondary_header_identification_field(&self) -> TransferFrameSecondaryHeaderIdentificationField<'_> {
        let transfer_frame_secondary_header_identification_field_start = 0usize;
        let transfer_frame_secondary_header_identification_field_end = transfer_frame_secondary_header_identification_field_start + TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

        match TransferFrameSecondaryHeaderIdentificationField::new(&self.buffer[transfer_frame_secondary_header_identification_field_start..transfer_frame_secondary_header_identification_field_end]) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3.3 Transfer Frame Secondary Header Data Field
    pub fn transfer_frame_secondary_header_data_field(&self) -> &[u8] {
        let transfer_frame_secondary_header_data_field_start = TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
        let transfer_frame_secondary_header_data_field_end = self.buffer.len();

        &self.buffer[transfer_frame_secondary_header_data_field_start..transfer_frame_secondary_header_data_field_end]
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn transfer_frame_secondary_header_identification_field_mut(&mut self) -> TransferFrameSecondaryHeaderIdentificationFieldMut<'_> {
        let transfer_frame_secondary_header_identification_field_start = 0usize;
        let transfer_frame_secondary_header_identification_field_end = transfer_frame_secondary_header_identification_field_start + TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

        match TransferFrameSecondaryHeaderIdentificationFieldMut::new(&mut self.buffer[transfer_frame_secondary_header_identification_field_start..transfer_frame_secondary_header_identification_field_end]) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3.3 Transfer Frame Secondary Header Data Field
    pub fn transfer_frame_secondary_header_data_field_mut(&mut self) -> &mut [u8] {
        let transfer_frame_secondary_header_data_field_start = TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
        let transfer_frame_secondary_header_data_field_end = self.buffer.len();

        &mut self.buffer[transfer_frame_secondary_header_data_field_start..transfer_frame_secondary_header_data_field_end]
    }

    /// CCSDS 132.0-B-3 - 4.1.3.2 Transfer Frame Secondary Header Identification Field
    pub fn into_transfer_frame_secondary_header_identification_field_mut(self) -> TransferFrameSecondaryHeaderIdentificationFieldMut<'a> {
        let transfer_frame_secondary_header_identification_field_start = 0usize;
        let transfer_frame_secondary_header_identification_field_end = transfer_frame_secondary_header_identification_field_start + TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;

        let buffer = self.buffer;

        match TransferFrameSecondaryHeaderIdentificationFieldMut::new(&mut buffer[transfer_frame_secondary_header_identification_field_start..transfer_frame_secondary_header_identification_field_end]) {
            Ok(transfer_frame_secondary_header_identification_field) => transfer_frame_secondary_header_identification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.3.3 Transfer Frame Secondary Header Data Field
    pub fn into_transfer_frame_secondary_header_data_field_mut(self) -> &'a mut [u8] {
        let transfer_frame_secondary_header_data_field_start = TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH;
        let buffer = self.buffer;

        let transfer_frame_secondary_header_data_field_end = buffer.len();

        &mut buffer[transfer_frame_secondary_header_data_field_start..transfer_frame_secondary_header_data_field_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_mut::TransferFrameSecondaryHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 3];

        let mut transfer_frame_secondary_header = match TransferFrameSecondaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header,
            Err(_) => panic!("invalid transfer frame secondary header"),
        };

        assert_eq!(transfer_frame_secondary_header.validate(), Err(TransferFrameSecondaryHeaderError::InvalidTransferFrameSecondaryHeaderLength));
        assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_identification_field_mut().set_transfer_frame_secondary_header_length(2), Ok(()));
        transfer_frame_secondary_header.transfer_frame_secondary_header_data_field_mut().copy_from_slice(&[0xAB, 0xCD]);
        assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_identification_field().transfer_frame_secondary_header_length(), 2);
        assert_eq!(transfer_frame_secondary_header.transfer_frame_secondary_header_data_field(), &[0xAB, 0xCD]);
        assert_eq!(transfer_frame_secondary_header.validate(), Ok(()));
        assert_eq!(buffer, [0b0000_0010, 0xAB, 0xCD]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameSecondaryHeaderMut::new(&mut [0u8; 1]), Err(TransferFrameSecondaryHeaderError::InvalidLength)));
        assert!(matches!(TransferFrameSecondaryHeaderMut::new(&mut [0u8; 65]), Err(TransferFrameSecondaryHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH];

        let mut transfer_frame_secondary_header = match TransferFrameSecondaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header,
            Err(transfer_frame_secondary_header_error) => panic!("invalid transfer frame secondary header: {:?}", transfer_frame_secondary_header_error),
        };

        assert_eq!(transfer_frame_secondary_header.buffer(), &[0u8; TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH]);

        transfer_frame_secondary_header.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_secondary_header.buffer(), &[0xFF; TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_secondary_header_mut() {
        let mut buffer = [0u8; 3];

        let mut transfer_frame_secondary_header_identification_field = match TransferFrameSecondaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header.into_transfer_frame_secondary_header_identification_field_mut(),
            Err(transfer_frame_secondary_header_error) => panic!("invalid transfer frame secondary header: {:?}", transfer_frame_secondary_header_error),
        };

        assert_eq!(transfer_frame_secondary_header_identification_field.set_transfer_frame_secondary_header_length(2), Ok(()));
        assert_eq!(buffer, [0b0000_0010, 0x00, 0x00]);

        let transfer_frame_secondary_header_data_field = match TransferFrameSecondaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header.into_transfer_frame_secondary_header_data_field_mut(),
            Err(transfer_frame_secondary_header_error) => panic!("invalid transfer frame secondary header: {:?}", transfer_frame_secondary_header_error),
        };

        transfer_frame_secondary_header_data_field.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0b0000_0010, 0xAB, 0xCD]);
    }
}
