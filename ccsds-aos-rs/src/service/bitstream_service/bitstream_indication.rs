use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

/// CCSDS 732.0-B-5 - 3.4.3.3 BITSTREAM.indication
pub struct BitstreamIndication<BitstreamDataBuffer> {
    pub bitstream_data: BitstreamDataBuffer,
    pub number_of_bits: usize,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub bitstream_data_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<BitstreamDataBuffer: AsRef<[u8]>> BitstreamIndication<BitstreamDataBuffer> {
    /// CCSDS 732.0-B-5 - 3.4.3.3 BITSTREAM.indication
    pub fn new(bitstream_data: BitstreamDataBuffer, number_of_bits: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, bitstream_data_loss_flag: Option<bool>, verification_status_code: Option<VerificationStatusCode>) -> Result<Self, ServiceError> {
        if let Err(bitstream_data_error) = BitstreamData::new(bitstream_data.as_ref(), number_of_bits) {
            return Err(ServiceError::BitstreamDataError(bitstream_data_error));
        }

        Ok(Self { bitstream_data, number_of_bits, global_virtual_channel_identifier, bitstream_data_loss_flag, verification_status_code })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::bitstream_data::BitstreamDataError;

    #[test]
    fn validates_bitstream_data() {
        let buffer = [0xAB, 0xCD];

        match BitstreamIndication::new(&buffer, 15, global_virtual_channel_identifier(1, 2), Some(true), None) {
            Ok(bitstream_indication) => {
                assert_eq!(bitstream_indication.bitstream_data, &buffer);
                assert_eq!(bitstream_indication.number_of_bits, 15);
                assert_eq!(bitstream_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
                assert_eq!(bitstream_indication.bitstream_data_loss_flag, Some(true));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(BitstreamIndication::new(&buffer, 17, global_virtual_channel_identifier(1, 2), Some(true), None), Err(ServiceError::BitstreamDataError(BitstreamDataError::InvalidNumberOfBits))));
    }
}
