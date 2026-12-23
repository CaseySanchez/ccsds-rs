pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_POINT_NAME_DELIMITER;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_VECTOR_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NULL_CHARACTER;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_DELIVERY_POINT_NAMES_MAXIMUM;

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryVector<'a> {
    buffer: &'a [u8],
}

impl<'a> DeliveryVector<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let mut number_of_delivery_point_names = 0u8;

        match buffer.first() {
            Some(octet) => number_of_delivery_point_names |= *octet & 0b0000_1111,
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = 1;

        for index in 0..number_of_delivery_point_names {
            let delimiter = if index + 1 == number_of_delivery_point_names { NULL_CHARACTER } else { DELIVERY_POINT_NAME_DELIMITER };

            let delivery_point_name = match buffer.get(length..) {
                Some(delivery_point_name) => delivery_point_name,
                None => return Err(SupplementaryDataError::InvalidLength),
            };

            match delivery_point_name.iter().position(|octet| *octet == DELIVERY_POINT_NAME_DELIMITER || *octet == NULL_CHARACTER) {
                Some(delimiter_index) if delivery_point_name[delimiter_index] == delimiter => length += delimiter_index + 1,
                Some(_) => return Err(SupplementaryDataError::InvalidNumberOfEntries),
                None => return Err(SupplementaryDataError::MissingNullCharacter),
            }
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        for delivery_point_name in self.delivery_point_names() {
            if let Err(supplementary_data_error) = DeliveryPointName::decode(delivery_point_name) {
                return Err(supplementary_data_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn delivery_vector_number(&self) -> u8 {
        let mut delivery_vector_number = 0u8;

        delivery_vector_number |= (self.buffer[0] & 0b1111_0000) >> 4;

        delivery_vector_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn number_of_delivery_point_names(&self) -> u8 {
        let mut number_of_delivery_point_names = 0u8;

        number_of_delivery_point_names |= self.buffer[0] & 0b0000_1111;

        number_of_delivery_point_names
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn delivery_point_names(&self) -> impl Iterator<Item = &'a [u8]> {
        let delivery_point_names = match self.buffer.get(1..self.buffer.len().saturating_sub(1)) {
            Some(delivery_point_names) if self.number_of_delivery_point_names() > 0 => delivery_point_names,
            _ => &[],
        };

        delivery_point_names.split(|octet| *octet == DELIVERY_POINT_NAME_DELIMITER).take(usize::from(self.number_of_delivery_point_names()))
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn encode(delivery_vector_number: u8, delivery_point_names: &[DeliveryPointName<'_>], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        if delivery_vector_number > DELIVERY_VECTOR_NUMBER_MAXIMUM {
            return Err(SupplementaryDataError::InvalidDeliveryVectorNumber);
        }

        let number_of_delivery_point_names = match u8::try_from(delivery_point_names.len()) {
            Ok(number_of_delivery_point_names) if number_of_delivery_point_names <= NUMBER_OF_DELIVERY_POINT_NAMES_MAXIMUM => number_of_delivery_point_names,
            _ => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };

        match buffer.first_mut() {
            Some(octet) => *octet = (delivery_vector_number << 4) | number_of_delivery_point_names,
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = 1;

        for (index, delivery_point_name) in delivery_point_names.iter().enumerate() {
            let delivery_point_name_start = length;

            let delivery_point_name_field = match buffer.get_mut(delivery_point_name_start..) {
                Some(delivery_point_name_field) => delivery_point_name_field,
                None => return Err(SupplementaryDataError::InvalidLength),
            };

            let delivery_point_name_length = match delivery_point_name.encode(delivery_point_name_field) {
                Ok(delivery_point_name_length) => delivery_point_name_length,
                Err(supplementary_data_error) => return Err(supplementary_data_error),
            };

            let delimiter = if index + 1 == delivery_point_names.len() { NULL_CHARACTER } else { DELIVERY_POINT_NAME_DELIMITER };

            match delivery_point_name_field.get_mut(delivery_point_name_length) {
                Some(octet) => *octet = delimiter,
                None => return Err(SupplementaryDataError::InvalidLength),
            }

            length += delivery_point_name_length + 1;
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    pub fn into_delivery_point_names(self) -> impl Iterator<Item = &'a [u8]> {
        let delivery_point_names = match self.buffer.get(1..self.buffer.len().saturating_sub(1)) {
            Some(delivery_point_names) if self.number_of_delivery_point_names() > 0 => delivery_point_names,
            _ => &[],
        };

        delivery_point_names.split(|octet| *octet == DELIVERY_POINT_NAME_DELIMITER).take(usize::from(self.number_of_delivery_point_names()))
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector::DeliveryVector;

    #[test]
    fn encodes_and_reads_delivery_vector() {
        let delivery_point_names = [DeliveryPointName::decode(b"udp=a:1").unwrap(), DeliveryPointName::decode(b"tcp=b:2").unwrap()];
        let mut buffer = [0u8; 32];
        let length = DeliveryVector::encode(3, &delivery_point_names, &mut buffer).unwrap();

        assert_eq!(&buffer[..length], b"\x32udp=a:1,tcp=b:2\0");

        let delivery_vector = DeliveryVector::new(&buffer[..length]).unwrap();
        let mut names = delivery_vector.delivery_point_names();

        assert_eq!(delivery_vector.delivery_vector_number(), 3);
        assert_eq!(delivery_vector.number_of_delivery_point_names(), 2);
        assert_eq!(names.next(), Some(&b"udp=a:1"[..]));
        assert_eq!(names.next(), Some(&b"tcp=b:2"[..]));
        assert_eq!(names.next(), None);
        assert_eq!(delivery_vector.validate(), Ok(()));
    }

    #[test]
    fn reads_empty_delivery_vector() {
        let delivery_vector = DeliveryVector::new(&[0x10]).unwrap();

        assert_eq!(delivery_vector.delivery_point_names().count(), 0);
        assert_eq!(DeliveryVector::encode(1, &[], &mut [0u8; 1]), Ok(1));
    }

    #[test]
    fn rejects_malformed_delivery_vectors() {
        assert_eq!(DeliveryVector::new(&[]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeliveryVector::new(b"\x02a=b\0").err(), Some(SupplementaryDataError::InvalidNumberOfEntries));
        assert_eq!(DeliveryVector::new(b"\x01a=b,").err(), Some(SupplementaryDataError::InvalidNumberOfEntries));
        assert_eq!(DeliveryVector::new(b"\x01a=b").err(), Some(SupplementaryDataError::MissingNullCharacter));
        assert_eq!(DeliveryVector::new(b"\x01ab\0").unwrap().validate(), Err(SupplementaryDataError::MissingDeliveryPointNameSeparator));
        assert_eq!(DeliveryVector::encode(16, &[], &mut [0u8; 1]), Err(SupplementaryDataError::InvalidDeliveryVectorNumber));
        assert_eq!(DeliveryVector::encode(1, &[DeliveryPointName::decode(b"a=b").unwrap(); 16], &mut [0u8; 128]), Err(SupplementaryDataError::InvalidNumberOfEntries));
        assert_eq!(DeliveryVector::encode(1, &[DeliveryPointName::decode(b"a=b").unwrap()], &mut [0u8; 4]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0x10u8];

        assert_eq!(DeliveryVector::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_delivery_vector() {
        let buffer = *b"\x32udp=a:1,tcp=b:2\0";
        let mut delivery_point_names = DeliveryVector::new(&buffer).unwrap().into_delivery_point_names();

        assert_eq!(delivery_point_names.next(), Some(&b"udp=a:1"[..]));
        assert_eq!(delivery_point_names.next(), Some(&b"tcp=b:2"[..]));
        assert_eq!(delivery_point_names.next(), None);

        let empty_buffer = [0x10u8];

        assert_eq!(DeliveryVector::new(&empty_buffer).unwrap().into_delivery_point_names().count(), 0);
    }
}
