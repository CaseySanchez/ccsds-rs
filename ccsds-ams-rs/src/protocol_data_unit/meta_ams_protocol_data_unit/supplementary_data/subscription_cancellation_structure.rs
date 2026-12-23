pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionCancellationStructure<'a> {
    buffer: &'a [u8],
}

impl<'a> SubscriptionCancellationStructure<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        if buffer.len() != SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn subject_number(&self) -> i16 {
        let mut subject_number = 0u16;

        subject_number |= (self.buffer[0] as u16) << 8;
        subject_number |= self.buffer[1] as u16;

        subject_number as i16
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn reserved(&self) -> u8 {
        let mut reserved = 0u8;

        reserved |= (self.buffer[2] & 0b1000_0000) >> 7;

        reserved
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn continuum_number(&self) -> u16 {
        let mut continuum_number = 0u16;

        continuum_number |= ((self.buffer[2] & 0b0111_1111) as u16) << 8;
        continuum_number |= self.buffer[3] as u16;

        continuum_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn unit_number(&self) -> u16 {
        let mut unit_number = 0u16;

        unit_number |= (self.buffer[4] as u16) << 8;
        unit_number |= self.buffer[5] as u16;

        unit_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn role_number(&self) -> u8 {
        let mut role_number = 0u8;

        role_number |= self.buffer[6];

        role_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_cancellation_structure::SubscriptionCancellationStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_cancellation_structure_mut::SubscriptionCancellationStructureMut;

    #[test]
    fn reads_each_field() {
        let mut buffer = [0u8; SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH];
        let mut subscription_cancellation_structure_mut = SubscriptionCancellationStructureMut::new(&mut buffer).unwrap();

        subscription_cancellation_structure_mut.set_subject_number(-5);
        assert_eq!(subscription_cancellation_structure_mut.set_reserved(1), Ok(()));
        assert_eq!(subscription_cancellation_structure_mut.set_continuum_number(0x7FFF), Ok(()));
        subscription_cancellation_structure_mut.set_unit_number(0x1234);
        subscription_cancellation_structure_mut.set_role_number(0x56);

        let subscription_cancellation_structure = SubscriptionCancellationStructure::new(&buffer).unwrap();

        assert_eq!(subscription_cancellation_structure.subject_number(), -5);
        assert_eq!(subscription_cancellation_structure.reserved(), 1);
        assert_eq!(subscription_cancellation_structure.continuum_number(), 0x7FFF);
        assert_eq!(subscription_cancellation_structure.unit_number(), 0x1234);
        assert_eq!(subscription_cancellation_structure.role_number(), 0x56);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(SubscriptionCancellationStructure::new(&[0u8; 8]).err(), Some(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH];

        assert_eq!(SubscriptionCancellationStructure::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_buffer_outlives_subscription_cancellation_structure() {
        let buffer = [0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03];
        let subscription_cancellation_structure_buffer = SubscriptionCancellationStructure::new(&buffer).unwrap().into_buffer();

        assert_eq!(subscription_cancellation_structure_buffer, &[0xFF, 0xFB, 0x00, 0x01, 0x00, 0x02, 0x03][..]);
    }
}
