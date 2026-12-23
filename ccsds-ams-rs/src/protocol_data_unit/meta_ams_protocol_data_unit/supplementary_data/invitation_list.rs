pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_assertion_structure::InvitationAssertionStructure;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::INVITATION_ASSERTION_STRUCTURE_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_ASSERTION_STRUCTURES_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvitationList<'a> {
    buffer: &'a [u8],
}

impl<'a> InvitationList<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let mut number_of_assertion_structures = 0u16;

        match buffer.get(..NUMBER_OF_ASSERTION_STRUCTURES_LENGTH) {
            Some(field) => {
                number_of_assertion_structures |= (field[0] as u16) << 8;
                number_of_assertion_structures |= field[1] as u16;
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let length = NUMBER_OF_ASSERTION_STRUCTURES_LENGTH + usize::from(number_of_assertion_structures) * INVITATION_ASSERTION_STRUCTURE_LENGTH;

        if buffer.len() < length {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn number_of_assertion_structures(&self) -> u16 {
        let mut number_of_assertion_structures = 0u16;

        number_of_assertion_structures |= (self.buffer[0] as u16) << 8;
        number_of_assertion_structures |= self.buffer[1] as u16;

        number_of_assertion_structures
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn invitation_assertion_structures(&self) -> impl Iterator<Item = InvitationAssertionStructure<'a>> {
        let invitation_assertion_structures_start = NUMBER_OF_ASSERTION_STRUCTURES_LENGTH;
        let invitation_assertion_structures_end = self.buffer.len();

        self.buffer[invitation_assertion_structures_start..invitation_assertion_structures_end].chunks_exact(INVITATION_ASSERTION_STRUCTURE_LENGTH).map(|invitation_assertion_structure| match InvitationAssertionStructure::new(invitation_assertion_structure) {
            Ok(invitation_assertion_structure) => invitation_assertion_structure,
            Err(_) => unreachable!(),
        })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn encode(invitation_assertion_structures: &[InvitationAssertionStructure<'_>], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let number_of_assertion_structures = match u16::try_from(invitation_assertion_structures.len()) {
            Ok(number_of_assertion_structures) => number_of_assertion_structures,
            Err(_) => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };

        let length = NUMBER_OF_ASSERTION_STRUCTURES_LENGTH + invitation_assertion_structures.len() * INVITATION_ASSERTION_STRUCTURE_LENGTH;

        let field = match buffer.get_mut(..length) {
            Some(field) => field,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        field[0] = (number_of_assertion_structures >> 8) as u8;
        field[1] = number_of_assertion_structures as u8;

        for (destination, invitation_assertion_structure) in field[NUMBER_OF_ASSERTION_STRUCTURES_LENGTH..].chunks_exact_mut(INVITATION_ASSERTION_STRUCTURE_LENGTH).zip(invitation_assertion_structures) {
            destination.copy_from_slice(invitation_assertion_structure.buffer());
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.13 Invitation List
    pub fn into_invitation_assertion_structures(self) -> impl Iterator<Item = InvitationAssertionStructure<'a>> {
        let invitation_assertion_structures_start = NUMBER_OF_ASSERTION_STRUCTURES_LENGTH;
        let invitation_assertion_structures_end = self.buffer.len();

        self.buffer[invitation_assertion_structures_start..invitation_assertion_structures_end].chunks_exact(INVITATION_ASSERTION_STRUCTURE_LENGTH).map(|invitation_assertion_structure| match InvitationAssertionStructure::new(invitation_assertion_structure) {
            Ok(invitation_assertion_structure) => invitation_assertion_structure,
            Err(_) => unreachable!(),
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_assertion_structure::InvitationAssertionStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_list::InvitationList;

    #[test]
    fn encodes_and_reads_invitation_list() {
        let first = [0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06];
        let second = [0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let invitation_assertion_structures = [InvitationAssertionStructure::new(&first).unwrap(), InvitationAssertionStructure::new(&second).unwrap()];
        let mut buffer = [0u8; 20];
        let length = InvitationList::encode(&invitation_assertion_structures, &mut buffer).unwrap();
        let invitation_list = InvitationList::new(&buffer[..length]).unwrap();
        let mut iterator = invitation_list.invitation_assertion_structures();

        assert_eq!(length, 20);
        assert_eq!(invitation_list.number_of_assertion_structures(), 2);
        assert_eq!(iterator.next().unwrap().subject_number(), -5);
        assert_eq!(iterator.next().unwrap().subject_number(), 7);
        assert!(iterator.next().is_none());
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(InvitationList::new(&[0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(InvitationList::new(&[0, 1, 0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(InvitationList::new(&[0, 0, 0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(InvitationList::encode(&[], &mut [0u8; 1]), Err(SupplementaryDataError::InvalidLength));
        assert!(InvitationList::new(&[0, 0]).is_ok());
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; 2];

        assert_eq!(InvitationList::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_invitation_list() {
        let buffer = [0x00, 0x02, 0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut invitation_assertion_structures = InvitationList::new(&buffer).unwrap().into_invitation_assertion_structures();

        assert_eq!(invitation_assertion_structures.next().unwrap().buffer(), &[0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06][..]);
        assert_eq!(invitation_assertion_structures.next().unwrap().buffer(), &[0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..]);
        assert!(invitation_assertion_structures.next().is_none());
    }
}
