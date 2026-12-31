use core::convert::Infallible;

use ccsds_io_rs::framing::DataUnitLength;
use ccsds_io_rs::framing::Framing;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header::ProtocolDataUnitHeader;

/// Frames CFDP PDUs in an octet stream by their PDU Data field length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CfdpProtocolDataUnitFraming;

impl Framing for CfdpProtocolDataUnitFraming {
    type Error = Infallible;

    fn minimum_buffer_length(&self) -> usize {
        PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
        let protocol_data_unit_header_buffer = match octets.get(..PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH) {
            Some(protocol_data_unit_header_buffer) => protocol_data_unit_header_buffer,
            None => return Ok(DataUnitLength::Incomplete(PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH)),
        };

        let protocol_data_unit_header = match ProtocolDataUnitHeader::new(protocol_data_unit_header_buffer) {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(_) => unreachable!(),
        };

        Ok(DataUnitLength::Complete(protocol_data_unit_header.header_length() + usize::from(protocol_data_unit_header.protocol_data_unit_data_field_length())))
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::framing::DataUnitLength;
    use ccsds_io_rs::framing::Framing;

    use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit_framing::CfdpProtocolDataUnitFraming;

    #[test]
    fn determines_protocol_data_unit_length() {
        let octets = [0x20, 0x01, 0x02, 0b0001_0010, 0, 0, 0];

        assert_eq!(CfdpProtocolDataUnitFraming.minimum_buffer_length(), 7);
        assert_eq!(CfdpProtocolDataUnitFraming.data_unit_length(&octets[..6]), Ok(DataUnitLength::Incomplete(7)));
        assert_eq!(CfdpProtocolDataUnitFraming.data_unit_length(&octets), Ok(DataUnitLength::Complete(4 + 4 + 3 + 0x0102)));
    }
}
