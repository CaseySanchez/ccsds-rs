use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.5.3.2 VC_FSH.request
pub struct VirtualChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer> {
    pub frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<FrameSecondaryHeaderServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer> {
    /// CCSDS 132.0-B-3 - 3.5.3.2 VC_FSH.request
    pub fn new(frame_secondary_header_service_data_unit: FrameSecondaryHeaderServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Result<Self, ServiceError> {
        let frame_secondary_header_service_data_unit_view = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit.as_ref()) {
            Ok(frame_secondary_header_service_data_unit_view) => frame_secondary_header_service_data_unit_view,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        if let Err(frame_secondary_header_service_data_unit_error) = frame_secondary_header_service_data_unit_view.validate() {
            return Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error));
        }

        Ok(Self { frame_secondary_header_service_data_unit, global_virtual_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

    #[test]
    fn validates_frame_secondary_header_service_data_unit() {
        let buffer = [0b0000_0001, 0xAB];

        match VirtualChannelFrameSecondaryHeaderRequest::new(&buffer, global_virtual_channel_identifier(1, 2)) {
            Ok(virtual_channel_frame_secondary_header_request) => {
                assert_eq!(virtual_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit, &buffer);
                assert_eq!(virtual_channel_frame_secondary_header_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(VirtualChannelFrameSecondaryHeaderRequest::new(&[], global_virtual_channel_identifier(1, 2)), Err(ServiceError::FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError::InvalidLength))));
    }
}
