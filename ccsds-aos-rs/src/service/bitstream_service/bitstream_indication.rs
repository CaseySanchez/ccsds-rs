use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

/// CCSDS 732.0-B-5 - 3.4.3.3 BITSTREAM.indication
pub struct BitstreamIndication<'a> {
    pub bitstream_data: BitstreamData<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub bitstream_data_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let bitstream_indication = BitstreamIndication { bitstream_data: BitstreamData { buffer: &buffer, number_of_bits: 16 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), bitstream_data_loss_flag: None, verification_status_code: None };

        assert_eq!(bitstream_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
