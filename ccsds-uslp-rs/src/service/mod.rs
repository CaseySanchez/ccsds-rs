pub mod multiplexer_access_point_packet_service;
pub mod virtual_channel_packet_service;
pub mod multiplexer_access_point_access_service;
pub mod virtual_channel_access_service;
pub mod multiplexer_access_point_octet_stream_service;
pub mod master_channel_operational_control_field_service;
pub mod virtual_channel_frame_service;
pub mod master_channel_frame_service;
pub mod insert_service;
pub mod communications_operation_procedures_management_service;
pub mod sending_end;
pub mod receiving_end;

use ccsds_cop1_rs::service::ControlCommand;

use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
    UslpTransferFrameError(UslpTransferFrameError),
    InsertServiceDataUnitError(InsertServiceDataUnitError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
}

/// CCSDS 732.1-B-3 - 2.2 Overview of Services
pub trait UslpSpaceDataLinkProtocolParameters {
    /// CCSDS 732.1-B-3 - 3.3.2.5 SDU ID
    type ServiceDataUnitIdentifier: Copy + core::fmt::Debug + PartialEq + Eq + 'static;

    /// CCSDS 732.1-B-3 - 3.12.2.3 Directive ID
    type DirectiveIdentifier: Copy + core::fmt::Debug + PartialEq + Eq + 'static;

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    fn encode_control_command(control_command: ControlCommand, buffer: &mut [u8]) -> Option<usize>;

    /// CCSDS 732.1-B-3 - 4.3.7 Virtual Channel Reception Function
    fn decode_control_command(buffer: &[u8]) -> Option<ControlCommand>;
}

/// CCSDS 732.1-B-3 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelIdentifier {
    pub transfer_frame_version_number: u8,
    pub spacecraft_identifier: u16,
}

impl MasterChannelIdentifier {
    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn new(transfer_frame_version_number: u8, spacecraft_identifier: u16) -> Result<Self, ServiceError> {
        if transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_4 {
            return Err(ServiceError::InvalidTransferFrameVersionNumber);
        }

        Ok(Self { transfer_frame_version_number, spacecraft_identifier })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self { transfer_frame_version_number: transfer_frame_primary_header.transfer_frame_version_number(), spacecraft_identifier: transfer_frame_primary_header.spacecraft_identifier() }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_truncated_transfer_frame_primary_header(truncated_transfer_frame_primary_header: &TruncatedTransferFramePrimaryHeader<'_>) -> Self {
        Self { transfer_frame_version_number: truncated_transfer_frame_primary_header.transfer_frame_version_number(), spacecraft_identifier: truncated_transfer_frame_primary_header.spacecraft_identifier() }
    }
}

/// CCSDS 732.1-B-3 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalVirtualChannelIdentifier {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub virtual_channel_identifier: u8,
}

impl GlobalVirtualChannelIdentifier {
    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn new(master_channel_identifier: MasterChannelIdentifier, virtual_channel_identifier: u8) -> Result<Self, ServiceError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidVirtualChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, virtual_channel_identifier })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self { master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(transfer_frame_primary_header), virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier() }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_truncated_transfer_frame_primary_header(truncated_transfer_frame_primary_header: &TruncatedTransferFramePrimaryHeader<'_>) -> Self {
        Self { master_channel_identifier: MasterChannelIdentifier::from_truncated_transfer_frame_primary_header(truncated_transfer_frame_primary_header), virtual_channel_identifier: truncated_transfer_frame_primary_header.virtual_channel_identifier() }
    }
}

/// CCSDS 732.1-B-3 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalMultiplexerAccessPointIdentifier {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
}

impl GlobalMultiplexerAccessPointIdentifier {
    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { global_virtual_channel_identifier, multiplexer_access_point_identifier })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(transfer_frame_primary_header), multiplexer_access_point_identifier: transfer_frame_primary_header.multiplexer_access_point_identifier() }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn from_truncated_transfer_frame_primary_header(truncated_transfer_frame_primary_header: &TruncatedTransferFramePrimaryHeader<'_>) -> Self {
        Self { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier::from_truncated_transfer_frame_primary_header(truncated_transfer_frame_primary_header), multiplexer_access_point_identifier: truncated_transfer_frame_primary_header.multiplexer_access_point_identifier() }
    }
}

/// CCSDS 732.1-B-3 - 3.4.2.6 Service Type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    SequenceControlled,
    Expedited,
}

/// CCSDS 732.1-B-3 - 3.3.2.6 QoS
pub type QualityOfService = ServiceType;

impl From<ServiceType> for BypassSequenceControlFlag {
    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    fn from(service_type: ServiceType) -> BypassSequenceControlFlag {
        match service_type {
            ServiceType::SequenceControlled => BypassSequenceControlFlag::SequenceControlled,
            ServiceType::Expedited => BypassSequenceControlFlag::Expedited,
        }
    }
}

impl From<BypassSequenceControlFlag> for ServiceType {
    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    fn from(bypass_sequence_control_flag: BypassSequenceControlFlag) -> ServiceType {
        match bypass_sequence_control_flag {
            BypassSequenceControlFlag::SequenceControlled => ServiceType::SequenceControlled,
            BypassSequenceControlFlag::Expedited => ServiceType::Expedited,
        }
    }
}

/// CCSDS 732.1-B-3 - 3.3.2.8 Packet Quality Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketQualityIndicator {
    Complete,
    Partial,
}

/// CCSDS 732.1-B-3 - 3.3.2.9 Verification Status Code
pub use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;

#[cfg(test)]
pub(crate) mod test {
    use ccsds_cop1_rs::function::Timer;
    use crate::function::ApplySecurity;
    use crate::function::PacketLengthField;
    use crate::function::ProcessSecurity;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEndIndications;
    use crate::service::sending_end::SendingEndOutput;
    use crate::service::sending_end::sending_end::SendingEndOutputs;

