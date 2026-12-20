use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
use ccsds_cop1_rs::service::BypassFlag;
use ccsds_cop1_rs::service::ControlCommandFlag;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

pub use crate::function::virtual_channel_reception_function::ServiceAccessPoint;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;

use crate::function::ProcessSecurity;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::VirtualChannelFrameCounts;
use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_primary_header;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedures_management_service::UslpCommunicationsOperationProcedureParameters;

type ReceptionError<Security> = VirtualChannelReceptionFunctionError<<Security as ProcessSecurity>::Error>;

/// CCSDS 732.1-B-3 - 4.3.7.2 Virtual Channel Reception Function
pub type UslpFrameAcceptanceAndReportingMechanism<Parameters> = FrameAcceptanceAndReportingMechanism<UslpCommunicationsOperationProcedureParameters<Parameters>>;

/// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
struct ReceivedTransferFrameLayout {
    service_type: ServiceType,
    protocol_control_command_flag: ProtocolControlCommandFlag,
    virtual_channel_frame_count: u64,
    virtual_channel_frame_count_length: u8,
    security_header_start: usize,
    transfer_frame_data_field_start: usize,
    transfer_frame_data_field_end: usize,
    security_trailer_end: usize,
}

/// CCSDS 732.1-B-3 - 4.3.7 Virtual Channel Reception Function
pub struct VirtualChannelReceptionFunction<'c, Parameters, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    physical_channel: PhysicalChannelManagedParameters<'c>,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    pub frame_acceptance_and_reporting_mechanism: Option<UslpFrameAcceptanceAndReportingMechanism<Parameters>>,
    space_data_link_security: Security,
    virtual_channel_frame_counts: VirtualChannelFrameCounts,
}

