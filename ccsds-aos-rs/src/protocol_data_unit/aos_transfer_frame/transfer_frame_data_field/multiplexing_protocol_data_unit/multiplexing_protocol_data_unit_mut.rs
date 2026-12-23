use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeader;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header_mut::MultiplexingProtocolDataUnitHeaderMut;

/// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
pub struct MultiplexingProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MultiplexingProtocolDataUnitMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MultiplexingProtocolDataUnitError> {
        if buffer.len() < MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(MultiplexingProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn multiplexing_protocol_data_unit_header(&self) -> MultiplexingProtocolDataUnitHeader<'_> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match MultiplexingProtocolDataUnitHeader::new(&self.buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end]) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn multiplexing_protocol_data_unit_packet_zone(&self) -> &[u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let multiplexing_protocol_data_unit_packet_zone_end = self.buffer.len();

        &self.buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn multiplexing_protocol_data_unit_header_mut(&mut self) -> MultiplexingProtocolDataUnitHeaderMut<'_> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match MultiplexingProtocolDataUnitHeaderMut::new(&mut self.buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end]) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn multiplexing_protocol_data_unit_packet_zone_mut(&mut self) -> &mut [u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let multiplexing_protocol_data_unit_packet_zone_end = self.buffer.len();

        &mut self.buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn into_multiplexing_protocol_data_unit_header_mut(self) -> MultiplexingProtocolDataUnitHeaderMut<'a> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        let buffer = self.buffer;

        match MultiplexingProtocolDataUnitHeaderMut::new(&mut buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end]) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn into_multiplexing_protocol_data_unit_packet_zone_mut(self) -> &'a mut [u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let buffer = self.buffer;

        let multiplexing_protocol_data_unit_packet_zone_end = buffer.len();

        &mut buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_mut::MultiplexingProtocolDataUnitMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 5];

        let mut multiplexing_protocol_data_unit = match MultiplexingProtocolDataUnitMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit,
            Err(_) => panic!("invalid multiplexing protocol data unit"),
        };

        multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_header_mut().set_first_header_pointer(1);
        multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_packet_zone_mut().copy_from_slice(&[0xAA, 0xBB, 0xCC]);

        assert_eq!(multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_header().first_header_pointer(), 1);
        assert_eq!(multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_packet_zone(), &[0xAA, 0xBB, 0xCC]);
        assert_eq!(buffer, [0x00, 0x01, 0xAA, 0xBB, 0xCC]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(MultiplexingProtocolDataUnitMut::new(&mut [0u8; 1]), Err(MultiplexingProtocolDataUnitError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut multiplexing_protocol_data_unit = match MultiplexingProtocolDataUnitMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit,
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        assert_eq!(multiplexing_protocol_data_unit.buffer(), &[0u8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        multiplexing_protocol_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(multiplexing_protocol_data_unit.buffer(), &[0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_multiplexing_protocol_data_unit_mut() {
        let mut buffer = [0u8; 5];

        let mut multiplexing_protocol_data_unit_header = match MultiplexingProtocolDataUnitMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.into_multiplexing_protocol_data_unit_header_mut(),
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        multiplexing_protocol_data_unit_header.set_first_header_pointer(1);

        let multiplexing_protocol_data_unit_packet_zone = match MultiplexingProtocolDataUnitMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.into_multiplexing_protocol_data_unit_packet_zone_mut(),
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        multiplexing_protocol_data_unit_packet_zone.copy_from_slice(&[0xAA, 0xBB, 0xCC]);

        assert_eq!(buffer, [0x00, 0x01, 0xAA, 0xBB, 0xCC]);
    }
}