    use ccsds_cop1_rs::service::ControlCommand;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::function::AccessServiceDataUnitExtraction;
    use crate::function::ChannelCodingRequest;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_access;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction;
    use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
    use crate::function::test::TestTimer;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::TransferFrameDataFieldNotifyIndication;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::UslpSpaceDataLinkProtocolParameters;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    pub(crate) const SET_RECEIVER_FRAME_SEQUENCE_NUMBER: [u8; 2] = [0b1000_0010, 0b0000_0000];

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct TestParameters;

    impl UslpSpaceDataLinkProtocolParameters for TestParameters {
        type ServiceDataUnitIdentifier = u32;
        type DirectiveIdentifier = u32;

        fn encode_control_command(control_command: ControlCommand, buffer: &mut [u8]) -> Option<usize> {
            match control_command {
                ControlCommand::Unlock => match buffer.first_mut() {
                    Some(octet) => {
                        *octet = 0;

                        Some(1)
                    },
                    None => None,
                },
                ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number) => match buffer.get_mut(0..3) {
                    Some(buffer) => {
                        buffer.copy_from_slice(&[SET_RECEIVER_FRAME_SEQUENCE_NUMBER[0], SET_RECEIVER_FRAME_SEQUENCE_NUMBER[1], receiver_frame_sequence_number]);

                        Some(3)
                    },
                    None => None,
                },
            }
        }

