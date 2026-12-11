use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.5.3.2 VC_FSH.request
pub struct VirtualChannelFrameSecondaryHeaderRequest<'a> {
    pub frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0b0000_0001, 0xAB];
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(&buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(_) => panic!("invalid frame secondary header service data unit"),
        };

        let virtual_channel_frame_secondary_header_request = VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_frame_secondary_header_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
