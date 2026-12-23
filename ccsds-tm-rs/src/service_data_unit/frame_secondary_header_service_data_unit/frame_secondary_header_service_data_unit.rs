use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH;

pub use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

/// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
pub struct FrameSecondaryHeaderServiceDataUnit<'a> {
    buffer: &'a [u8],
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
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn validate(&self) -> Result<(), FrameSecondaryHeaderServiceDataUnitError> {
        let transfer_frame_secondary_header = match TransferFrameSecondaryHeader::new(self.buffer) {
            Ok(transfer_frame_secondary_header) => transfer_frame_secondary_header,
            Err(_) => unreachable!(),
        };

        if let Err(transfer_frame_secondary_header_error) = transfer_frame_secondary_header.validate() {
            return Err(FrameSecondaryHeaderServiceDataUnitError::TransferFrameSecondaryHeaderError(transfer_frame_secondary_header_error));
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH];

        let octets = match FrameSecondaryHeaderServiceDataUnit::new(&buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit.buffer(),
            Err(frame_secondary_header_service_data_unit_error) => panic!("invalid frame secondary header service data unit: {:?}", frame_secondary_header_service_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_frame_secondary_header_service_data_unit() {
        let buffer = [0b0000_0010, 0xAB, 0xCD];

        let octets = match FrameSecondaryHeaderServiceDataUnit::new(&buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit.into_buffer(),
            Err(frame_secondary_header_service_data_unit_error) => panic!("invalid frame secondary header service data unit: {:?}", frame_secondary_header_service_data_unit_error),
        };

        assert_eq!(octets, &[0b0000_0010, 0xAB, 0xCD]);
    }
}
