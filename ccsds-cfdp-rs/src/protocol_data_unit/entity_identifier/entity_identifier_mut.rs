pub use crate::protocol_data_unit::entity_identifier::EntityIdentifierError;

use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.4 General
pub struct EntityIdentifierMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> EntityIdentifierMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, EntityIdentifierError> {
        if buffer.len() < ENTITY_IDENTIFIER_MINIMUM_LENGTH || buffer.len() > ENTITY_IDENTIFIER_MAXIMUM_LENGTH {
            return Err(EntityIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_value(&mut self, value: u64) -> Result<(), EntityIdentifierError> {
        let value_octets = value.to_be_bytes();
        let value_start = value_octets.len() - self.buffer.len();

        if value_octets[..value_start].iter().any(|octet| *octet != 0) {
            return Err(EntityIdentifierError::InvalidValue);
        }

        self.buffer.copy_from_slice(&value_octets[value_start..]);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::entity_identifier::EntityIdentifierError;
    use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let entity_identifier = EntityIdentifierMut::new(&mut buffer).unwrap();

        assert_eq!(entity_identifier.buffer(), &OCTETS);
        assert_eq!(entity_identifier.value(), 0x0102);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(EntityIdentifierMut::new(&mut [0xFF; 1]).unwrap().value(), 0xFF);
        assert_eq!(EntityIdentifierMut::new(&mut [0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(EntityIdentifierMut::new(&mut [0u8; 0]).err(), Some(EntityIdentifierError::InvalidLength));
        assert_eq!(EntityIdentifierMut::new(&mut [0u8; 9]).err(), Some(EntityIdentifierError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut entity_identifier = EntityIdentifierMut::new(&mut buffer).unwrap();

        entity_identifier.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(entity_identifier.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 2];
        let mut entity_identifier = EntityIdentifierMut::new(&mut buffer).unwrap();

        assert_eq!(entity_identifier.set_value(0x1_0000), Err(EntityIdentifierError::InvalidValue));
        assert_eq!(entity_identifier.set_value(0x0102), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = EntityIdentifierMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
