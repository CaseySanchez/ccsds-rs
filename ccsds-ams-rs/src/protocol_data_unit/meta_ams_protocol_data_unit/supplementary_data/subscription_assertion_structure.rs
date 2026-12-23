pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionAssertionStructure<'a> {
    buffer: &'a [u8],
}

impl<'a> SubscriptionAssertionStructure<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        if buffer.len() != SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn subject_number(&self) -> i16 {
        let mut subject_number = 0u16;

        subject_number |= (self.buffer[0] as u16) << 8;
        subject_number |= self.buffer[1] as u16;

        subject_number as i16
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn reserved(&self) -> u8 {
        let mut reserved = 0u8;

        reserved |= (self.buffer[2] & 0b1000_0000) >> 7;

        reserved
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn continuum_number(&self) -> u16 {
        let mut continuum_number = 0u16;

        continuum_number |= ((self.buffer[2] & 0b0111_1111) as u16) << 8;
        continuum_number |= self.buffer[3] as u16;

        continuum_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn unit_number(&self) -> u16 {
        let mut unit_number = 0u16;

        unit_number |= (self.buffer[4] as u16) << 8;
        unit_number |= self.buffer[5] as u16;

        unit_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn role_number(&self) -> u8 {
        let mut role_number = 0u8;

        role_number |= self.buffer[6];

        role_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn delivery_vector_number(&self) -> u8 {
        let mut delivery_vector_number = 0u8;

        delivery_vector_number |= (self.buffer[7] & 0b1111_0000) >> 4;

        delivery_vector_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn priority(&self) -> u8 {
        let mut priority = 0u8;

        priority |= self.buffer[7] & 0b0000_1111;

        priority
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn flow_label(&self) -> u8 {
        let mut flow_label = 0u8;

        flow_label |= self.buffer[8];

        flow_label
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure::SubscriptionAssertionStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure_mut::SubscriptionAssertionStructureMut;

    #[test]
    fn reads_each_field() {
        let mut buffer = [0u8; SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH];
        let mut subscription_assertion_structure_mut = SubscriptionAssertionStructureMut::new(&mut buffer).unwrap();

        subscription_assertion_structure_mut.set_subject_number(-5);
        assert_eq!(subscription_assertion_structure_mut.set_reserved(1), Ok(()));
        assert_eq!(subscription_assertion_structure_mut.set_continuum_number(0x7FFF), Ok(()));
        subscription_assertion_structure_mut.set_unit_number(0x1234);
        subscription_assertion_structure_mut.set_role_number(0x56);
        assert_eq!(subscription_assertion_structure_mut.set_delivery_vector_number(0b1010), Ok(()));
        assert_eq!(subscription_assertion_structure_mut.set_priority(0b0101), Ok(()));
        subscription_assertion_structure_mut.set_flow_label(0x9A);

        let subscription_assertion_structure = SubscriptionAssertionStructure::new(&buffer).unwrap();

        assert_eq!(subscription_assertion_structure.subject_number(), -5);
        assert_eq!(subscription_assertion_structure.reserved(), 1);
        assert_eq!(subscription_assertion_structure.continuum_number(), 0x7FFF);
        assert_eq!(subscription_assertion_structure.unit_number(), 0x1234);
        assert_eq!(subscription_assertion_structure.role_number(), 0x56);
        assert_eq!(subscription_assertion_structure.delivery_vector_number(), 0b1010);
        assert_eq!(subscription_assertion_structure.priority(), 0b0101);
        assert_eq!(subscription_assertion_structure.flow_label(), 0x9A);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(SubscriptionAssertionStructure::new(&[0u8; 10]).err(), Some(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH];

        assert_eq!(SubscriptionAssertionStructure::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_buffer_outlives_subscription_assertion_structure() {
        let buffer = [0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06];
        let subscription_assertion_structure_buffer = SubscriptionAssertionStructure::new(&buffer).unwrap().into_buffer();

        assert_eq!(subscription_assertion_structure_buffer, &[0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06][..]);
    }
}
