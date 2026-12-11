use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

/// CCSDS 732.0-B-5 - 3.4.3.2 BITSTREAM.request
pub struct BitstreamRequest<'a> {
    pub bitstream_data: BitstreamData<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let bitstream_request = BitstreamRequest { bitstream_data: BitstreamData { buffer: &buffer, number_of_bits: 16 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(bitstream_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
