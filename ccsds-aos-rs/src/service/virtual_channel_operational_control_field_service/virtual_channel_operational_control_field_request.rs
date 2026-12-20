use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.6.3.2 VC_OCF.request
pub struct VirtualChannelOperationalControlFieldRequest<OperationalControlFieldServiceDataUnitBuffer> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelOperationalControlFieldRequest<OperationalControlFieldServiceDataUnitBuffer> {
    /// CCSDS 732.0-B-5 - 3.6.3.2 VC_OCF.request
    pub fn new(operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Result<Self, ServiceError> {
        if let Err(operational_control_field_service_data_unit_error) = OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit.as_ref()) {
            return Err(ServiceError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error));
        }

        Ok(Self { operational_control_field_service_data_unit, global_virtual_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

    #[test]
    fn validates_operational_control_field_service_data_unit() {
        let buffer = [0x01, 0x02, 0x03, 0x04];

        match VirtualChannelOperationalControlFieldRequest::new(&buffer, global_virtual_channel_identifier(1, 2)) {
            Ok(virtual_channel_operational_control_field_request) => {
                assert_eq!(virtual_channel_operational_control_field_request.operational_control_field_service_data_unit, &buffer);
                assert_eq!(virtual_channel_operational_control_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(VirtualChannelOperationalControlFieldRequest::new(&[], global_virtual_channel_identifier(1, 2)), Err(ServiceError::OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError::InvalidLength))));
    }
}