        fn decode_control_command(buffer: &[u8]) -> Option<ControlCommand> {
            match buffer {
                [0] => Some(ControlCommand::Unlock),
                [first, second, receiver_frame_sequence_number] if [*first, *second] == SET_RECEIVER_FRAME_SEQUENCE_NUMBER => Some(ControlCommand::SetReceiverFrameSequenceNumber(*receiver_frame_sequence_number)),
                _ => None,
            }
        }
    }

    pub(crate) fn master_channel_identifier(spacecraft_identifier: u16) -> MasterChannelIdentifier {
        match MasterChannelIdentifier::new(0b1100, spacecraft_identifier) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(error) => panic!("{error:?}"),
        }
    }

    pub(crate) fn global_virtual_channel_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> GlobalVirtualChannelIdentifier {
        match GlobalVirtualChannelIdentifier::new(master_channel_identifier(spacecraft_identifier), virtual_channel_identifier) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(error) => panic!("{error:?}"),
        }
    }

    pub(crate) fn global_multiplexer_access_point_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8, multiplexer_access_point_identifier: u8) -> GlobalMultiplexerAccessPointIdentifier {
        match GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(spacecraft_identifier, virtual_channel_identifier), multiplexer_access_point_identifier) {
            Ok(global_multiplexer_access_point_identifier) => global_multiplexer_access_point_identifier,
            Err(error) => panic!("{error:?}"),
        }
    }

    pub(crate) const TRANSFER_FRAME_LENGTH: usize = 64;
    pub(crate) const OTHER_SPACECRAFT_IDENTIFIER: u16 = 0x0042;
    pub(crate) const SERVICE_DATA_UNIT_IDENTIFIER: u32 = 7;
    pub(crate) const DIRECTIVE_IDENTIFIER: u32 = 9;
    const LOOPBACK_LENGTH: usize = 1024;
    const RECORD_DATA_LENGTH: usize = 64;
    const RECORD_COUNT: usize = 16;
    const NOTIFICATION_COUNT: usize = 32;

    pub(crate) fn expect<Value, Error: core::fmt::Debug>(result: Result<Value, Error>) -> Value {
        match result {
            Ok(value) => value,
            Err(error) => panic!("{error:?}"),
        }
    }

    pub(crate) fn master_channels() -> [MasterChannelManagedParameters<'static>; 2] {
        let mut other_master_channel = master_channel(TransferFrameType::VariableLength, false);

        other_master_channel.spacecraft_identifier = OTHER_SPACECRAFT_IDENTIFIER;

        [master_channel(TransferFrameType::VariableLength, false), other_master_channel]
    }

    pub(crate) fn virtual_channels() -> [VirtualChannelManagedParameters<'static>; 3] {
        let mut sequence_controlled_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 3, virtual_channel_access());

        sequence_controlled_virtual_channel.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;

        [virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels()), virtual_channel(TransferFrameType::VariableLength, 2, virtual_channel_packets()), sequence_controlled_virtual_channel]
    }

    pub(crate) fn externally_generated_transfer_frame<const LENGTH: usize>(transfer_frame_primary_header: [u8; 7]) -> [u8; LENGTH] {
        let mut transfer_frame = [0x5Au8; LENGTH];
        let transfer_frame_length = LENGTH - 1;
        let frame_length = expect(u16::try_from(transfer_frame_length));
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header.len();
        let frame_length_start = 4usize;
        let frame_length_end = 6usize;

        transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end].copy_from_slice(&transfer_frame_primary_header);
        transfer_frame[frame_length_start..frame_length_end].copy_from_slice(&frame_length.to_be_bytes());
        crate::function::test::encode_frame_error_control_field(&mut transfer_frame);
        transfer_frame
    }

    macro_rules! loopback_fixture {
        ($sending_end:ident, $receiving_end:ident) => {
            let physical_channel = crate::function::managed_parameters::test::physical_channel(crate::function::managed_parameters::TransferFrameType::VariableLength, crate::service::test::TRANSFER_FRAME_LENGTH, false);
            let master_channels = crate::service::test::master_channels();
            let virtual_channels = crate::service::test::virtual_channels();
            let master_channel = master_channels[0];

            crate::function::test::frame_operation_procedure_fixture!(frame_operation_procedure, 3, ccsds_cop1_rs::function::frame_operation_procedure::State::Active);

            let mut virtual_channel_generation_buffers = [[0u8; 2 * crate::service::test::TRANSFER_FRAME_LENGTH]; 3];
            let [virtual_channel_generation_buffer_1, virtual_channel_generation_buffer_2, virtual_channel_generation_buffer_3] = virtual_channel_generation_buffers.each_mut();

            let mut virtual_channel_generation_functions = [
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[0], None, crate::function::NoSpaceDataLinkSecurity, virtual_channel_generation_buffer_1)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[1], None, crate::function::NoSpaceDataLinkSecurity, virtual_channel_generation_buffer_2)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[2], Some(frame_operation_procedure), crate::function::NoSpaceDataLinkSecurity, virtual_channel_generation_buffer_3)),
            ];

            let mut processing_buffers = [[0u8; crate::service::test::TRANSFER_FRAME_LENGTH]; 5];
            let [multiplexer_access_point_packet_buffer, multiplexer_access_point_access_buffer, octet_stream_buffer, virtual_channel_packet_buffer, transfer_frame_data_field_buffer] = processing_buffers.each_mut();
            let mut multiplexer_access_point_packet_processing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 1, false, multiplexer_access_point_packet_buffer))];
            let mut multiplexer_access_point_access_service_data_unit_generation_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 2, multiplexer_access_point_access_buffer))];
            let mut multiplexer_access_point_octet_stream_processing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 3, octet_stream_buffer))];
            let multiplexer_access_point_multiplexing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction::new(virtual_channels[0]))];
            let mut virtual_channel_packet_processing_functions = [crate::service::test::expect(crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channels[1], false, virtual_channel_packet_buffer))];
            let virtual_channel_multiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction::new(physical_channel, master_channel))];
            let mut master_channel_generation_buffer = [0u8; crate::service::test::TRANSFER_FRAME_LENGTH];
            let mut master_channel_generation_functions = [crate::service::test::expect(crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction::new(physical_channel, master_channel, &virtual_channels, &mut master_channel_generation_buffer))];
            let mut master_channel_multiplexing_buffer = [0u8; crate::service::test::TRANSFER_FRAME_LENGTH];
            let master_channel_multiplexing_function = crate::service::test::expect(crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction::new(physical_channel, &master_channels, None, &mut master_channel_multiplexing_buffer));
            let mut all_frames_generation_buffer = [0u8; crate::service::test::TRANSFER_FRAME_LENGTH];
            let all_frames_generation_function = crate::service::test::expect(crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer));

            let virtual_channel_frame_services = [crate::service::test::global_virtual_channel_identifier(crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER, 0)];

            #[allow(unused_mut)]
            let mut $sending_end = crate::service::test::expect(crate::service::sending_end::sending_end::SendingEnd::new(
                &mut multiplexer_access_point_packet_processing_functions,
                &mut multiplexer_access_point_access_service_data_unit_generation_functions,
                &mut multiplexer_access_point_octet_stream_processing_functions,
                &multiplexer_access_point_multiplexing_functions,
                &mut virtual_channel_packet_processing_functions,
                &mut virtual_channel_generation_functions,
                &virtual_channel_multiplexing_functions,
                &mut master_channel_generation_functions,
                Some(master_channel_multiplexing_function),
                all_frames_generation_function,
                transfer_frame_data_field_buffer,
                &virtual_channel_frame_services,
                &[],
            ));

            let mut master_channel_frame_service_access_points: [crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint; 0] = [];
            let mut virtual_channel_frame_service_access_points = [crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint::new(crate::service::test::global_virtual_channel_identifier(crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER, 0))];
            let mut master_channel_reception_functions = [crate::service::test::expect(crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction::new(physical_channel, master_channel))];
            let mut virtual_channel_demultiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction::new(physical_channel, master_channel, &mut virtual_channel_frame_service_access_points))];

            let mut virtual_channel_reception_functions = [
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channels[0], None, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channels[1], None, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channels[2], Some(crate::function::test::frame_acceptance_and_reporting_mechanism(3)), crate::function::NoSpaceDataLinkSecurity)),
            ];

            let mut extraction_buffers = [[0u8; 2 * crate::service::test::TRANSFER_FRAME_LENGTH]; 4];
            let [virtual_channel_packet_extraction_buffer, virtual_channel_access_extraction_buffer, multiplexer_access_point_packet_extraction_buffer, multiplexer_access_point_access_extraction_buffer] = extraction_buffers.each_mut();
            let mut virtual_channel_packet_extraction_functions = [crate::service::test::expect(crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channels[1], crate::function::SpacePacketAndEncapsulationPacket, virtual_channel_packet_extraction_buffer))];
            let mut virtual_channel_access_service_data_unit_extractions = [(crate::service::test::global_virtual_channel_identifier(crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER, 3), crate::service::test::expect(crate::function::AccessServiceDataUnitExtraction::new(virtual_channel_access_extraction_buffer)))];
            let multiplexer_access_point_demultiplexing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction::new(&physical_channel, &master_channel, virtual_channels[0]))];
            let mut multiplexer_access_point_packet_extraction_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 1, crate::function::SpacePacketAndEncapsulationPacket, multiplexer_access_point_packet_extraction_buffer))];
            let mut multiplexer_access_point_access_service_data_unit_extraction_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 2, multiplexer_access_point_access_extraction_buffer))];
            let multiplexer_access_point_octet_stream_extraction_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_octet_stream_extraction_function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunction::new(&physical_channel, &master_channel, &virtual_channels[0], 3))];

            #[allow(unused_mut)]
            let mut $receiving_end = crate::service::test::expect(crate::service::receiving_end::receiving_end::ReceivingEnd::new(
                crate::service::test::expect(crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels)),
                Some(crate::service::test::expect(crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction::new(physical_channel, &master_channels, &mut master_channel_frame_service_access_points))),
                &mut master_channel_reception_functions,
                &mut virtual_channel_demultiplexing_functions,
                &mut virtual_channel_reception_functions,
                &mut virtual_channel_packet_extraction_functions,
                &mut virtual_channel_access_service_data_unit_extractions,
                &multiplexer_access_point_demultiplexing_functions,
                &mut multiplexer_access_point_packet_extraction_functions,
                &mut multiplexer_access_point_access_service_data_unit_extraction_functions,
                &multiplexer_access_point_octet_stream_extraction_functions,
            ));
        };
    }

    pub(crate) use loopback_fixture;

    pub(crate) struct NotificationRecorder {
        pub(crate) notifications: [Option<CommunicationsOperationProcedureNotification<TestParameters>>; NOTIFICATION_COUNT],
        pub(crate) count: usize,
    }

    impl NotificationRecorder {
        pub(crate) fn new() -> Self {
            Self { notifications: [None; NOTIFICATION_COUNT], count: 0 }
        }

        pub(crate) fn contains(&self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) -> bool {
            self.notifications.iter().flatten().any(|recorded| recorded == notification)
        }

        pub(crate) fn record(&mut self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) {
            self.notifications[self.count] = Some(*notification);
            self.count += 1;
        }
    }

    pub(crate) struct Loopback {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
        pub(crate) repetitions: [Option<u32>; RECORD_COUNT],
        pub(crate) count: usize,
        pub(crate) failing: bool,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self { buffer: [0; LOOPBACK_LENGTH], length: 0, repetitions: [None; RECORD_COUNT], count: 0, failing: false }
        }

        pub(crate) fn store(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) -> Result<(), ()> {
            if self.failing {
                return Err(());
            }

            let data_unit_start = self.length;
            let data_unit_end = data_unit_start + channel_coding_request.data_unit.len();

            self.buffer[data_unit_start..data_unit_end].copy_from_slice(channel_coding_request.data_unit);
            self.length = data_unit_end;
            self.repetitions[self.count] = channel_coding_request.repetitions;
            self.count += 1;

            Ok(())
        }

        pub(crate) fn received(&mut self) -> &mut [u8] {
            let received_start = 0usize;
            let received_end = self.length;

            &mut self.buffer[received_start..received_end]
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum RecordedIndication {
        MultiplexerAccessPointPacket,
        VirtualChannelPacket,
        MultiplexerAccessPointAccess,
        VirtualChannelAccess,
        OctetStream,
        MasterChannelOperationalControlField,
        VirtualChannelFrame,
        MasterChannelFrame,
        Insert,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct Record {
        pub(crate) indication: RecordedIndication,
        pub(crate) virtual_channel_identifier: Option<u8>,
        pub(crate) multiplexer_access_point_identifier: Option<u8>,
        pub(crate) service_type: Option<ServiceType>,
        pub(crate) loss_flag: Option<bool>,
        pub(crate) data: [u8; RECORD_DATA_LENGTH],
        pub(crate) length: usize,
    }

    impl Record {
        pub(crate) fn data(&self) -> &[u8] {
            let data_start = 0usize;
            let data_end = self.length;

            &self.data[data_start..data_end]
        }
    }

    pub(crate) struct Recorder {
        pub(crate) records: [Option<Record>; RECORD_COUNT],
        pub(crate) count: usize,
    }

    impl Recorder {
        pub(crate) fn new() -> Self {
            Self { records: [None; RECORD_COUNT], count: 0 }
        }

        fn record(&mut self, indication: RecordedIndication, virtual_channel_identifier: Option<u8>, multiplexer_access_point_identifier: Option<u8>, service_type: Option<ServiceType>, loss_flag: Option<bool>, data: &[u8]) {
            let mut record = Record { indication, virtual_channel_identifier, multiplexer_access_point_identifier, service_type, loss_flag, data: [0; RECORD_DATA_LENGTH], length: data.len() };
            let data_start = 0usize;
            let data_end = data.len();

            record.data[data_start..data_end].copy_from_slice(data);
            self.records[self.count] = Some(record);
            self.count += 1;
        }

        pub(crate) fn record_indication(&mut self, indication: Indication<'_>) {
            match indication {
                Indication::MultiplexerAccessPointPacketIndication(indication) => self.record(RecordedIndication::MultiplexerAccessPointPacket, Some(indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier), indication.quality_of_service, None, indication.packet),
                Indication::VirtualChannelPacketIndication(indication) => self.record(RecordedIndication::VirtualChannelPacket, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, None, indication.packet),
                Indication::MultiplexerAccessPointAccessIndication(indication) => self.record(RecordedIndication::MultiplexerAccessPointAccess, Some(indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier), indication.quality_of_service, indication.multiplexer_access_point_access_service_data_unit_loss_flag, indication.multiplexer_access_point_access_service_data_unit),
                Indication::VirtualChannelAccessIndication(indication) => self.record(RecordedIndication::VirtualChannelAccess, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, None, indication.virtual_channel_access_service_data_unit),
                Indication::OctetStreamIndication(indication) => self.record(RecordedIndication::OctetStream, Some(indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier), None, indication.octet_stream_data_loss_flag, indication.octet_stream_data),
                Indication::MasterChannelOperationalControlFieldIndication(indication) => self.record(RecordedIndication::MasterChannelOperationalControlField, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, None, indication.operational_control_field_service_data_unit_loss_flag, indication.operational_control_field_service_data_unit),
                Indication::VirtualChannelFrameIndication(indication) => self.record(RecordedIndication::VirtualChannelFrame, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, None, indication.frame_loss_flag, indication.frame),
                Indication::MasterChannelFrameIndication(indication) => self.record(RecordedIndication::MasterChannelFrame, None, None, None, indication.frame_loss_flag, indication.frame),
                Indication::InsertIndication(indication) => self.record(RecordedIndication::Insert, None, None, None, indication.insert_service_data_unit_loss_flag, indication.insert_service_data_unit),
            }
        }

        pub(crate) fn find(&self, indication: RecordedIndication) -> impl Iterator<Item = &Record> {
            self.records.iter().flatten().filter(move |record| record.indication == indication)
        }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    pub(crate) fn transfer<TimerImplementation: Timer, Security: ApplySecurity>(sending_end_outputs: &mut SendingEndOutputs<'_, '_, '_, '_, '_, '_, TestParameters, TimerImplementation, Security>, channel_coding: &mut Loopback, notification_recorder: &mut NotificationRecorder) -> Result<(), SendingEndError<Security::Error>> {
        loop {
            let accepted = match sending_end_outputs.poll() {
                Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))) => channel_coding.store(&channel_coding_request).is_ok(),
                Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                    notification_recorder.record(&communications_operation_procedure_notification);

                    continue;
                },
                Ok(None) => return Ok(()),
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(sending_end_error) = sending_end_outputs.response(accepted) {
                return Err(sending_end_error);
            }
        }
    }

    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub(crate) fn receive<Security: ProcessSecurity, Length: PacketLengthField>(receiving_end_indications: &mut ReceivingEndIndications<'_, '_, '_, '_, TestParameters, Security, Length>, recorder: &mut Recorder) -> Result<(), ReceivingEndError<Security::Error>> {
        loop {
            match receiving_end_indications.poll() {
                Ok(Some(indication)) => recorder.record_indication(indication),
                Ok(None) => return Ok(()),
                Err(receiving_end_error) => return Err(receiving_end_error),
            }
        }
    }

    #[test]
    fn validates_identifiers() {
        assert_eq!(MasterChannelIdentifier::new(0b0001, 1), Err(ServiceError::InvalidTransferFrameVersionNumber));
        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier(1), 64), Err(ServiceError::InvalidVirtualChannelIdentifier));
        assert_eq!(GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(1, 2), 16), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier));
        assert_eq!(global_multiplexer_access_point_identifier(1, 2, 15).multiplexer_access_point_identifier, 15);
    }

    #[test]
    fn reads_identifiers_from_headers() {
        let buffer = [0xC1, 0x23, 0x4D, 0x74, 0x01, 0x02, 0x80];

        match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => assert_eq!(GlobalMultiplexerAccessPointIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header), global_multiplexer_access_point_identifier(0x1234, 43, 10)),
            Err(error) => panic!("{error:?}"),
        }
    }

    #[test]
    fn maps_service_type_to_bypass_sequence_control_flag() {
        assert_eq!(BypassSequenceControlFlag::from(ServiceType::SequenceControlled), BypassSequenceControlFlag::SequenceControlled);
        assert_eq!(ServiceType::from(BypassSequenceControlFlag::Expedited), ServiceType::Expedited);
    }

    #[test]
    fn encodes_control_commands() {
        let mut buffer = [0xFFu8; 3];

        assert_eq!(TestParameters::encode_control_command(ControlCommand::SetReceiverFrameSequenceNumber(7), &mut buffer), Some(3));
        assert_eq!(TestParameters::decode_control_command(&buffer), Some(ControlCommand::SetReceiverFrameSequenceNumber(7)));
        assert_eq!(TestParameters::encode_control_command(ControlCommand::Unlock, &mut buffer), Some(1));
        assert_eq!(TestParameters::decode_control_command(&buffer[..1]), Some(ControlCommand::Unlock));
    }

    #[test]
    fn transfers_service_data_units_through_loopback() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let multiplexer_access_point_packet = space_packet::<12>(0x11);
        let multiplexer_access_point_access_service_data_unit: [u8; 20] = core::array::from_fn(|index| index as u8 + 1);
        let octet_stream_data = [0xA1u8, 0xA2, 0xA3];
        let virtual_channel_packet = space_packet::<10>(0x22);
        let virtual_channel_access_service_data_unit = [9u8, 8, 7];
        let virtual_channel_frame = externally_generated_transfer_frame::<14>([0xC1, 0x23, 0x40, 0x00, 0x00, 0x00, 0x81]);

        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest {
            packet: &multiplexer_access_point_packet,
            global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1),
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            quality_of_service: ServiceType::Expedited,
        };

        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest {
            multiplexer_access_point_access_service_data_unit: &multiplexer_access_point_access_service_data_unit,
            global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            quality_of_service: ServiceType::Expedited,
        };

        let octet_stream_request = OctetStreamRequest {
            octet_stream_data: &octet_stream_data,
            global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            quality_of_service: ServiceType::Expedited,
        };

        let virtual_channel_packet_request = VirtualChannelPacketRequest {
            packet: &virtual_channel_packet,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2),
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let virtual_channel_access_request = VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: &virtual_channel_access_service_data_unit,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::SequenceControlled,
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0) };

        let results = [
            sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.octet_stream_request(&octet_stream_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.virtual_channel_access_request(&virtual_channel_access_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.virtual_channel_frame_request(&virtual_channel_frame_request).map(|channel_coding_request| expect(channel_coding.store(&channel_coding_request))),
            transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder),
        ];

        assert!(results.iter().all(Result::is_ok), "{results:?}");
        assert_eq!(channel_coding.count, 6);

        let transfer_frame_data_field_notify_indication = TransferFrameDataFieldNotifyIndication {
            global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 3, 0),
            service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER),
            service_type: ServiceType::SequenceControlled,
            notification_type: NotificationType::AcceptResponseToRequestToTransferFrameDataUnit,
        };

        assert!(notification_recorder.contains(&CommunicationsOperationProcedureNotification::TransferFrameDataFieldNotifyIndication(transfer_frame_data_field_notify_indication)));

        let mut recorder = Recorder::new();
        let received = channel_coding.received();

        assert_eq!(receive(&mut receiving_end.receive(received), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 6);

        let multiplexer_access_point_packet_record = recorder.find(RecordedIndication::MultiplexerAccessPointPacket).next().map(|record| (record.virtual_channel_identifier, record.multiplexer_access_point_identifier, record.service_type, record.data() == multiplexer_access_point_packet));
        let multiplexer_access_point_access_record = recorder.find(RecordedIndication::MultiplexerAccessPointAccess).next().map(|record| (record.multiplexer_access_point_identifier, record.loss_flag, record.data() == multiplexer_access_point_access_service_data_unit));
        let octet_stream_record = recorder.find(RecordedIndication::OctetStream).next().map(|record| (record.multiplexer_access_point_identifier, record.loss_flag, record.data() == octet_stream_data));
        let virtual_channel_packet_record = recorder.find(RecordedIndication::VirtualChannelPacket).next().map(|record| (record.virtual_channel_identifier, record.data() == virtual_channel_packet));
        let virtual_channel_access_record = recorder.find(RecordedIndication::VirtualChannelAccess).next().map(|record| (record.virtual_channel_identifier, record.service_type, record.data() == virtual_channel_access_service_data_unit));
        let virtual_channel_frame_record = recorder.find(RecordedIndication::VirtualChannelFrame).next().map(|record| (record.virtual_channel_identifier, record.loss_flag, record.data() == virtual_channel_frame));

        assert_eq!(multiplexer_access_point_packet_record, Some((Some(1), Some(1), Some(ServiceType::Expedited), true)));
        assert_eq!(multiplexer_access_point_access_record, Some((Some(2), Some(false), true)));
        assert_eq!(octet_stream_record, Some((Some(3), Some(false), true)));
        assert_eq!(virtual_channel_packet_record, Some((Some(2), true)));
        assert_eq!(virtual_channel_access_record, Some((Some(3), Some(ServiceType::SequenceControlled), true)));
        assert_eq!(virtual_channel_frame_record, Some((Some(0), Some(false), true)));
    }

    #[test]
    fn transfers_master_channel_frames_through_loopback() {
        let mut channel_coding = Loopback::new();

        let physical_channel = crate::function::managed_parameters::test::physical_channel(TransferFrameType::VariableLength, TRANSFER_FRAME_LENGTH, false);
        let master_channels = master_channels();
        let virtual_channels = virtual_channels();
        let master_channel_frame_services = [master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER)];
        let mut multiplexer_access_point_packet_processing_functions: [MultiplexerAccessPointPacketProcessingFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_generation_functions: [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_octet_stream_processing_functions: [MultiplexerAccessPointOctetStreamProcessingFunction<'_>; 0] = [];
        let mut virtual_channel_packet_processing_functions: [VirtualChannelPacketProcessingFunction<'_, '_>; 0] = [];
        let mut virtual_channel_generation_functions: [VirtualChannelGenerationFunction<'_, '_, '_, '_, TestParameters, TestTimer, NoSpaceDataLinkSecurity>; 0] = [];
        let mut master_channel_generation_functions: [MasterChannelGenerationFunction<'_, '_>; 0] = [];
        let mut master_channel_multiplexing_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let master_channel_multiplexing_function = expect(MasterChannelMultiplexingFunction::new(physical_channel, &master_channels, None, &mut master_channel_multiplexing_buffer));
        let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let all_frames_generation_function = expect(AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer));
        let mut transfer_frame_data_field_buffer = [0u8; 0];

        let mut sending_end = expect(SendingEnd::new(
            &mut multiplexer_access_point_packet_processing_functions,
            &mut multiplexer_access_point_access_service_data_unit_generation_functions,
            &mut multiplexer_access_point_octet_stream_processing_functions,
            &[],
            &mut virtual_channel_packet_processing_functions,
            &mut virtual_channel_generation_functions,
            &[],
            &mut master_channel_generation_functions,
            Some(master_channel_multiplexing_function),
            all_frames_generation_function,
            &mut transfer_frame_data_field_buffer,
            &[],
            &master_channel_frame_services,
        ));

        let master_channel_frame = externally_generated_transfer_frame::<12>([0xC0, 0x04, 0x20, 0x00, 0x00, 0x00, 0x80]);
        let master_channel_frame_request = MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER) };
        let unmanaged_master_channel_frame_request = MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(SPACECRAFT_IDENTIFIER) };

        assert_eq!(sending_end.master_channel_frame_request(&unmanaged_master_channel_frame_request).map(|channel_coding_request| expect(channel_coding.store(&channel_coding_request))), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.master_channel_frame_request(&master_channel_frame_request).map(|channel_coding_request| expect(channel_coding.store(&channel_coding_request))), Ok(()));
        assert_eq!(channel_coding.count, 1);

        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER))];
        let mut master_channel_reception_functions: [MasterChannelReceptionFunction<'_>; 0] = [];
        let mut virtual_channel_demultiplexing_functions: [VirtualChannelDemultiplexingFunction<'_, '_>; 0] = [];
        let mut virtual_channel_reception_functions: [VirtualChannelReceptionFunction<'_, TestParameters, NoSpaceDataLinkSecurity>; 0] = [];
        let mut virtual_channel_packet_extraction_functions: [VirtualChannelPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut virtual_channel_access_service_data_unit_extractions: [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'_>); 0] = [];
        let mut multiplexer_access_point_packet_extraction_functions: [MultiplexerAccessPointPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_extraction_functions: [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'_>; 0] = [];

        let mut receiving_end = expect(ReceivingEnd::new(
            expect(AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels)),
            Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &master_channels, &mut master_channel_frame_service_access_points))),
            &mut master_channel_reception_functions,
            &mut virtual_channel_demultiplexing_functions,
            &mut virtual_channel_reception_functions,
            &mut virtual_channel_packet_extraction_functions,
            &mut virtual_channel_access_service_data_unit_extractions,
            &[],
            &mut multiplexer_access_point_packet_extraction_functions,
            &mut multiplexer_access_point_access_service_data_unit_extraction_functions,
            &[],
        ));

        let mut recorder = Recorder::new();
        let received = channel_coding.received();

        assert_eq!(receive(&mut receiving_end.receive(received), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 1);
        assert_eq!(recorder.find(RecordedIndication::MasterChannelFrame).next().map(|record| (record.loss_flag, record.data() == master_channel_frame)), Some((Some(false), true)));
    }

    #[test]
    fn transfers_only_idle_data_through_loopback() {
        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let physical_channel = crate::function::managed_parameters::test::physical_channel(TransferFrameType::FixedLength, 24, true);
        let master_channels = [master_channel(TransferFrameType::FixedLength, true)];
        let master_channel = master_channels[0];
        let master_channel_identifier = master_channel.master_channel_identifier();
        let mut multiplexer_access_point_packet_processing_functions: [MultiplexerAccessPointPacketProcessingFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_generation_functions: [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_octet_stream_processing_functions: [MultiplexerAccessPointOctetStreamProcessingFunction<'_>; 0] = [];
        let mut virtual_channel_packet_processing_functions: [VirtualChannelPacketProcessingFunction<'_, '_>; 0] = [];
        let mut virtual_channel_generation_functions: [VirtualChannelGenerationFunction<'_, '_, '_, '_, TestParameters, TestTimer, NoSpaceDataLinkSecurity>; 0] = [];
        let mut master_channel_generation_buffer = [0u8; 24];
        let mut master_channel_generation_functions = [expect(MasterChannelGenerationFunction::new(physical_channel, master_channel, &[], &mut master_channel_generation_buffer))];
        let mut master_channel_multiplexing_buffer = [0u8; 24];
        let master_channel_multiplexing_function = expect(MasterChannelMultiplexingFunction::new(physical_channel, &master_channels, Some(master_channel_identifier), &mut master_channel_multiplexing_buffer));
        let mut all_frames_generation_buffer = [0u8; 26];
        let all_frames_generation_function = expect(AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer));
        let mut transfer_frame_data_field_buffer = [0u8; 0];

        let mut sending_end = expect(SendingEnd::new(
            &mut multiplexer_access_point_packet_processing_functions,
            &mut multiplexer_access_point_access_service_data_unit_generation_functions,
            &mut multiplexer_access_point_octet_stream_processing_functions,
            &[],
            &mut virtual_channel_packet_processing_functions,
            &mut virtual_channel_generation_functions,
            &[],
            &mut master_channel_generation_functions,
            Some(master_channel_multiplexing_function),
            all_frames_generation_function,
            &mut transfer_frame_data_field_buffer,
            &[],
            &[],
        ));

        let operational_control_field_service_data_unit = [1u8, 2, 3, 4];
        let insert_service_data_unit = [0xABu8, 0xCD];
        let only_idle_data_global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 63);
        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &operational_control_field_service_data_unit, global_virtual_channel_identifier: only_idle_data_global_virtual_channel_identifier };
        let insert_request = InsertRequest { insert_service_data_unit: &insert_service_data_unit, physical_channel_name: physical_channel.physical_channel_name };

        let results = [sending_end.master_channel_operational_control_field_request(&master_channel_operational_control_field_request), sending_end.insert_request(&insert_request), transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder)];

        assert!(results.iter().all(Result::is_ok), "{results:?}");
        assert_eq!(channel_coding.count, 1);

        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_demultiplexing_functions: [VirtualChannelDemultiplexingFunction<'_, '_>; 0] = [];
        let mut virtual_channel_reception_functions: [VirtualChannelReceptionFunction<'_, TestParameters, NoSpaceDataLinkSecurity>; 0] = [];
        let mut virtual_channel_packet_extraction_functions: [VirtualChannelPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut virtual_channel_access_service_data_unit_extractions: [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'_>); 0] = [];
        let mut multiplexer_access_point_packet_extraction_functions: [MultiplexerAccessPointPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_extraction_functions: [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'_>; 0] = [];

        let mut receiving_end = expect(ReceivingEnd::new(
            expect(AllFramesReceptionFunction::new(physical_channel, &master_channels, &[])),
            None,
            &mut master_channel_reception_functions,
            &mut virtual_channel_demultiplexing_functions,
            &mut virtual_channel_reception_functions,
            &mut virtual_channel_packet_extraction_functions,
            &mut virtual_channel_access_service_data_unit_extractions,
            &[],
            &mut multiplexer_access_point_packet_extraction_functions,
            &mut multiplexer_access_point_access_service_data_unit_extraction_functions,
            &[],
        ));

        let mut recorder = Recorder::new();
        let received = channel_coding.received();

        assert_eq!(receive(&mut receiving_end.receive(received), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 2);
        assert_eq!(recorder.find(RecordedIndication::Insert).next().map(|record| (record.loss_flag, record.data() == insert_service_data_unit)), Some((None, true)));
        assert_eq!(recorder.find(RecordedIndication::MasterChannelOperationalControlField).next().map(|record| (record.virtual_channel_identifier, record.loss_flag, record.data() == operational_control_field_service_data_unit)), Some((Some(63), Some(false), true)));
    }
}

#[cfg(all(test, feature = "async"))]
pub(crate) mod async_test {
    use core::future::pending;
    use core::future::ready;

    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::error_type::ErrorType;
    use ccsds_io_rs::receive::Receive;

    use crate::function::ChannelCodingRequest;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::service::receiving_end::Indication;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::SendingEndInput;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::Recorder;
    use crate::service::test::TestParameters;

    const RECEIVED_LENGTH: usize = 4096;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIoError {
        Rejected,
        Exhausted,
    }

    pub(crate) struct TestChannelCoding {
        pub(crate) sent: Loopback,
        pub(crate) capacity: usize,
    }

    impl TestChannelCoding {
        pub(crate) fn new() -> Self {
            Self { sent: Loopback::new(), capacity: usize::MAX }
        }
    }

    impl ErrorType for TestChannelCoding {
        type Error = TestIoError;
    }

    impl<'a> Deliver<&'a ChannelCodingRequest<'a>> for TestChannelCoding {
        fn deliver(&mut self, channel_coding_request: &'a ChannelCodingRequest<'a>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.sent.count >= self.capacity {
                return ready(Err(TestIoError::Rejected));
            }

            match self.sent.store(channel_coding_request) {
                Ok(()) => ready(Ok(())),
                Err(()) => ready(Err(TestIoError::Rejected)),
            }
        }
    }

    pub(crate) struct TestNotifications {
        pub(crate) notifications: NotificationRecorder,
        pub(crate) failing: bool,
        pub(crate) provider_errors: usize,
    }

    impl TestNotifications {
        pub(crate) fn new() -> Self {
            Self { notifications: NotificationRecorder::new(), failing: false, provider_errors: 0 }
        }
    }

    impl ErrorType for TestNotifications {
        type Error = TestIoError;
    }

    impl Deliver<CommunicationsOperationProcedureNotification<TestParameters>> for TestNotifications {
        fn deliver(&mut self, communications_operation_procedure_notification: CommunicationsOperationProcedureNotification<TestParameters>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.notifications.record(&communications_operation_procedure_notification);

            ready(Ok(()))
        }
    }

    impl<ApplySecurityError> Deliver<SendingEndError<ApplySecurityError>> for TestNotifications {
        fn deliver(&mut self, _sending_end_error: SendingEndError<ApplySecurityError>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    pub(crate) struct TestChannelDecoding {
        pub(crate) received: [u8; RECEIVED_LENGTH],
        pub(crate) length: Option<usize>,
        pub(crate) failing: bool,
    }

    impl TestChannelDecoding {
        pub(crate) fn new() -> Self {
            Self { received: [0; RECEIVED_LENGTH], length: None, failing: false }
        }

        pub(crate) fn store(&mut self, data: &[u8]) {
            let data_start = 0usize;
            let data_end = data.len();

            self.received[data_start..data_end].copy_from_slice(data);
            self.length = Some(data_end);
        }
    }

    impl ErrorType for TestChannelDecoding {
        type Error = TestIoError;
    }

    impl Receive for TestChannelDecoding {
        type Item<'r> = &'r mut [u8];

        async fn receive<'r>(&mut self, buffer: &'r mut [u8]) -> Result<&'r mut [u8], TestIoError> {
            if self.failing {
                return Err(TestIoError::Rejected);
            }

            match self.length.take() {
                Some(length) => {
                    let data_start = 0usize;
                    let data_end = length;

                    buffer[data_start..data_end].copy_from_slice(&self.received[data_start..data_end]);

                    Ok(&mut buffer[data_start..data_end])
                },
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    pub(crate) struct TestUser {
        pub(crate) indications: Recorder,
        pub(crate) failing: bool,
    }

    impl TestUser {
        pub(crate) fn new() -> Self {
            Self { indications: Recorder::new(), failing: false }
        }
    }

    impl ErrorType for TestUser {
        type Error = TestIoError;
    }

    impl<'a> Deliver<Indication<'a>> for TestUser {
        fn deliver(&mut self, indication: Indication<'a>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.indications.record_indication(indication);

            ready(Ok(()))
        }
    }

    pub(crate) struct TestInputs<Input> {
        pub(crate) inputs: [Option<Input>; 4],
        pub(crate) pending_when_empty: bool,
    }

    impl<Input> TestInputs<Input> {
        pub(crate) fn new(inputs: [Option<Input>; 4], pending_when_empty: bool) -> Self {
            Self { inputs, pending_when_empty }
        }

        async fn next(&mut self) -> Result<Input, TestIoError> {
            match self.inputs.iter_mut().find_map(|entry| entry.take()) {
                Some(input) => Ok(input),
                None if self.pending_when_empty => pending().await,
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    impl<Input> ErrorType for TestInputs<Input> {
        type Error = TestIoError;
    }

    impl Receive for TestInputs<SendingEndInput<'static, &'static [u8], TestParameters>> {
        type Item<'i> = SendingEndInput<'i, &'i [u8], TestParameters>;

        async fn receive<'i>(&mut self, _buffer: &'i mut [u8]) -> Result<SendingEndInput<'i, &'i [u8], TestParameters>, TestIoError> {
            self.next().await
        }
    }
}

#[cfg(all(test, feature = "async"))]
mod async_end_to_end {
    use ccsds_io_rs::test_support::block_on;

    use crate::service::ServiceType;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestChannelDecoding;
    use crate::service::async_test::TestNotifications;
    use crate::service::async_test::TestUser;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::test::octet_stream_request;
    use crate::service::sending_end::sending_end::test::virtual_channel_access_request;
    use crate::service::test::RecordedIndication;
    use crate::service::test::loopback_fixture;

    #[test]
    fn transfers_service_data_units_through_the_async_ends() {
        loopback_fixture!(sending_end, receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let octet_stream_data = [0xA1u8, 0xA2, 0xA3];
        let virtual_channel_access_service_data_unit = [9u8, 8, 7];
        let mut buffer = [0u8; 1024];

        assert_eq!(block_on(async_sending_end.octet_stream_request(&octet_stream_request(&octet_stream_data, ServiceType::Expedited))), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &virtual_channel_access_service_data_unit, ServiceType::SequenceControlled))), Ok(()));
        assert_eq!(block_on(async_sending_end.release()), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 2);

        let sent_start = 0usize;
        let sent_end = async_sending_end.lower().sent.length;

        async_receiving_end.lower_mut().store(&async_sending_end.lower().sent.buffer[sent_start..sent_end]);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Ok(()));
        assert!(async_receiving_end.user().indications.find(RecordedIndication::OctetStream).next().is_some_and(|record| record.data() == octet_stream_data));
        assert!(async_receiving_end.user().indications.find(RecordedIndication::VirtualChannelAccess).next().is_some_and(|record| record.virtual_channel_identifier == Some(3) && record.data() == virtual_channel_access_service_data_unit));
    }
}
