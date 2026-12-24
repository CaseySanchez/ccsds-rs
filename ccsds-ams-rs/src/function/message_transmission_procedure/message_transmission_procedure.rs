pub use crate::function::Destination;
pub use crate::function::MessageParameters;
pub use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
pub use crate::service::transport_service::transport_request::TransportRequest;

use crate::function::construct_application_ams_message;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::service::asynchronous_message_service::FaultExpression;

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageTransmissionProcedure {
    pub checksum_flag: bool,
}

impl MessageTransmissionProcedure {
    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    pub fn new(checksum_flag: bool) -> Self {
        Self { checksum_flag }
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    pub fn transmit<'b, ManagementInformationBase: ModuleManagementInformationBase, Address: Clone>(&self, management_information_base: &ManagementInformationBase, module_state: &ModuleState<'_, Address>, destination: &Destination, message_parameters: &MessageParameters<'_>, buffer: &'b mut [u8]) -> Result<TransportRequest<'b, Address>, MessageTransmissionProcedureError<ManagementInformationBase::Error>> {
        let noted_module = match module_state.noted_module(destination.noted_module_index) {
            Some(noted_module) => noted_module,
            None => return Err(MessageTransmissionProcedureError::UnknownNotedModule),
        };

        let best_fit_delivery_point = match noted_module.best_fit_delivery_points.get(usize::from(destination.delivery_vector_number)) {
            Some(Some(best_fit_delivery_point)) => best_fit_delivery_point.clone(),
            _ => return Err(MessageTransmissionProcedureError::Fault(FaultExpression::NoBestFitDeliveryPoint)),
        };

        let message_parameters = MessageParameters {
            priority: destination.priority,
            flow_label: destination.flow_label,
            ..*message_parameters
        };

        match construct_application_ams_message(management_information_base, &message_parameters, self.checksum_flag, buffer) {
            Ok(application_ams_message_length) => Ok(TransportRequest::new(&buffer[..application_ams_message_length], best_fit_delivery_point, destination.flow_label)),
            Err(application_ams_message_construction_error) => Err(MessageTransmissionProcedureError::ApplicationAmsMessageConstructionError(application_ams_message_construction_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::MessageParameters;
    use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
    use crate::function::message_transmission_procedure::message_transmission_procedure::MessageTransmissionProcedure;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::service::asynchronous_message_service::FaultExpression;

    const MESSAGE_PARAMETERS: MessageParameters<'static> = MessageParameters {
        message_type: MessageType::Unary,
        priority: 8,
        flow_label: 0,
        source_continuum_number: 1,
        source_unit_number: 0,
        source_module_number: 1,
        context_number: 0,
        subject_number: 5,
        application_data: &[0xAB],
    };

    #[test]
    fn transmits_to_best_fit_delivery_point() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut [], &mut []);
        let message_transmission_procedure = MessageTransmissionProcedure::new(false);
        let destination = Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 2, flow_label: 9 };
        let mut buffer = [0u8; 32];

        let transport_request = message_transmission_procedure.transmit(&TestManagementInformationBase, &module_state, &destination, &MESSAGE_PARAMETERS, &mut buffer).unwrap();
        let application_ams_message = ApplicationAmsMessage::new(transport_request.transport_service_data_unit).unwrap();

        assert_eq!(transport_request.destination_transport_service_address, 200);
        assert_eq!(transport_request.flow_label, 9);
        assert_eq!(application_ams_message.application_ams_message_header().priority(), 2);
        assert_eq!(application_ams_message.application_ams_message_header().flow_label(), 9);
        assert_eq!(application_ams_message.application_data(), Ok(&[0xABu8][..]));

        module_state.noted_modules[0] = None;

        assert_eq!(message_transmission_procedure.transmit(&TestManagementInformationBase, &module_state, &destination, &MESSAGE_PARAMETERS, &mut buffer).err(), Some(MessageTransmissionProcedureError::UnknownNotedModule));
    }

    #[test]
    fn faults_without_best_fit_delivery_point() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut [], &mut []);
        let destination = Destination { noted_module_index: 0, delivery_vector_number: 2, priority: 2, flow_label: 9 };

        assert_eq!(MessageTransmissionProcedure::new(true).transmit(&TestManagementInformationBase, &module_state, &destination, &MESSAGE_PARAMETERS, &mut [0u8; 32]).err(), Some(MessageTransmissionProcedureError::Fault(FaultExpression::NoBestFitDeliveryPoint)));
    }
}
