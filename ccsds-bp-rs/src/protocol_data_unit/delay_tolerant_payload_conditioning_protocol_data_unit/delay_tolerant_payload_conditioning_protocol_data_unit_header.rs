use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::PROTOCOL_DATA_UNIT_TYPE_DATA;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::RESERVED;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::VERSION_NUMBER;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelayTolerantPayloadConditioningProtocolDataUnitHeader {
    pub protocol_data_unit_type: ProtocolDataUnitType,
    pub profile_identifier: u64,
    pub payload_sequence_number: u64,
}

impl DelayTolerantPayloadConditioningProtocolDataUnitHeader {
    /// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
    pub fn new(protocol_data_unit_type: ProtocolDataUnitType, profile_identifier: u64, payload_sequence_number: u64) -> Self {
        Self {
            protocol_data_unit_type,
            profile_identifier,
            payload_sequence_number,
        }
    }

    /// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), DelayTolerantPayloadConditioningProtocolDataUnitError> {
        if buffer.is_empty() {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength);
        }

        let mut version_number = 0u8;
        let mut reserved = 0u8;
        let mut protocol_data_unit_type = 0u8;

        version_number |= (buffer[0] & 0b1100_0000) >> 6;
        reserved |= (buffer[0] & 0b0011_1110) >> 1;
        protocol_data_unit_type |= buffer[0] & 0b0000_0001;

        if version_number != VERSION_NUMBER {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidVersionNumber);
        }

        if reserved != RESERVED {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidReserved);
        }

        let protocol_data_unit_type = if protocol_data_unit_type == PROTOCOL_DATA_UNIT_TYPE_DATA { ProtocolDataUnitType::Data } else { ProtocolDataUnitType::Acknowledgment };

        let profile_identifier_start = 1;

        let (profile_identifier, profile_identifier_length) = match SelfDelimitingNumericValue::decode(&buffer[profile_identifier_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let profile_identifier_end = profile_identifier_start + profile_identifier_length;
        let payload_sequence_number_start = profile_identifier_end;

        let (payload_sequence_number, payload_sequence_number_length) = match SelfDelimitingNumericValue::decode(&buffer[payload_sequence_number_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let payload_sequence_number_end = payload_sequence_number_start + payload_sequence_number_length;

        Ok((Self::new(protocol_data_unit_type, profile_identifier.value, payload_sequence_number.value), payload_sequence_number_end))
    }

    /// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
    pub fn encoded_length(&self) -> usize {
        1 + SelfDelimitingNumericValue::new(self.profile_identifier).encoded_length() + SelfDelimitingNumericValue::new(self.payload_sequence_number).encoded_length()
    }

    /// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, DelayTolerantPayloadConditioningProtocolDataUnitError> {
        if buffer.len() < self.encoded_length() {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength);
        }

        buffer[0] = (VERSION_NUMBER << 6) | (RESERVED << 1) | u8::from(self.protocol_data_unit_type);

        let profile_identifier_start = 1;

        let profile_identifier_length = match SelfDelimitingNumericValue::new(self.profile_identifier).encode(&mut buffer[profile_identifier_start..]) {
            Ok(length) => length,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let profile_identifier_end = profile_identifier_start + profile_identifier_length;
        let payload_sequence_number_start = profile_identifier_end;

        let payload_sequence_number_length = match SelfDelimitingNumericValue::new(self.payload_sequence_number).encode(&mut buffer[payload_sequence_number_start..]) {
            Ok(length) => length,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        Ok(payload_sequence_number_start + payload_sequence_number_length)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;

    #[test]
    fn encodes_and_decodes_a_header() {
        let mut buffer = [0u8; 8];
        let header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, 3, 200);
        let length = header.encode(&mut buffer).unwrap();

        assert_eq!(&buffer[..length], &[0b0000_0001, 3, 0x81, 0x48]);
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(&buffer[..length]), Ok((header, length)));
    }

    #[test]
    fn rejects_an_invalid_version_number() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(&[0b0100_0000, 1, 1]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidVersionNumber));
    }

    #[test]
    fn rejects_an_invalid_reserved() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(&[0b0000_0010, 1, 1]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidReserved));
    }

    #[test]
    fn rejects_a_truncated_header() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(&[]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength));
        assert!(DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(&[0, 1]).is_err());
    }

    #[test]
    fn rejects_a_small_buffer() {
        let mut buffer = [0u8; 2];
        let header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Data, 1, 1);

        assert_eq!(header.encode(&mut buffer), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength));
    }
}
