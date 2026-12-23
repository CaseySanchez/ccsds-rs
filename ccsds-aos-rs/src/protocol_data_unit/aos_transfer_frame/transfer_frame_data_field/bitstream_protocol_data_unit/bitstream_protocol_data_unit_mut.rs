use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeader;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header_mut::BitstreamProtocolDataUnitHeaderMut;

/// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
pub struct BitstreamProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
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

        match BitstreamProtocolDataUnitHeader::new(&self.buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end]) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn bitstream_data_zone(&self) -> &[u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let bitstream_data_zone_end = self.buffer.len();

        &self.buffer[bitstream_data_zone_start..bitstream_data_zone_end]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn bitstream_protocol_data_unit_header_mut(&mut self) -> BitstreamProtocolDataUnitHeaderMut<'_> {
        let bitstream_protocol_data_unit_header_start = 0usize;
        let bitstream_protocol_data_unit_header_end = bitstream_protocol_data_unit_header_start + BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match BitstreamProtocolDataUnitHeaderMut::new(&mut self.buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end]) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn bitstream_data_zone_mut(&mut self) -> &mut [u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let bitstream_data_zone_end = self.buffer.len();

        &mut self.buffer[bitstream_data_zone_start..bitstream_data_zone_end]
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn into_bitstream_protocol_data_unit_header_mut(self) -> BitstreamProtocolDataUnitHeaderMut<'a> {
        let bitstream_protocol_data_unit_header_start = 0usize;
        let bitstream_protocol_data_unit_header_end = bitstream_protocol_data_unit_header_start + BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        let buffer = self.buffer;

        match BitstreamProtocolDataUnitHeaderMut::new(&mut buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end]) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn into_bitstream_data_zone_mut(self) -> &'a mut [u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let buffer = self.buffer;

        let bitstream_data_zone_end = buffer.len();

        &mut buffer[bitstream_data_zone_start..bitstream_data_zone_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut bitstream_protocol_data_unit = match BitstreamProtocolDataUnitMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit) => bitstream_protocol_data_unit,
            Err(bitstream_protocol_data_unit_error) => panic!("invalid bitstream protocol data unit: {:?}", bitstream_protocol_data_unit_error),
        };

        assert_eq!(bitstream_protocol_data_unit.buffer(), &[0u8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        bitstream_protocol_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(bitstream_protocol_data_unit.buffer(), &[0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_bitstream_protocol_data_unit_mut() {
        let mut buffer = [0u8; 4];

        let mut bitstream_protocol_data_unit_header = match BitstreamProtocolDataUnitMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit) => bitstream_protocol_data_unit.into_bitstream_protocol_data_unit_header_mut(),
            Err(bitstream_protocol_data_unit_error) => panic!("invalid bitstream protocol data unit: {:?}", bitstream_protocol_data_unit_error),
        };

        assert_eq!(bitstream_protocol_data_unit_header.set_bitstream_data_pointer(11), Ok(()));

        let bitstream_data_zone = match BitstreamProtocolDataUnitMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit) => bitstream_protocol_data_unit.into_bitstream_data_zone_mut(),
            Err(bitstream_protocol_data_unit_error) => panic!("invalid bitstream protocol data unit: {:?}", bitstream_protocol_data_unit_error),
        };

        bitstream_data_zone.copy_from_slice(&[0xAB, 0xC0]);

        assert_eq!(buffer, [0x00, 0x0B, 0xAB, 0xC0]);
    }
}
