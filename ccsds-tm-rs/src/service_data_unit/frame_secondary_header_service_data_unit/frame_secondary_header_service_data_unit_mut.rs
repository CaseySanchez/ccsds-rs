use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header::TransferFrameSecondaryHeader;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH;

pub use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

/// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
pub struct FrameSecondaryHeaderServiceDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FrameSecondaryHeaderServiceDataUnitMut<'a> {
    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FrameSecondaryHeaderServiceDataUnitError> {
        if buffer.len() < FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH || buffer.len() > FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH {
            return Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit_mut::FrameSecondaryHeaderServiceDataUnitMut;

    #[test]
    fn validates_identification_field() {
        let mut buffer = [0b0000_0010, 0xAB, 0xCD];

        match FrameSecondaryHeaderServiceDataUnitMut::new(&mut buffer) {
            Ok(frame_secondary_header_service_data_unit) => {
                assert_eq!(frame_secondary_header_service_data_unit.buffer.len(), 3);
                assert_eq!(frame_secondary_header_service_data_unit.validate(), Ok(()));
            },
            Err(_) => panic!("invalid frame secondary header service data unit"),
        }

        let mut mismatched = [0b0000_0011, 0xAB, 0xCD];

        match FrameSecondaryHeaderServiceDataUnitMut::new(&mut mismatched) {
            Ok(frame_secondary_header_service_data_unit) => assert_eq!(frame_secondary_header_service_data_unit.validate(), Err(FrameSecondaryHeaderServiceDataUnitError::TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError::InvalidTransferFrameSecondaryHeaderLength))),
            Err(_) => panic!("invalid frame secondary header service data unit"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(FrameSecondaryHeaderServiceDataUnitMut::new(&mut [0u8; 1]), Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength)));
        assert!(matches!(FrameSecondaryHeaderServiceDataUnitMut::new(&mut [0u8; 65]), Err(FrameSecondaryHeaderServiceDataUnitError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH];

        let mut frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnitMut::new(&mut buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => panic!("invalid frame secondary header service data unit: {:?}", frame_secondary_header_service_data_unit_error),
        };

        assert_eq!(frame_secondary_header_service_data_unit.buffer(), &[0u8; FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH]);

        frame_secondary_header_service_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(frame_secondary_header_service_data_unit.buffer(), &[0xFF; FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH]);
        assert_eq!(buffer, [0xFF; FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_frame_secondary_header_service_data_unit_mut() {
        let mut buffer = [0u8; 3];

        let octets = match FrameSecondaryHeaderServiceDataUnitMut::new(&mut buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit.into_buffer_mut(),
            Err(frame_secondary_header_service_data_unit_error) => panic!("invalid frame secondary header service data unit: {:?}", frame_secondary_header_service_data_unit_error),
        };

        octets.copy_from_slice(&[0b0000_0010, 0x12, 0x34]);

        assert_eq!(buffer, [0b0000_0010, 0x12, 0x34]);
    }
}
