use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeader;

/// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
pub struct MultiplexingProtocolDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> MultiplexingProtocolDataUnit<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn new(buffer: &'a [u8]) -> Result<Self, MultiplexingProtocolDataUnitError> {
        if buffer.len() < MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(MultiplexingProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn multiplexing_protocol_data_unit_header(&self) -> MultiplexingProtocolDataUnitHeader<'a> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match MultiplexingProtocolDataUnitHeader::new(&self.buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end]) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn multiplexing_protocol_data_unit_packet_zone(&self) -> &'a [u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let multiplexing_protocol_data_unit_packet_zone_end = self.buffer.len();

        &self.buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn into_multiplexing_protocol_data_unit_header(self) -> MultiplexingProtocolDataUnitHeader<'a> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match MultiplexingProtocolDataUnitHeader::new(&self.buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end]) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn into_multiplexing_protocol_data_unit_packet_zone(self) -> &'a [u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let multiplexing_protocol_data_unit_packet_zone_end = self.buffer.len();

        &self.buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnit;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

    #[test]
    fn decodes_fields() {
        let buffer = [0x00, 0x01, 0xAA, 0xBB];

        match MultiplexingProtocolDataUnit::new(&buffer) {
            Ok(multiplexing_protocol_data_unit) => {
                assert_eq!(multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_header().first_header_pointer(), 1);
                assert_eq!(multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_packet_zone(), &[0xAA, 0xBB]);
            },
            Err(_) => panic!("invalid multiplexing protocol data unit"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(MultiplexingProtocolDataUnit::new(&[0u8; 1]), Err(MultiplexingProtocolDataUnitError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match MultiplexingProtocolDataUnit::new(&buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.buffer(),
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_multiplexing_protocol_data_unit() {
        let buffer = [0x00, 0x01, 0xAA, 0xBB];

        let multiplexing_protocol_data_unit_header = match MultiplexingProtocolDataUnit::new(&buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.into_multiplexing_protocol_data_unit_header(),
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        let multiplexing_protocol_data_unit_packet_zone = match MultiplexingProtocolDataUnit::new(&buffer) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.into_multiplexing_protocol_data_unit_packet_zone(),
            Err(multiplexing_protocol_data_unit_error) => panic!("invalid multiplexing protocol data unit: {:?}", multiplexing_protocol_data_unit_error),
        };

        assert_eq!(multiplexing_protocol_data_unit_header.buffer(), &[0x00, 0x01]);
        assert_eq!(multiplexing_protocol_data_unit_packet_zone, &[0xAA, 0xBB]);
    }
}
