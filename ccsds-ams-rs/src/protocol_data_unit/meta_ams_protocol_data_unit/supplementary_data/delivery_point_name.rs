pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_POINT_NAME_DELIMITER;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_POINT_NAME_SEPARATOR;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ENDPOINT_NAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NULL_CHARACTER;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::TRANSPORT_SERVICE_NAME_LENGTH_MAXIMUM;

/// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryPointName<'a> {
    pub transport_service_name: &'a [u8],
    pub endpoint_name: &'a [u8],
}

impl<'a> DeliveryPointName<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
    pub fn new(transport_service_name: &'a [u8], endpoint_name: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        if transport_service_name.len() > TRANSPORT_SERVICE_NAME_LENGTH_MAXIMUM || !is_name(transport_service_name) || transport_service_name.contains(&DELIVERY_POINT_NAME_SEPARATOR) {
            return Err(SupplementaryDataError::InvalidTransportServiceName);
        }

        if endpoint_name.len() > ENDPOINT_NAME_LENGTH_MAXIMUM || !is_name(endpoint_name) {
            return Err(SupplementaryDataError::InvalidEndpointName);
        }

        Ok(Self {
            transport_service_name,
            endpoint_name,
        })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
    pub fn decode(delivery_point_name: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        let delivery_point_name_separator_index = match delivery_point_name.iter().position(|octet| *octet == DELIVERY_POINT_NAME_SEPARATOR) {
            Some(delivery_point_name_separator_index) => delivery_point_name_separator_index,
            None => return Err(SupplementaryDataError::MissingDeliveryPointNameSeparator),
        };

        let transport_service_name_end = delivery_point_name_separator_index;
        let endpoint_name_start = delivery_point_name_separator_index + 1;

        Self::new(&delivery_point_name[..transport_service_name_end], &delivery_point_name[endpoint_name_start..])
    }

    /// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
    pub fn length(&self) -> usize {
        self.transport_service_name.len() + 1 + self.endpoint_name.len()
    }

    /// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let transport_service_name_start = 0;
        let transport_service_name_end = transport_service_name_start + self.transport_service_name.len();
        let endpoint_name_start = transport_service_name_end + 1;
        let endpoint_name_end = endpoint_name_start + self.endpoint_name.len();

        let delivery_point_name = match buffer.get_mut(transport_service_name_start..endpoint_name_end) {
            Some(delivery_point_name) => delivery_point_name,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        delivery_point_name[transport_service_name_start..transport_service_name_end].copy_from_slice(self.transport_service_name);
        delivery_point_name[transport_service_name_end] = DELIVERY_POINT_NAME_SEPARATOR;
        delivery_point_name[endpoint_name_start..endpoint_name_end].copy_from_slice(self.endpoint_name);

        Ok(endpoint_name_end)
    }
}

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
fn is_name(name: &[u8]) -> bool {
    name.iter().all(|octet| octet.is_ascii() && *octet != NULL_CHARACTER && *octet != DELIVERY_POINT_NAME_DELIMITER)
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;

    #[test]
    fn decodes_and_encodes_delivery_point_name() {
        let delivery_point_name = DeliveryPointName::decode(b"udp=host:5000").unwrap();
        let mut buffer = [0u8; 13];

        assert_eq!(delivery_point_name.transport_service_name, b"udp");
        assert_eq!(delivery_point_name.endpoint_name, b"host:5000");
        assert_eq!(delivery_point_name.length(), 13);
        assert_eq!(delivery_point_name.encode(&mut buffer), Ok(13));
        assert_eq!(&buffer, b"udp=host:5000");
        assert_eq!(delivery_point_name.encode(&mut [0u8; 12]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_names() {
        assert_eq!(DeliveryPointName::decode(b"udp").err(), Some(SupplementaryDataError::MissingDeliveryPointNameSeparator));
        assert_eq!(DeliveryPointName::new(&[b'a'; 16], b"e").err(), Some(SupplementaryDataError::InvalidTransportServiceName));
        assert_eq!(DeliveryPointName::new(&[b'a'; 15], &[b'e'; 64]).err(), Some(SupplementaryDataError::InvalidEndpointName));
        assert_eq!(DeliveryPointName::new(b"t", b"a,b").err(), Some(SupplementaryDataError::InvalidEndpointName));
        assert_eq!(DeliveryPointName::new(&[0x80], b"e").err(), Some(SupplementaryDataError::InvalidTransportServiceName));
        assert!(DeliveryPointName::new(&[b'a'; 15], &[b'e'; 63]).is_ok());
    }
}
