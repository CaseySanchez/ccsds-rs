pub mod multiplexer_access_point_packet_service;
pub mod virtual_channel_packet_service;
pub mod multiplexer_access_point_access_service;
pub mod virtual_channel_access_service;
pub mod virtual_channel_frame_service;
pub mod master_channel_frame_service;
pub mod communications_operation_procedure_management_service;
pub mod sending_end;
pub mod receiving_end;

use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub trait TcSpaceDataLinkProtocolParameters {
    /// CCSDS 232.0-B-4 - 3.3.2.6 SDU ID
    type ServiceDataUnitIdentifier: Copy + core::fmt::Debug + PartialEq + Eq + 'static;

    /// CCSDS 232.0-B-4 - 3.9.2.3 Directive ID
    type DirectiveIdentifier: Copy + core::fmt::Debug + PartialEq + Eq + 'static;
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelIdentifier {
    pub transfer_frame_version_number: u8,
    pub spacecraft_identifier: u16,
}

impl MasterChannelIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(transfer_frame_version_number: u8, spacecraft_identifier: u16) -> Result<Self, ServiceError> {
        if transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(ServiceError::InvalidTransferFrameVersionNumber);
        }

        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidSpacecraftIdentifier);
        }

        Ok(Self { transfer_frame_version_number, spacecraft_identifier })
    }
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalVirtualChannelIdentifier {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub virtual_channel_identifier: u8,
}

impl GlobalVirtualChannelIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(master_channel_identifier: MasterChannelIdentifier, virtual_channel_identifier: u8) -> Result<Self, ServiceError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidVirtualChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, virtual_channel_identifier })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self {
            master_channel_identifier: MasterChannelIdentifier {
                transfer_frame_version_number: transfer_frame_primary_header.transfer_frame_version_number(),
                spacecraft_identifier: transfer_frame_primary_header.spacecraft_identifier(),
            },
            virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier(),
        }
    }
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalMultiplexerAccessPointIdentifier {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
}

impl GlobalMultiplexerAccessPointIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { global_virtual_channel_identifier, multiplexer_access_point_identifier })
    }
}

/// CCSDS 232.0-B-4 - 2.2.2 Service Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    SequenceControlled,
    Expedited,
}

impl From<ServiceType> for BypassFlag {
    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn from(service_type: ServiceType) -> BypassFlag {
        match service_type {
            ServiceType::SequenceControlled => BypassFlag::TypeA,
            ServiceType::Expedited => BypassFlag::TypeB,
        }
    }
}

impl From<BypassFlag> for ServiceType {
    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn from(bypass_flag: BypassFlag) -> ServiceType {
        match bypass_flag {
            BypassFlag::TypeA => ServiceType::SequenceControlled,
            BypassFlag::TypeB => ServiceType::Expedited,
        }
    }
}

/// CCSDS 232.0-B-4 - 3.3.2.9 Packet Quality Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketQualityIndicator {
    Complete,
    Partial,
}

