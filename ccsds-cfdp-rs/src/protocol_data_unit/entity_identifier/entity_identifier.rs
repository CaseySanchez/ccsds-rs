pub use crate::protocol_data_unit::entity_identifier::EntityIdentifierError;

use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.4 General
pub struct EntityIdentifier<'a> {
    buffer: &'a [u8],
}

impl<'a> EntityIdentifier<'a> {
    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, EntityIdentifierError> {
        if buffer.len() < ENTITY_IDENTIFIER_MINIMUM_LENGTH || buffer.len() > ENTITY_IDENTIFIER_MAXIMUM_LENGTH {
            return Err(EntityIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn value(&self) -> u64 {
        let mut value = 0u64;

        for octet in self.buffer.iter() {
            value <<= 8;
            value |= u64::from(*octet);
        }

        value
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::entity_identifier::EntityIdentifierError;
    use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let entity_identifier = EntityIdentifier::new(&buffer).unwrap();

        assert_eq!(entity_identifier.buffer(), &OCTETS);
        assert_eq!(entity_identifier.value(), 0x0102);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(EntityIdentifier::new(&[0xFF; 1]).unwrap().value(), 0xFF);
        assert_eq!(EntityIdentifier::new(&[0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(EntityIdentifier::new(&[0u8; 0]).err(), Some(EntityIdentifierError::InvalidLength));
        assert_eq!(EntityIdentifier::new(&[0u8; 9]).err(), Some(EntityIdentifierError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = EntityIdentifier::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
