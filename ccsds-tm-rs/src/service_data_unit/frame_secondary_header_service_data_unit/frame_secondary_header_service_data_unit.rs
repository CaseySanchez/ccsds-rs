use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;

pub use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

/// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
pub struct FrameSecondaryHeaderServiceDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> FrameSecondaryHeaderServiceDataUnit<'a> {
    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn new(buffer: &'a [u8]) -> Result<Self, FrameSecondaryHeaderServiceDataUnitError> {
        if buffer.len() < FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH || buffer.len() > FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH {
            return Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn validate(&self) -> Result<(), FrameSecondaryHeaderServiceDataUnitError> {
        let transfer_frame_secondary_header = TransferFrameSecondaryHeader { buffer: self.buffer };

        if let Err(transfer_frame_secondary_header_error) = transfer_frame_secondary_header.validate() {
            return Err(FrameSecondaryHeaderServiceDataUnitError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;

    #[test]
    fn validates_identification_field() {
        let buffer = [0b0000_0010, 0xAB, 0xCD];

        match FrameSecondaryHeaderServiceDataUnit::new(&buffer) {
            Ok(frame_secondary_header_service_data_unit) => {
                assert_eq!(frame_secondary_header_service_data_unit.buffer.len(), 3);
                assert_eq!(frame_secondary_header_service_data_unit.validate(), Ok(()));
            },
            Err(_) => panic!("invalid frame secondary header service data unit"),
        }

        let mismatched = [0b0000_0011, 0xAB, 0xCD];

        match FrameSecondaryHeaderServiceDataUnit::new(&mismatched) {
            Ok(frame_secondary_header_service_data_unit) => assert_eq!(frame_secondary_header_service_data_unit.validate(), Err(FrameSecondaryHeaderServiceDataUnitError::TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError::InvalidTransferFrameSecondaryHeaderLength))),
            Err(_) => panic!("invalid frame secondary header service data unit"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(FrameSecondaryHeaderServiceDataUnit::new(&[0u8; 1]), Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength)));
        assert!(matches!(FrameSecondaryHeaderServiceDataUnit::new(&[0u8; 65]), Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength)));
    }
}
