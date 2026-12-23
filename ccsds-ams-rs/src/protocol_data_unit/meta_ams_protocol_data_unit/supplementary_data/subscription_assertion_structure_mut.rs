pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::CONTINUUM_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_VECTOR_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::PRIORITY_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::RESERVED_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub struct SubscriptionAssertionStructureMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> SubscriptionAssertionStructureMut<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SupplementaryDataError> {
        if buffer.len() != SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_subject_number(&mut self, subject_number: i16) {
        let subject_number = subject_number as u16;

        self.buffer[0] = (subject_number >> 8) as u8;
        self.buffer[1] = subject_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_reserved(&mut self, reserved: u8) -> Result<(), SupplementaryDataError> {
        if reserved > RESERVED_MAXIMUM {
            return Err(SupplementaryDataError::InvalidReserved);
        }

        self.buffer[2] &= !0b1000_0000;
        self.buffer[2] |= (reserved << 7) & 0b1000_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_continuum_number(&mut self, continuum_number: u16) -> Result<(), SupplementaryDataError> {
        if continuum_number > CONTINUUM_NUMBER_MAXIMUM {
            return Err(SupplementaryDataError::InvalidContinuumNumber);
        }

        self.buffer[2] &= !0b0111_1111;
        self.buffer[2] |= ((continuum_number >> 8) as u8) & 0b0111_1111;
        self.buffer[3] = continuum_number as u8;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_unit_number(&mut self, unit_number: u16) {
        self.buffer[4] = (unit_number >> 8) as u8;
        self.buffer[5] = unit_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_role_number(&mut self, role_number: u8) {
        self.buffer[6] = role_number;
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_delivery_vector_number(&mut self, delivery_vector_number: u8) -> Result<(), SupplementaryDataError> {
        if delivery_vector_number > DELIVERY_VECTOR_NUMBER_MAXIMUM {
            return Err(SupplementaryDataError::InvalidDeliveryVectorNumber);
        }

        self.buffer[7] &= !0b1111_0000;
        self.buffer[7] |= (delivery_vector_number << 4) & 0b1111_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_priority(&mut self, priority: u8) -> Result<(), SupplementaryDataError> {
        if priority > PRIORITY_MAXIMUM {
            return Err(SupplementaryDataError::InvalidPriority);
        }

        self.buffer[7] &= !0b0000_1111;
        self.buffer[7] |= priority & 0b0000_1111;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn set_flow_label(&mut self, flow_label: u8) {
        self.buffer[8] = flow_label;
    }

    /// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure_mut::SubscriptionAssertionStructureMut;

    #[test]
    fn writes_each_field() {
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

        assert_eq!(subscription_assertion_structure_mut.subject_number(), -5);
        assert_eq!(subscription_assertion_structure_mut.reserved(), 1);
        assert_eq!(subscription_assertion_structure_mut.continuum_number(), 0x7FFF);
        assert_eq!(subscription_assertion_structure_mut.unit_number(), 0x1234);
        assert_eq!(subscription_assertion_structure_mut.role_number(), 0x56);
        assert_eq!(subscription_assertion_structure_mut.delivery_vector_number(), 0b1010);
        assert_eq!(subscription_assertion_structure_mut.priority(), 0b0101);
        assert_eq!(subscription_assertion_structure_mut.flow_label(), 0x9A);
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 10];

        assert_eq!(SubscriptionAssertionStructureMut::new(&mut buffer).err(), Some(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn rejects_out_of_range_values() {
        let mut buffer = [0u8; SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH];
        let mut subscription_assertion_structure_mut = SubscriptionAssertionStructureMut::new(&mut buffer).unwrap();

        assert_eq!(subscription_assertion_structure_mut.set_reserved(2), Err(SupplementaryDataError::InvalidReserved));
        assert_eq!(subscription_assertion_structure_mut.set_continuum_number(0x8000), Err(SupplementaryDataError::InvalidContinuumNumber));
        assert_eq!(subscription_assertion_structure_mut.set_delivery_vector_number(16), Err(SupplementaryDataError::InvalidDeliveryVectorNumber));
        assert_eq!(subscription_assertion_structure_mut.set_priority(16), Err(SupplementaryDataError::InvalidPriority));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0u8; SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH];
        let expected = buffer;
        let mut subscription_assertion_structure_mut = SubscriptionAssertionStructureMut::new(&mut buffer).unwrap();

        assert_eq!(subscription_assertion_structure_mut.buffer(), &expected[..]);

        subscription_assertion_structure_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(subscription_assertion_structure_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_buffer_mut_outlives_subscription_assertion_structure_mut() {
        let mut buffer = [0u8; SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH];
        let subscription_assertion_structure_buffer = SubscriptionAssertionStructureMut::new(&mut buffer).unwrap().into_buffer_mut();

        subscription_assertion_structure_buffer.copy_from_slice(&[0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06]);

        assert_eq!(buffer, [0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06]);
    }
}
