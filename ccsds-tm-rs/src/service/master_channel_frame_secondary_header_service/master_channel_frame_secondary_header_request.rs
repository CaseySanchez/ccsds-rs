use crate::service::MasterChannelIdentifier;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.8.3.2 MC_FSH.request
pub struct MasterChannelFrameSecondaryHeaderRequest<'a> {
    pub frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnit<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_request::MasterChannelFrameSecondaryHeaderRequest;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0b0000_0001, 0xAB];
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(&buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(_) => panic!("invalid frame secondary header service data unit"),
        };

        let master_channel_frame_secondary_header_request = MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit, master_channel_identifier: master_channel_identifier(1) };

        assert_eq!(master_channel_frame_secondary_header_request.master_channel_identifier, master_channel_identifier(1));
    }
}