impl<'c, Parameters, Security> VirtualChannelReceptionFunction<'c, Parameters, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    Security: ProcessSecurity,
{
    /// CCSDS 732.1-B-3 - 4.3.7 Virtual Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, frame_acceptance_and_reporting_mechanism: Option<UslpFrameAcceptanceAndReportingMechanism<Parameters>>, space_data_link_security: Security) -> Result<Self, ReceptionError<Security>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel, &master_channel) {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let valid_frame_acceptance_and_reporting_mechanism = match (virtual_channel.communications_operation_procedure_in_effect, &frame_acceptance_and_reporting_mechanism) {
            (CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1, Some(frame_acceptance_and_reporting_mechanism)) => virtual_channel.matches(&frame_acceptance_and_reporting_mechanism.global_virtual_channel_identifier),
            (CommunicationsOperationProcedureInEffect::None, None) => true,
            _ => false,
        };

        if !valid_frame_acceptance_and_reporting_mechanism {
            return Err(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism);
        }

        Ok(Self { physical_channel, virtual_channel, frame_acceptance_and_reporting_mechanism, space_data_link_security, virtual_channel_frame_counts: VirtualChannelFrameCounts::new() })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
    pub fn virtual_channel(&self) -> VirtualChannelManagedParameters<'c> {
        self.virtual_channel
    }

    /// CCSDS 732.1-B-3 - 4.3.7.2 Virtual Channel Reception Function
    pub fn buffer_release_signal(&mut self) {
        if let Some(frame_acceptance_and_reporting_mechanism) = &mut self.frame_acceptance_and_reporting_mechanism {
            frame_acceptance_and_reporting_mechanism.buffer_release_signal();
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.2 Virtual Channel Reception Function
    pub fn report(&self) -> Option<CommunicationsLinkControlWordReport> {
        self.frame_acceptance_and_reporting_mechanism.as_ref().map(|frame_acceptance_and_reporting_mechanism| frame_acceptance_and_reporting_mechanism.report())
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    fn received_transfer_frame_layout(&self, transfer_frame: &[u8], end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag) -> Result<ReceivedTransferFrameLayout, ReceptionError<Security>> {
        let (security_header_length, security_trailer_length) = match self.virtual_channel.space_data_link_security {
            Some(space_data_link_security) => (space_data_link_security.length_of_space_data_link_security_header, space_data_link_security.length_of_space_data_link_security_trailer.unwrap_or(0)),
            None => (0, 0),
        };

        let (service_type, protocol_control_command_flag, virtual_channel_frame_count, virtual_channel_frame_count_length, security_header_start, trailer_length) = match end_of_frame_primary_header_flag {
            EndOfFramePrimaryHeaderFlag::Truncated => {
                if self.virtual_channel.truncated_transfer_frame_length != Some(transfer_frame.len()) {
                    return Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength);
                }

                (ServiceType::Expedited, ProtocolControlCommandFlag::UserData, 0, 0, TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH, 0)
            },
            EndOfFramePrimaryHeaderFlag::NotTruncated => {
                let transfer_frame_primary_header = match transfer_frame_primary_header(transfer_frame) {
                    Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                    Err(transfer_frame_primary_header_error) => return Err(VirtualChannelReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                };

                let operational_control_field_length = if transfer_frame_primary_header.operational_control_field_flag() { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
                let security_header_start = transfer_frame_primary_header.buffer().len() + self.physical_channel.transfer_frame_insert_zone_length();
                let trailer_length = operational_control_field_length + self.physical_channel.frame_error_control_field_length();

                (ServiceType::from(transfer_frame_primary_header.bypass_sequence_control_flag()), transfer_frame_primary_header.protocol_control_command_flag(), transfer_frame_primary_header.virtual_channel_frame_count(), transfer_frame_primary_header.virtual_channel_frame_count_length(), security_header_start, trailer_length)
            },
        };

        let (security_header_length, security_trailer_length) = match protocol_control_command_flag {
            ProtocolControlCommandFlag::UserData => (security_header_length, security_trailer_length),
            ProtocolControlCommandFlag::ProtocolControlInformation => (0, 0),
        };

        let transfer_frame_data_field_start = security_header_start + security_header_length;

        if transfer_frame_data_field_start + security_trailer_length + trailer_length >= transfer_frame.len() {
            return Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength);
        }

        let security_trailer_end = transfer_frame.len() - trailer_length;
        let transfer_frame_data_field_end = security_trailer_end - security_trailer_length;

        Ok(ReceivedTransferFrameLayout { service_type, protocol_control_command_flag, virtual_channel_frame_count, virtual_channel_frame_count_length, security_header_start, transfer_frame_data_field_start, transfer_frame_data_field_end, security_trailer_end })
    }

    /// CCSDS 732.1-B-3 - 4.3.7.2 Virtual Channel Reception Function
    fn frame_acceptance_and_reporting_mechanism_procedure(&mut self, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, received_transfer_frame_layout: &ReceivedTransferFrameLayout, transfer_frame_data_field: &[u8]) -> bool {
        let control_commands_unified_space_data_link_protocol_identifier = self.physical_channel.control_commands_unified_space_data_link_protocol_identifier;

        let frame_acceptance_and_reporting_mechanism = match &mut self.frame_acceptance_and_reporting_mechanism {
            Some(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
            None => return received_transfer_frame_layout.protocol_control_command_flag == ProtocolControlCommandFlag::UserData,
        };

        let (bypass_flag, frame_sequence_number) = match received_transfer_frame_layout.service_type {
            ServiceType::SequenceControlled => match u8::try_from(received_transfer_frame_layout.virtual_channel_frame_count) {
                Ok(frame_sequence_number) => (BypassFlag::TypeA, frame_sequence_number),
                Err(_) => return false,
            },
            ServiceType::Expedited => (BypassFlag::TypeB, 0),
        };

        let (control_command_flag, transfer_frame_data_field) = match received_transfer_frame_layout.protocol_control_command_flag {
            ProtocolControlCommandFlag::UserData => (ControlCommandFlag::TypeD, ccsds_cop1_rs::service::TransferFrameDataField::FrameDataUnit(transfer_frame_data_field)),
            ProtocolControlCommandFlag::ProtocolControlInformation => {
                let transfer_frame_data_field_view = match TransferFrameDataField::new(transfer_frame_data_field) {
                    Ok(transfer_frame_data_field_view) => transfer_frame_data_field_view,
                    Err(_) => return false,
                };

                let transfer_frame_data_field_header = match transfer_frame_data_field_view.transfer_frame_data_field_header() {
                    Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
                    Err(_) => return false,
                };

                if transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules() != TransferFrameDataZoneConstructionRules::NoSegmentation || transfer_frame_data_field_header.unified_space_data_link_protocol_identifier() != control_commands_unified_space_data_link_protocol_identifier {
                    return false;
                }

                let transfer_frame_data_zone_start = transfer_frame_data_field_header.buffer().len();
                let transfer_frame_data_zone_end = transfer_frame_data_field.len();

                match Parameters::decode_control_command(&transfer_frame_data_field[transfer_frame_data_zone_start..transfer_frame_data_zone_end]) {
                    Some(control_command) => (ControlCommandFlag::TypeC, ccsds_cop1_rs::service::TransferFrameDataField::ControlCommand(control_command)),
                    None => return false,
                }
            },
        };

        let valid_frame_arrived_indication = ValidFrameArrivedIndication::new(global_virtual_channel_identifier, bypass_flag, control_command_flag, frame_sequence_number, transfer_frame_data_field);

        frame_acceptance_and_reporting_mechanism.accept(&valid_frame_arrived_indication, true).is_some() && control_command_flag == ControlCommandFlag::TypeD
    }

    /// CCSDS 732.1-B-3 - 4.3.7 Virtual Channel Reception Function
    pub fn receive<'a>(&mut self, transfer_frame: &'a mut [u8]) -> Result<Option<VirtualChannelReceptionOutput<'a>>, ReceptionError<Security>> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength),
        };

        let global_multiplexer_access_point_identifier = transfer_frame_address.global_multiplexer_access_point_identifier;
        let global_virtual_channel_identifier = global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        if !self.virtual_channel.matches(&global_virtual_channel_identifier) {
            return Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel);
        }

        let received_transfer_frame_layout = match self.received_transfer_frame_layout(transfer_frame, transfer_frame_address.end_of_frame_primary_header_flag) {
            Ok(received_transfer_frame_layout) => received_transfer_frame_layout,
            Err(virtual_channel_reception_function_error) => return Err(virtual_channel_reception_function_error),
        };

        let transfer_frame_data_field_start = received_transfer_frame_layout.transfer_frame_data_field_start;
        let transfer_frame_data_field_end = received_transfer_frame_layout.transfer_frame_data_field_end;

        if !self.frame_acceptance_and_reporting_mechanism_procedure(global_virtual_channel_identifier, &received_transfer_frame_layout, &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            return Ok(None);
        }

        let loss_flag = self.virtual_channel_frame_counts.receive(received_transfer_frame_layout.service_type, received_transfer_frame_layout.virtual_channel_frame_count, received_transfer_frame_layout.virtual_channel_frame_count_length);

        let transfer_frame_data_field: &'a [u8] = if self.virtual_channel.space_data_link_security.is_some() {
            let secured_start = 0usize;
            let secured_end = received_transfer_frame_layout.security_trailer_end;

            match self.space_data_link_security.process_security(&mut transfer_frame[secured_start..secured_end], received_transfer_frame_layout.security_header_start, &global_virtual_channel_identifier, Some(&global_multiplexer_access_point_identifier)) {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(process_security_error) => return Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(process_security_error)),
            }
        } else {
            &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end]
        };

        let service_access_point = match self.virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { .. } => ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction,
            VirtualChannelDataFieldContent::Packets { .. } => ServiceAccessPoint::VirtualChannelPacketExtractionFunction,
            VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit { .. } => ServiceAccessPoint::VirtualChannelAccessServiceUser,
        };

        let transfer_frame_data_field_indication = TransferFrameDataFieldIndication { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: received_transfer_frame_layout.service_type, loss_flag, verification_status_code: None };

        Ok(Some(VirtualChannelReceptionOutput { service_access_point, transfer_frame_data_field_indication }))
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::State;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::TransferFrameDataFieldIndication;
    use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::test::SPACE_DATA_LINK_SECURITY;
    use crate::function::test::TOY_KEY;
    use crate::function::test::TOY_SECURITY_HEADER;
    use crate::function::test::ToySecurity;
    use crate::function::test::encode_frame_error_control_field;
    use crate::function::test::frame_acceptance_and_reporting_mechanism;
    use crate::function::virtual_channel_reception_function::ServiceAccessPoint;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    fn transfer_frame<const LENGTH: usize>(header: [u8; 8], transfer_frame_data_field: &[u8]) -> [u8; LENGTH] {
        let mut transfer_frame = [0u8; LENGTH];
        let transfer_frame_data_field_end = 8 + transfer_frame_data_field.len();

        transfer_frame[..8].copy_from_slice(&header);
        transfer_frame[8..transfer_frame_data_field_end].copy_from_slice(transfer_frame_data_field);
        encode_frame_error_control_field(&mut transfer_frame);

        transfer_frame
    }

    fn output(virtual_channel_identifier: u8, service_access_point: ServiceAccessPoint, transfer_frame_data_field: &[u8], service_type: ServiceType, loss_flag: bool) -> VirtualChannelReceptionOutput<'_> {
        VirtualChannelReceptionOutput { service_access_point, transfer_frame_data_field_indication: TransferFrameDataFieldIndication { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier, 0), transfer_frame_data_field, service_type, loss_flag, verification_status_code: None } }
    }

    fn communications_operation_procedure_virtual_channel() -> VirtualChannelManagedParameters<'static> {
        let mut communications_operation_procedure_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 3, virtual_channel_packets());

        communications_operation_procedure_virtual_channel.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;

        communications_operation_procedure_virtual_channel
    }

    #[test]
    fn rejects_invalid_frame_acceptance_and_reporting_mechanisms() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 32, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);

        assert!(matches!(VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel, master_channel, virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets()), Some(frame_acceptance_and_reporting_mechanism(1)), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism)));
        assert!(matches!(VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel, master_channel, communications_operation_procedure_virtual_channel(), None, NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism)));
        assert!(matches!(VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel, master_channel, communications_operation_procedure_virtual_channel(), Some(frame_acceptance_and_reporting_mechanism(1)), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism)));
    }

    #[test]
    fn decommutates_transfer_frames_without_communications_operation_procedure() {
        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel(TransferFrameType::VariableLength, 32, false), master_channel(TransferFrameType::VariableLength, false), virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets()), None, NoSpaceDataLinkSecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut first = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x00], &[0xE0, 0x01, 0x02]);
        let mut third = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x02], &[0xE0, 0x01, 0x02]);
        let mut control_command = transfer_frame::<12>([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0xC1, 0x03], &[0xE1, 0x00]);
        let mut unmanaged = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x40, 0x00, 0x0C, 0x81, 0x00], &[0xE0, 0x01, 0x02]);

        assert!(virtual_channel_reception_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 0).global_virtual_channel_identifier));
        assert_eq!(virtual_channel_reception_function.report(), None);
        assert_eq!(virtual_channel_reception_function.receive(&mut first), Ok(Some(output(1, ServiceAccessPoint::VirtualChannelPacketExtractionFunction, &[0xE0, 0x01, 0x02], ServiceType::Expedited, false))));
        assert_eq!(virtual_channel_reception_function.receive(&mut third), Ok(Some(output(1, ServiceAccessPoint::VirtualChannelPacketExtractionFunction, &[0xE0, 0x01, 0x02], ServiceType::Expedited, true))));
        assert_eq!(virtual_channel_reception_function.receive(&mut control_command), Ok(None));
        assert_eq!(virtual_channel_reception_function.receive(&mut unmanaged), Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel));
        assert_eq!(virtual_channel_reception_function.receive(&mut first[..9]), Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn decommutates_truncated_transfer_frames() {
        let mut truncated_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 2, multiplexer_access_point_channels());

        truncated_virtual_channel.truncated_transfer_frame_length = Some(6);

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel(TransferFrameType::VariableLength, 32, false), master_channel(TransferFrameType::VariableLength, false), truncated_virtual_channel, None, NoSpaceDataLinkSecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut truncated_transfer_frame = [0xC1, 0x23, 0x40, 0x41, 0xE5, 0x01];
        let expected_output = VirtualChannelReceptionOutput { service_access_point: ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction, transfer_frame_data_field_indication: TransferFrameDataFieldIndication { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 2, 0), transfer_frame_data_field: &[0xE5, 0x01], service_type: ServiceType::Expedited, loss_flag: false, verification_status_code: None } };

        assert_eq!(virtual_channel_reception_function.receive(&mut truncated_transfer_frame), Ok(Some(expected_output)));
        assert_eq!(virtual_channel_reception_function.receive(&mut truncated_transfer_frame[..5]), Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn accepts_transfer_frames_through_frame_acceptance_and_reporting_mechanism() {
        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::<TestParameters, NoSpaceDataLinkSecurity>::new(physical_channel(TransferFrameType::VariableLength, 32, false), master_channel(TransferFrameType::VariableLength, false), communications_operation_procedure_virtual_channel(), Some(frame_acceptance_and_reporting_mechanism(3)), NoSpaceDataLinkSecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut type_ad = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x60, 0x00, 0x0C, 0x01, 0x00], &[0xE0, 0x01, 0x02]);
        let mut out_of_sequence_type_ad = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x60, 0x00, 0x0C, 0x01, 0x05], &[0xE0, 0x01, 0x02]);
        let mut type_bd = transfer_frame::<13>([0xC1, 0x23, 0x40, 0x60, 0x00, 0x0C, 0x81, 0x00], &[0xE0, 0x01, 0x02]);
        let mut type_bc = transfer_frame::<12>([0xC1, 0x23, 0x40, 0x60, 0x00, 0x0B, 0xC1, 0x01], &[0xE1, 0x00]);
        let mut invalid_type_bc = transfer_frame::<12>([0xC1, 0x23, 0x40, 0x60, 0x00, 0x0B, 0xC1, 0x02], &[0xE1, 0x07]);

        assert_eq!(virtual_channel_reception_function.receive(&mut type_ad), Ok(Some(output(3, ServiceAccessPoint::VirtualChannelPacketExtractionFunction, &[0xE0, 0x01, 0x02], ServiceType::SequenceControlled, false))));
        assert_eq!(virtual_channel_reception_function.receive(&mut out_of_sequence_type_ad), Ok(None));
        assert_eq!(virtual_channel_reception_function.receive(&mut type_bd), Ok(Some(output(3, ServiceAccessPoint::VirtualChannelPacketExtractionFunction, &[0xE0, 0x01, 0x02], ServiceType::Expedited, false))));

        let receiver_frame_sequence_number = match virtual_channel_reception_function.report() {
            Some(communications_link_control_word_report) => communications_link_control_word_report.report_value,
            None => panic!("missing communications link control word report"),
        };

        assert_eq!(receiver_frame_sequence_number, 1);

        if let Some(frame_acceptance_and_reporting_mechanism) = &mut virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism {
            frame_acceptance_and_reporting_mechanism.state = State::Lockout;
            frame_acceptance_and_reporting_mechanism.lockout_flag = true;
        }

        assert_eq!(virtual_channel_reception_function.receive(&mut invalid_type_bc), Ok(None));
        assert_eq!(virtual_channel_reception_function.receive(&mut type_bc), Ok(None));

        virtual_channel_reception_function.buffer_release_signal();

        match &virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism {
            Some(frame_acceptance_and_reporting_mechanism) => assert!(!frame_acceptance_and_reporting_mechanism.lockout_flag),
            None => panic!("missing frame acceptance and reporting mechanism"),
        }
    }

    #[test]
    fn processes_space_data_link_security() {
        let mut secured_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets());

        secured_virtual_channel.space_data_link_security = Some(SPACE_DATA_LINK_SECURITY);

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::<TestParameters, ToySecurity>::new(physical_channel(TransferFrameType::VariableLength, 32, false), master_channel(TransferFrameType::VariableLength, false), secured_virtual_channel, None, ToySecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut secured_transfer_frame = transfer_frame::<15>([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0E, 0x81, 0x00], &[TOY_SECURITY_HEADER[0], TOY_SECURITY_HEADER[1], 0xE0 ^ TOY_KEY, 0x01 ^ TOY_KEY, 0x02 ^ TOY_KEY]);

        assert_eq!(virtual_channel_reception_function.receive(&mut secured_transfer_frame), Ok(Some(output(1, ServiceAccessPoint::VirtualChannelPacketExtractionFunction, &[0xE0, 0x01, 0x02], ServiceType::Expedited, false))));

        secured_transfer_frame[8] = 0xFF;

        assert!(matches!(virtual_channel_reception_function.receive(&mut secured_transfer_frame), Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(_))));
    }
}