/// CCSDS 232.0-B-4 - 3.3.2.10 Verification Status Code
pub use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::future::Future;

    use ccsds_cop1_rs::service::directive_notification::NotificationType as DirectiveNotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ChannelCodingRequest;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::test::SPACE_DATA_LINK_SECURITY;
    use crate::function::test::block_on;
    use crate::function::test::space_packet;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::TcSpaceDataLinkProtocolParameters;
    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    const LOOPBACK_LENGTH: usize = 4096;
    const RECORD_DATA_LENGTH: usize = 128;
    const RECORD_COUNT: usize = 16;
    const NOTIFICATION_COUNT: usize = 64;
    pub(crate) const SERVICE_DATA_UNIT_IDENTIFIER: u32 = 7;
    pub(crate) const DIRECTIVE_IDENTIFIER: u32 = 9;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct TestParameters;

    impl TcSpaceDataLinkProtocolParameters for TestParameters {
        type ServiceDataUnitIdentifier = u32;
        type DirectiveIdentifier = u32;
    }

    pub(crate) fn global_virtual_channel_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> GlobalVirtualChannelIdentifier {
        let master_channel_identifier = match MasterChannelIdentifier::new(0, spacecraft_identifier) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => panic!("invalid master channel identifier"),
        };

        match GlobalVirtualChannelIdentifier::new(master_channel_identifier, virtual_channel_identifier) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(_) => panic!("invalid global virtual channel identifier"),
        }
    }

    pub(crate) fn expect<Value, Error: core::fmt::Debug>(result: Result<Value, Error>) -> Value {
        match result {
            Ok(value) => value,
            Err(error) => panic!("{error:?}"),
        }
    }

    pub(crate) fn virtual_channels() -> [VirtualChannelManagedParameters<'static>; 4] {
        [
            virtual_channel(1, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS }),
            virtual_channel(2, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER }, space_data_link_security: None }),
            virtual_channel(3, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: Some(SPACE_DATA_LINK_SECURITY) }),
            virtual_channel(4, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None }),
        ]
    }

    pub(crate) fn multiplexer_access_point_channels() -> [MultiplexerAccessPointChannelManagedParameters<'static>; 2] {
        [
            multiplexer_access_point_channel(VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[0], MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER }, 32, None),
            multiplexer_access_point_channel(VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[1], MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 16, Some(SPACE_DATA_LINK_SECURITY)),
        ]
    }

    macro_rules! loopback_fixture {
        ($sending_end:ident, $receiving_end:ident, $master_channel_frame_service_access_points:expr) => {
            let physical_channel = crate::function::managed_parameters::test::physical_channel(true);
            let master_channel = crate::function::managed_parameters::test::master_channel();
            let virtual_channels = crate::service::test::virtual_channels();
            let multiplexer_access_point_channels = crate::service::test::multiplexer_access_point_channels();
            let virtual_channel_frame_service_access_points = [crate::service::test::global_virtual_channel_identifier(crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER, 4)];
            let mut wait_queue_buffers = [[0u8; crate::function::test::FRAME_DATA_UNIT_LENGTH]; 4];
            let mut sent_queue_buffers = [[[0u8; crate::function::test::FRAME_DATA_UNIT_LENGTH]; crate::function::test::SENT_QUEUE_LENGTH]; 4];
            let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffers| buffers.each_mut().map(|buffer| ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry::new(buffer)));
            let [wait_queue_buffer_1, wait_queue_buffer_2, wait_queue_buffer_3, wait_queue_buffer_4] = wait_queue_buffers.each_mut();
            let [sent_queue_entries_1, sent_queue_entries_2, sent_queue_entries_3, sent_queue_entries_4] = sent_queue_entries.each_mut();
            let mut generation_buffers = [[0u8; crate::function::test::TRANSFER_FRAME_BUFFER_LENGTH]; 4];
            let [generation_buffer_1, generation_buffer_2, generation_buffer_3, generation_buffer_4] = generation_buffers.each_mut();
            let active = ccsds_cop1_rs::function::frame_operation_procedure::State::Active;

            let mut virtual_channel_generation_functions = [
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[0], &multiplexer_access_point_channels, crate::function::test::frame_operation_procedure(1, wait_queue_buffer_1, sent_queue_entries_1, active), crate::function::test::ToySecurity, generation_buffer_1)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[1], &[], crate::function::test::frame_operation_procedure(2, wait_queue_buffer_2, sent_queue_entries_2, active), crate::function::test::ToySecurity, generation_buffer_2)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[2], &[], crate::function::test::frame_operation_procedure(3, wait_queue_buffer_3, sent_queue_entries_3, active), crate::function::test::ToySecurity, generation_buffer_3)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[3], &[], crate::function::test::frame_operation_procedure(4, wait_queue_buffer_4, sent_queue_entries_4, active), crate::function::test::ToySecurity, generation_buffer_4)),
            ];

            let multiplexer_access_point_packet_processing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction::new(multiplexer_access_point_channels[0]))];
            let multiplexer_access_point_generation_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunction::new(multiplexer_access_point_channels[1]))];
            let multiplexer_access_point_multiplexing_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction::new(virtual_channels[0]))];
            let virtual_channel_packet_processing_functions = [crate::service::test::expect(crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction::new(virtual_channels[1]))];
            let virtual_channel_multiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction::new(&physical_channel, master_channel))];
            let master_channel_multiplexing_function = crate::service::test::expect(crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction::new(physical_channel));
            let all_frames_generation_function = crate::service::test::expect(crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction::new(physical_channel));
            let mut transfer_frame_buffer = [0u8; 1024];

            #[allow(unused_mut)]
            let mut $sending_end = crate::service::sending_end::sending_end::SendingEnd::new(
                &multiplexer_access_point_packet_processing_functions,
                &multiplexer_access_point_generation_functions,
                &multiplexer_access_point_multiplexing_functions,
                &virtual_channel_packet_processing_functions,
                &mut virtual_channel_generation_functions,
                &virtual_channel_multiplexing_functions,
                Some(master_channel_multiplexing_function),
                all_frames_generation_function,
                crate::service::test::Loopback::new(),
                crate::service::test::NotificationRecorder::new(),
                &mut transfer_frame_buffer,
            );

            let mut virtual_channel_reception_functions = [
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, virtual_channels[0], &multiplexer_access_point_channels, crate::function::test::frame_acceptance_and_reporting_mechanism(1), crate::function::test::ToySecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, virtual_channels[1], &[], crate::function::test::frame_acceptance_and_reporting_mechanism(2), crate::function::test::ToySecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, virtual_channels[2], &[], crate::function::test::frame_acceptance_and_reporting_mechanism(3), crate::function::test::ToySecurity)),
            ];

            let mut packet_extraction_buffer = [0u8; 128];
            let mut reassembly_buffer = [0u8; 64];
            let mut multiplexer_access_point_packet_extraction_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channels[0], crate::function::test::SpacePacketLengthField, &mut packet_extraction_buffer))];
            let mut multiplexer_access_point_reception_functions = [crate::service::test::expect(crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction::new(multiplexer_access_point_channels[1], &mut reassembly_buffer))];
            let multiplexer_access_point_demultiplexing_functions = [crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction::new(crate::service::test::global_virtual_channel_identifier(crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER, 1), &multiplexer_access_point_channels)];
            let virtual_channel_demultiplexing_functions = [crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction::new(master_channel, &virtual_channel_frame_service_access_points)];
            let virtual_channel_packet_extraction_functions = [crate::service::test::expect(crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction::new(virtual_channels[1], crate::function::test::SpacePacketLengthField))];

            #[allow(unused_mut)]
            let mut $receiving_end = crate::service::receiving_end::receiving_end::ReceivingEnd::new(
                crate::service::test::expect(crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction::new(physical_channel)),
                crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction::new($master_channel_frame_service_access_points),
                &virtual_channel_demultiplexing_functions,
                &mut virtual_channel_reception_functions,
                &multiplexer_access_point_demultiplexing_functions,
                &mut multiplexer_access_point_packet_extraction_functions,
                &mut multiplexer_access_point_reception_functions,
                &virtual_channel_packet_extraction_functions,
            );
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

        fn record(&mut self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) {
            self.notifications[self.count] = Some(*notification);
            self.count += 1;
        }

        pub(crate) fn contains(&self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) -> bool {
            self.notifications.iter().flatten().any(|recorded| recorded == notification)
        }
    }

    impl SyncSender<CommunicationsOperationProcedureNotification<TestParameters>> for NotificationRecorder {
        type Error = Infallible;

        fn send(&mut self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) -> Result<(), Self::Error> {
            self.record(notification);

            Ok(())
        }
    }

    impl AsyncSender<CommunicationsOperationProcedureNotification<TestParameters>> for NotificationRecorder {
        type Error = Infallible;

        fn send(&mut self, notification: &CommunicationsOperationProcedureNotification<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            self.record(notification);

            async { Ok(()) }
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

        fn store(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) -> Result<(), ()> {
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

    impl<'a> SyncSender<ChannelCodingRequest<'a>> for Loopback {
        type Error = ();

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> Result<(), Self::Error> {
            self.store(channel_coding_request)
        }
    }

    impl<'a> AsyncSender<ChannelCodingRequest<'a>> for Loopback {
        type Error = ();

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = self.store(channel_coding_request);

            async move { result }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Indication {
        MultiplexerAccessPointPacket,
        VirtualChannelPacket,
        MultiplexerAccessPointAccess,
        VirtualChannelAccess,
        VirtualChannelFrame,
        MasterChannelFrame,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct Record {
        pub(crate) indication: Indication,
        pub(crate) virtual_channel_identifier: Option<u8>,
        pub(crate) multiplexer_access_point_identifier: Option<u8>,
        pub(crate) service_type: Option<ServiceType>,
        pub(crate) packet_quality_indicator: Option<PacketQualityIndicator>,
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

        fn record(&mut self, indication: Indication, virtual_channel_identifier: Option<u8>, multiplexer_access_point_identifier: Option<u8>, service_type: Option<ServiceType>, packet_quality_indicator: Option<PacketQualityIndicator>, data: &[u8]) {
            let mut record = Record { indication, virtual_channel_identifier, multiplexer_access_point_identifier, service_type, packet_quality_indicator, data: [0; RECORD_DATA_LENGTH], length: data.len() };
            let data_start = 0usize;
            let data_end = data.len();

            record.data[data_start..data_end].copy_from_slice(data);
            self.records[self.count] = Some(record);
            self.count += 1;
        }

        pub(crate) fn find(&self, indication: Indication) -> impl Iterator<Item = &Record> {
            self.records.iter().flatten().filter(move |record| record.indication == indication)
        }
    }

    macro_rules! recorder_senders {
        ($indication:ty, $record:expr) => {
            impl<'a> SyncSender<$indication> for Recorder {
                type Error = Infallible;

                fn send(&mut self, indication: &$indication) -> Result<(), Self::Error> {
                    let record: fn(&mut Recorder, &$indication) = $record;

                    record(self, indication);

                    Ok(())
                }
            }

            impl<'a> AsyncSender<$indication> for Recorder {
                type Error = Infallible;

                fn send(&mut self, indication: &$indication) -> impl Future<Output = Result<(), Self::Error>> {
                    let record: fn(&mut Recorder, &$indication) = $record;

                    record(self, indication);

                    async { Ok(()) }
                }
            }
        };
    }

    recorder_senders!(MultiplexerAccessPointPacketIndication<'a>, |recorder, indication| recorder.record(Indication::MultiplexerAccessPointPacket, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.multiplexer_access_point_identifier), indication.service_type, indication.packet_quality_indicator, indication.packet.buffer));
    recorder_senders!(VirtualChannelPacketIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelPacket, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, indication.packet_quality_indicator, indication.packet.buffer));
    recorder_senders!(MultiplexerAccessPointAccessIndication<'a>, |recorder, indication| recorder.record(Indication::MultiplexerAccessPointAccess, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.multiplexer_access_point_identifier), indication.service_type, None, indication.multiplexer_access_point_service_data_unit.buffer));
    recorder_senders!(VirtualChannelAccessIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelAccess, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, None, indication.virtual_channel_access_service_data_unit.buffer));
    recorder_senders!(VirtualChannelFrameIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelFrame, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, None, None, indication.frame.buffer));
    recorder_senders!(MasterChannelFrameIndication<'a>, |recorder, indication| recorder.record(Indication::MasterChannelFrame, None, None, None, None, indication.frame.buffer));

    macro_rules! failing_senders {
        ($($indication:ty),*) => {
            $(
                impl<'a> SyncSender<$indication> for FailingUser {
                    type Error = ();

                    fn send(&mut self, _indication: &$indication) -> Result<(), Self::Error> {
                        Err(())
                    }
                }

                impl<'a> AsyncSender<$indication> for FailingUser {
                    type Error = ();

                    fn send(&mut self, _indication: &$indication) -> impl Future<Output = Result<(), Self::Error>> {
                        async { Err(()) }
                    }
                }
            )*
        };
    }

    pub(crate) struct FailingUser;

    failing_senders!(MultiplexerAccessPointPacketIndication<'a>, VirtualChannelPacketIndication<'a>, MultiplexerAccessPointAccessIndication<'a>, VirtualChannelAccessIndication<'a>, VirtualChannelFrameIndication<'a>, MasterChannelFrameIndication<'a>);

    #[test]
    fn validates_identifiers() {
        assert_eq!(MasterChannelIdentifier::new(1, 0), Err(ServiceError::InvalidTransferFrameVersionNumber));
        assert_eq!(MasterChannelIdentifier::new(0, 0x400), Err(ServiceError::InvalidSpacecraftIdentifier));

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 };

        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier, 64), Err(ServiceError::InvalidVirtualChannelIdentifier));
        assert_eq!(GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(1, 2), 64), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier));
        assert!(GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(1, 2), 63).is_ok());
    }

    #[test]
    fn maps_service_type_to_bypass_flag() {
        assert_eq!(BypassFlag::from(ServiceType::SequenceControlled), BypassFlag::TypeA);
        assert_eq!(BypassFlag::from(ServiceType::Expedited), BypassFlag::TypeB);
        assert_eq!(ServiceType::from(BypassFlag::TypeA), ServiceType::SequenceControlled);
        assert_eq!(ServiceType::from(BypassFlag::TypeB), ServiceType::Expedited);
    }

    fn assert_loopback(asynchronous: bool) {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let multiplexer_access_point_packet = space_packet::<12>(0x11);
        let multiplexer_access_point_service_data_unit: [u8; 20] = core::array::from_fn(|index| index as u8 + 1);
        let virtual_channel_packet = space_packet::<10>(0x22);
        let virtual_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 4, true);
        let virtual_channel_access_service_data_unit = [9u8, 8, 7];
        let sequence_controlled_service_data_unit = [6u8, 5];

        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest {
            packet: Packet::new(&multiplexer_access_point_packet),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1),
            multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[0],
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest {
            multiplexer_access_point_service_data_unit: MultiplexerAccessPointServiceDataUnit::new(&multiplexer_access_point_service_data_unit),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1),
            multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[1],
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let virtual_channel_packet_request = VirtualChannelPacketRequest {
            packet: Packet::new(&virtual_channel_packet),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2),
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let virtual_channel_access_request = VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&virtual_channel_access_service_data_unit),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let sequence_controlled_request = VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&sequence_controlled_service_data_unit),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::SequenceControlled,
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: expect(TcTransferFrame::new(&virtual_channel_frame, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4) };
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) };

        let results = if asynchronous {
            [
                block_on(AsyncSender::send(&mut sending_end, &multiplexer_access_point_packet_request)),
                block_on(AsyncSender::send(&mut sending_end, &multiplexer_access_point_access_request)),
                block_on(AsyncSender::send(&mut sending_end, &virtual_channel_packet_request)),
                block_on(AsyncSender::send(&mut sending_end, &virtual_channel_access_request)),
                block_on(AsyncSender::send(&mut sending_end, &sequence_controlled_request)),
                block_on(AsyncSender::send(&mut sending_end, &virtual_channel_frame_request)),
                block_on(AsyncSender::send(&mut sending_end, &directive_request)),
            ]
        } else {
            [
                SyncSender::send(&mut sending_end, &multiplexer_access_point_packet_request),
                SyncSender::send(&mut sending_end, &multiplexer_access_point_access_request),
                SyncSender::send(&mut sending_end, &virtual_channel_packet_request),
                SyncSender::send(&mut sending_end, &virtual_channel_access_request),
                SyncSender::send(&mut sending_end, &sequence_controlled_request),
                SyncSender::send(&mut sending_end, &virtual_channel_frame_request),
                SyncSender::send(&mut sending_end, &directive_request),
            ]
        };

        assert!(results.iter().all(Result::is_ok), "{results:?}");
        assert_eq!(sending_end.channel_coding.count, 7);
        assert!(sending_end.communications_operation_procedure_management_service_user.contains(&CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: DirectiveNotificationType::PositiveConfirmResponseToDirective })));

        let mut recorder = Recorder::new();
        let received = sending_end.channel_coding.received();

        let result = if asynchronous { block_on(receiving_end.receive_async(received, &mut recorder)) } else { receiving_end.receive_sync(received, &mut recorder) };

        assert_eq!(result, Ok(()));
        assert_eq!(recorder.count, 6);

        let mut multiplexer_access_point_packets = recorder.find(Indication::MultiplexerAccessPointPacket);

        assert_eq!(multiplexer_access_point_packets.next().map(|record| (record.virtual_channel_identifier, record.multiplexer_access_point_identifier, record.data() == multiplexer_access_point_packet)), Some((Some(1), Some(5), true)));
        assert_eq!(multiplexer_access_point_packets.next(), None);

        let mut multiplexer_access_point_accesses = recorder.find(Indication::MultiplexerAccessPointAccess);

        assert_eq!(multiplexer_access_point_accesses.next().map(|record| (record.virtual_channel_identifier, record.multiplexer_access_point_identifier, record.data() == multiplexer_access_point_service_data_unit)), Some((Some(1), Some(6), true)));
        assert_eq!(multiplexer_access_point_accesses.next(), None);

        let mut virtual_channel_packets = recorder.find(Indication::VirtualChannelPacket);

        assert_eq!(virtual_channel_packets.next().map(|record| (record.virtual_channel_identifier, record.data() == virtual_channel_packet)), Some((Some(2), true)));
        assert_eq!(virtual_channel_packets.next(), None);

        let mut virtual_channel_accesses = recorder.find(Indication::VirtualChannelAccess);

        assert_eq!(virtual_channel_accesses.next().map(|record| (record.virtual_channel_identifier, record.service_type, record.data() == virtual_channel_access_service_data_unit)), Some((Some(3), Some(ServiceType::Expedited), true)));
        assert_eq!(virtual_channel_accesses.next(), None);

        let virtual_channel_frame_start = 0usize;
        let virtual_channel_frame_end = virtual_channel_frame.len() - FRAME_ERROR_CONTROL_FIELD_LENGTH;
        let mut virtual_channel_frames = recorder.find(Indication::VirtualChannelFrame);

        assert!(virtual_channel_frames.next().is_some_and(|record| record.virtual_channel_identifier == Some(4)));
        assert!(virtual_channel_frames.next().is_some_and(|record| record.virtual_channel_identifier == Some(4) && record.data()[virtual_channel_frame_start..virtual_channel_frame_end] == virtual_channel_frame[virtual_channel_frame_start..virtual_channel_frame_end]));
        assert_eq!(virtual_channel_frames.next(), None);
    }

    #[test]
    fn transfers_service_data_units_through_loopback_synchronously() {
        assert_loopback(false);
    }

    #[test]
    fn transfers_service_data_units_through_loopback_asynchronously() {
        assert_loopback(true);
    }

    fn assert_master_channel_frame_loopback(asynchronous: bool) {
        let master_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2).master_channel_identifier;
        let master_channel_frame_service_access_points = [master_channel_identifier];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let master_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 2, true);
        let master_channel_frame_request = MasterChannelFrameRequest { frame: expect(TcTransferFrame::new(&master_channel_frame, true)), master_channel_identifier };

        let result = if asynchronous { block_on(AsyncSender::send(&mut sending_end, &master_channel_frame_request)) } else { SyncSender::send(&mut sending_end, &master_channel_frame_request) };

        assert_eq!(result, Ok(()));

        let mut recorder = Recorder::new();
        let received = sending_end.channel_coding.received();

        let result = if asynchronous { block_on(receiving_end.receive_async(received, &mut recorder)) } else { receiving_end.receive_sync(received, &mut recorder) };

        assert_eq!(result, Ok(()));
        assert_eq!(recorder.count, 1);
        assert!(recorder.find(Indication::MasterChannelFrame).next().is_some_and(|record| record.data() == master_channel_frame));
    }

    #[test]
    fn transfers_master_channel_frames_through_loopback_synchronously() {
        assert_master_channel_frame_loopback(false);
    }

    #[test]
    fn transfers_master_channel_frames_through_loopback_asynchronously() {
        assert_master_channel_frame_loopback(true);
    }
}
