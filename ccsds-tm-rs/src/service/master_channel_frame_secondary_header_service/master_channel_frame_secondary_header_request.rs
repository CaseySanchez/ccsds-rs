use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.8.3.2 MC_FSH.request
pub struct MasterChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer> {
    pub frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnitBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
}

impl<FrameSecondaryHeaderServiceDataUnitBuffer: AsRef<[u8]>> MasterChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer> {
    /// CCSDS 132.0-B-3 - 3.8.3.2 MC_FSH.request
    pub fn new(frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnitBuffer, master_channel_identifier: MasterChannelIdentifier) -> Result<Self, ServiceError> {
        let frame_secondary_header_service_data_unit_view = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit.as_ref()) {
            Ok(frame_secondary_header_service_data_unit_view) => frame_secondary_header_service_data_unit_view,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        if let Err(frame_secondary_header_service_data_unit_error) = frame_secondary_header_service_data_unit_view.validate() {
            return Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error));
        }

        Ok(Self { frame_secondary_header_service_data_unit, master_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_request::MasterChannelFrameSecondaryHeaderRequest;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

    #[test]
    fn validates_frame_secondary_header_service_data_unit() {
        let buffer = [0b0000_0001, 0xAB];

        match MasterChannelFrameSecondaryHeaderRequest::new(&buffer, master_channel_identifier(1)) {
            Ok(master_channel_frame_secondary_header_request) => {
                assert_eq!(master_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit, &buffer);
                assert_eq!(master_channel_frame_secondary_header_request.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(MasterChannelFrameSecondaryHeaderRequest::new(&[], master_channel_identifier(1)), Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError::InvalidLength))));
    }
}
