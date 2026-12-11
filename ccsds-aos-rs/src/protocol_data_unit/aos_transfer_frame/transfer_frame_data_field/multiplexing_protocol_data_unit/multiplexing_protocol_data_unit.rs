use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeader;

/// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
pub struct MultiplexingProtocolDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> MultiplexingProtocolDataUnit<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn new(buffer: &'a [u8]) -> Result<Self, MultiplexingProtocolDataUnitError> {
        if buffer.len() < MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(MultiplexingProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn multiplexing_protocol_data_unit_header(&self) -> MultiplexingProtocolDataUnitHeader<'_> {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        MultiplexingProtocolDataUnitHeader { buffer: &self.buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end] }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    pub fn multiplexing_protocol_data_unit_packet_zone(&self) -> &[u8] {
        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        &self.buffer[multiplexing_protocol_data_unit_packet_zone_start..]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnit;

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
}
