pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector_list::DeliveryVectorList;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NULL_CHARACTER;

/// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactSummary<'a> {
    buffer: &'a [u8],
}

impl<'a> ContactSummary<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let meta_ams_endpoint_name_length = match MetaAmsEndpointName::length(buffer) {
            Ok(meta_ams_endpoint_name_length) => meta_ams_endpoint_name_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        };

        match DeliveryVectorList::length(&buffer[meta_ams_endpoint_name_length..]) {
            Ok(delivery_vector_list_length) => Ok(meta_ams_endpoint_name_length + delivery_vector_list_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        if let Err(supplementary_data_error) = self.meta_ams_endpoint_name().validate() {
            return Err(supplementary_data_error);
        }

        self.delivery_vector_list().validate()
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn meta_ams_endpoint_name(&self) -> MetaAmsEndpointName<'a> {
        let meta_ams_endpoint_name_end = self.meta_ams_endpoint_name_end();
        let meta_ams_endpoint_name_start = 0;

        match MetaAmsEndpointName::new(&self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn delivery_vector_list(&self) -> DeliveryVectorList<'a> {
        let delivery_vector_list_start = self.meta_ams_endpoint_name_end();
        let delivery_vector_list_end = self.buffer.len();

        match DeliveryVectorList::new(&self.buffer[delivery_vector_list_start..delivery_vector_list_end]) {
            Ok(delivery_vector_list) => delivery_vector_list,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn encode(meta_ams_endpoint_name: &[u8], delivery_vector_list: DeliveryVectorList<'_>, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let meta_ams_endpoint_name_end = match MetaAmsEndpointName::encode(meta_ams_endpoint_name, buffer) {
            Ok(meta_ams_endpoint_name_length) => meta_ams_endpoint_name_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        };

        let delivery_vector_list_start = meta_ams_endpoint_name_end;
        let delivery_vector_list_end = delivery_vector_list_start + delivery_vector_list.buffer().len();

        match buffer.get_mut(delivery_vector_list_start..delivery_vector_list_end) {
            Some(field) => field.copy_from_slice(delivery_vector_list.buffer()),
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(delivery_vector_list_end)
    }

    fn meta_ams_endpoint_name_end(&self) -> usize {
        match self.buffer.iter().position(|octet| *octet == NULL_CHARACTER) {
            Some(null_character_index) => null_character_index + 1,
            None => self.buffer.len(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn into_meta_ams_endpoint_name(self) -> MetaAmsEndpointName<'a> {
        let meta_ams_endpoint_name_end = self.meta_ams_endpoint_name_end();
        let meta_ams_endpoint_name_start = 0;

        match MetaAmsEndpointName::new(&self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn into_delivery_vector_list(self) -> DeliveryVectorList<'a> {
        let delivery_vector_list_start = self.meta_ams_endpoint_name_end();
        let delivery_vector_list_end = self.buffer.len();

        match DeliveryVectorList::new(&self.buffer[delivery_vector_list_start..delivery_vector_list_end]) {
            Ok(delivery_vector_list) => delivery_vector_list,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector_list::DeliveryVectorList;

    #[test]
    fn encodes_and_reads_contact_summary() {
        let delivery_vector_list = DeliveryVectorList::new(b"\x01\x11a=b\0").unwrap();
        let mut buffer = [0u8; 16];
        let length = ContactSummary::encode(b"m", delivery_vector_list, &mut buffer).unwrap();
        let contact_summary = ContactSummary::new(&buffer[..length]).unwrap();

        assert_eq!(&buffer[..length], b"m\0\x01\x11a=b\0");
        assert_eq!(contact_summary.meta_ams_endpoint_name().meta_ams_endpoint_name(), b"m");
        assert_eq!(contact_summary.delivery_vector_list(), delivery_vector_list);
        assert_eq!(contact_summary.validate(), Ok(()));
    }

    #[test]
    fn rejects_malformed_contact_summaries() {
        assert_eq!(ContactSummary::new(b"m").err(), Some(SupplementaryDataError::MissingNullCharacter));
        assert_eq!(ContactSummary::new(b"m\0").err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ContactSummary::new(b"m\0\x00\x00").err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ContactSummary::new(b"\x80\0\x00").unwrap().validate(), Err(SupplementaryDataError::InvalidCharacter));
    }

    #[test]
    fn returns_buffer() {
        let buffer = *b"m\0\x00";

        assert_eq!(ContactSummary::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_contact_summary() {
        let buffer = *b"m\0\x01\x11a=b\0";
        let meta_ams_endpoint_name = ContactSummary::new(&buffer).unwrap().into_meta_ams_endpoint_name();
        let delivery_vector_list = ContactSummary::new(&buffer).unwrap().into_delivery_vector_list();

        assert_eq!(meta_ams_endpoint_name.buffer(), b"m\0");
        assert_eq!(delivery_vector_list.buffer(), b"\x01\x11a=b\0");
    }
}
