use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeader;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header_mut::BitstreamProtocolDataUnitHeaderMut;

/// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
pub struct BitstreamProtocolDataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> BitstreamProtocolDataUnitMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, BitstreamProtocolDataUnitError> {
        if buffer.len() < BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH || buffer.len() > BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM {
            return Err(BitstreamProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn validate(&self) -> Result<(), BitstreamProtocolDataUnitError> {
        if let Err(bitstream_protocol_data_unit_header_error) = self.bitstream_protocol_data_unit_header().validate() {
            return Err(BitstreamProtocolDataUnitError::BitstreamProtocolDataUnitHeaderError(bitstream_protocol_data_unit_header_error));
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn bitstream_protocol_data_unit_header(&self) -> BitstreamProtocolDataUnitHeader<'_> {
        let bitstream_protocol_data_unit_header_start = 0usize;
        let bitstream_protocol_data_unit_header_end = bitstream_protocol_data_unit_header_start + BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        BitstreamProtocolDataUnitHeader { buffer: &self.buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end] }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn bitstream_data_zone(&self) -> &[u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        &self.buffer[bitstream_data_zone_start..]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn bitstream_protocol_data_unit_header_mut(&mut self) -> BitstreamProtocolDataUnitHeaderMut<'_> {
        let bitstream_protocol_data_unit_header_start = 0usize;
        let bitstream_protocol_data_unit_header_end = bitstream_protocol_data_unit_header_start + BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        BitstreamProtocolDataUnitHeaderMut { buffer: &mut self.buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end] }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn bitstream_data_zone_mut(&mut self) -> &mut [u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        &mut self.buffer[bitstream_data_zone_start..]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_mut::BitstreamProtocolDataUnitMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 4];

        let mut bitstream_protocol_data_unit = match BitstreamProtocolDataUnitMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit) => bitstream_protocol_data_unit,
            Err(_) => panic!("invalid bitstream protocol data unit"),
        };

        assert_eq!(bitstream_protocol_data_unit.bitstream_protocol_data_unit_header_mut().set_bitstream_data_pointer(11), Ok(()));
        bitstream_protocol_data_unit.bitstream_data_zone_mut().copy_from_slice(&[0xAB, 0xC0]);

        assert_eq!(bitstream_protocol_data_unit.bitstream_protocol_data_unit_header().bitstream_data_pointer(), 11);
        assert_eq!(bitstream_protocol_data_unit.bitstream_data_zone(), &[0xAB, 0xC0]);
        assert_eq!(bitstream_protocol_data_unit.validate(), Ok(()));
        assert_eq!(buffer, [0x00, 0x0B, 0xAB, 0xC0]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(BitstreamProtocolDataUnitMut::new(&mut [0u8; 1]), Err(BitstreamProtocolDataUnitError::InvalidLength)));
        assert!(matches!(BitstreamProtocolDataUnitMut::new(&mut [0u8; 2050]), Err(BitstreamProtocolDataUnitError::InvalidLength)));
    }
}
