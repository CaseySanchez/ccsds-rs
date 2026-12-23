pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector::DeliveryVector;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_DELIVERY_VECTORS_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryVectorList<'a> {
    buffer: &'a [u8],
}

impl<'a> DeliveryVectorList<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let mut number_of_delivery_vectors = 0u8;

        match buffer.first() {
            Some(octet) => number_of_delivery_vectors |= *octet,
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = NUMBER_OF_DELIVERY_VECTORS_LENGTH;

        for _ in 0..number_of_delivery_vectors {
            let delivery_vector = match buffer.get(length..) {
                Some(delivery_vector) => delivery_vector,
                None => return Err(SupplementaryDataError::InvalidLength),
            };

            match DeliveryVector::length(delivery_vector) {
                Ok(delivery_vector_length) => length += delivery_vector_length,
                Err(supplementary_data_error) => return Err(supplementary_data_error),
            }
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        for delivery_vector in self.delivery_vectors() {
            if let Err(supplementary_data_error) = delivery_vector.validate() {
                return Err(supplementary_data_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn number_of_delivery_vectors(&self) -> u8 {
        let mut number_of_delivery_vectors = 0u8;

        number_of_delivery_vectors |= self.buffer[0];

        number_of_delivery_vectors
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn delivery_vectors(&self) -> impl Iterator<Item = DeliveryVector<'a>> {
        let delivery_vectors_start = NUMBER_OF_DELIVERY_VECTORS_LENGTH;
        let delivery_vectors_end = self.buffer.len();

        let mut delivery_vectors: &'a [u8] = &self.buffer[delivery_vectors_start..delivery_vectors_end];

        core::iter::from_fn(move || {
            let delivery_vector_length = match DeliveryVector::length(delivery_vectors) {
                Ok(delivery_vector_length) => delivery_vector_length,
                Err(_) => return None,
            };

            match delivery_vectors.split_at_checked(delivery_vector_length) {
                Some((delivery_vector, remainder)) => {
                    delivery_vectors = remainder;

                    match DeliveryVector::new(delivery_vector) {
                        Ok(delivery_vector) => Some(delivery_vector),
                        Err(_) => unreachable!(),
                    }
                },
                None => None,
            }
        })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn encode(delivery_vectors: &[DeliveryVector<'_>], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let number_of_delivery_vectors = match u8::try_from(delivery_vectors.len()) {
            Ok(number_of_delivery_vectors) => number_of_delivery_vectors,
            Err(_) => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };

        match buffer.first_mut() {
            Some(octet) => *octet = number_of_delivery_vectors,
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = NUMBER_OF_DELIVERY_VECTORS_LENGTH;

        for delivery_vector in delivery_vectors {
            let delivery_vector_start = length;
            let delivery_vector_end = delivery_vector_start + delivery_vector.buffer().len();

            match buffer.get_mut(delivery_vector_start..delivery_vector_end) {
                Some(field) => field.copy_from_slice(delivery_vector.buffer()),
                None => return Err(SupplementaryDataError::InvalidLength),
            }

            length = delivery_vector_end;
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
    pub fn into_delivery_vectors(self) -> impl Iterator<Item = DeliveryVector<'a>> {
        let delivery_vectors_start = NUMBER_OF_DELIVERY_VECTORS_LENGTH;
        let delivery_vectors_end = self.buffer.len();

        let mut delivery_vectors: &'a [u8] = &self.buffer[delivery_vectors_start..delivery_vectors_end];

        core::iter::from_fn(move || {
            let delivery_vector_length = match DeliveryVector::length(delivery_vectors) {
                Ok(delivery_vector_length) => delivery_vector_length,
                Err(_) => return None,
            };

            match delivery_vectors.split_at_checked(delivery_vector_length) {
                Some((delivery_vector, remainder)) => {
                    delivery_vectors = remainder;

                    match DeliveryVector::new(delivery_vector) {
                        Ok(delivery_vector) => Some(delivery_vector),
                        Err(_) => unreachable!(),
                    }
                },
                None => None,
            }
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector::DeliveryVector;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector_list::DeliveryVectorList;

    #[test]
    fn encodes_and_reads_delivery_vector_list() {
        let delivery_vectors = [DeliveryVector::new(b"\x11a=b\0").unwrap(), DeliveryVector::new(&[0x20]).unwrap()];
        let mut buffer = [0u8; 8];
        let length = DeliveryVectorList::encode(&delivery_vectors, &mut buffer).unwrap();
        let delivery_vector_list = DeliveryVectorList::new(&buffer[..length]).unwrap();
        let mut iterator = delivery_vector_list.delivery_vectors();

        assert_eq!(&buffer[..length], b"\x02\x11a=b\0\x20");
        assert_eq!(delivery_vector_list.number_of_delivery_vectors(), 2);
        assert_eq!(iterator.next().unwrap().delivery_vector_number(), 1);
        assert_eq!(iterator.next().unwrap().delivery_vector_number(), 2);
        assert!(iterator.next().is_none());
        assert_eq!(delivery_vector_list.validate(), Ok(()));
    }

    #[test]
    fn rejects_malformed_delivery_vector_lists() {
        assert_eq!(DeliveryVectorList::new(&[]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeliveryVectorList::new(&[2, 0x10]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeliveryVectorList::new(&[1, 0x10, 0x10]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeliveryVectorList::new(b"\x01\x11ab\0").unwrap().validate(), Err(SupplementaryDataError::MissingDeliveryPointNameSeparator));
        assert_eq!(DeliveryVectorList::encode(&[DeliveryVector::new(&[0x10]).unwrap()], &mut [0u8; 1]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8];

        assert_eq!(DeliveryVectorList::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_delivery_vector_list() {
        let buffer = *b"\x02\x11a=b\0\x20";
        let mut delivery_vectors = DeliveryVectorList::new(&buffer).unwrap().into_delivery_vectors();

        assert_eq!(delivery_vectors.next().unwrap().buffer(), b"\x11a=b\0");
        assert_eq!(delivery_vectors.next().unwrap().buffer(), &[0x20][..]);
        assert!(delivery_vectors.next().is_none());
    }
}
