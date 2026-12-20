use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

/// CCSDS 732.0-B-5 - 3.4.3.2 BITSTREAM.request
pub struct BitstreamRequest<BitstreamDataBuffer> {
    pub bitstream_data: BitstreamDataBuffer,
    pub number_of_bits: usize,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<BitstreamDataBuffer: AsRef<[u8]>> BitstreamRequest<BitstreamDataBuffer> {
    /// CCSDS 732.0-B-5 - 3.4.3.2 BITSTREAM.request
    pub fn new(bitstream_data: BitstreamDataBuffer, number_of_bits: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Result<Self, ServiceError> {
        if let Err(bitstream_data_error) = BitstreamData::new(bitstream_data.as_ref(), number_of_bits) {
            return Err(ServiceError::BitstreamDataError(bitstream_data_error));
        }

        Ok(Self { bitstream_data, number_of_bits, global_virtual_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::bitstream_data::BitstreamDataError;

    #[test]
    fn validates_bitstream_data() {
        let buffer = [0xAB, 0xCD];

        match BitstreamRequest::new(&buffer, 15, global_virtual_channel_identifier(1, 2)) {
            Ok(bitstream_request) => {
                assert_eq!(bitstream_request.bitstream_data, &buffer);
                assert_eq!(bitstream_request.number_of_bits, 15);
                assert_eq!(bitstream_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(BitstreamRequest::new(&buffer, 17, global_virtual_channel_identifier(1, 2)), Err(ServiceError::BitstreamDataError(BitstreamDataError::InvalidNumberOfBits))));
    }
}
