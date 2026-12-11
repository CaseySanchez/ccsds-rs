pub mod virtual_channel_packet_service;
pub mod virtual_channel_access_service;
pub mod virtual_channel_frame_secondary_header_service;
pub mod virtual_channel_operational_control_field_service;
pub mod virtual_channel_frame_service;
pub mod master_channel_frame_secondary_header_service;
pub mod master_channel_operational_control_field_service;
pub mod master_channel_frame_service;
pub mod sending_end;
pub mod receiving_end;

use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::PACKET_ORDER_FLAG_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidPacketOrderFlag,
    InvalidSegmentLengthIdentifier,
    InvalidFirstHeaderPointer,
}

/// CCSDS 132.0-B-3 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelIdentifier {
    pub transfer_frame_version_number: u8,
    pub spacecraft_identifier: u16,
}

impl MasterChannelIdentifier {
    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn new(transfer_frame_version_number: u8, spacecraft_identifier: u16) -> Result<Self, ServiceError> {
        if transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(ServiceError::InvalidTransferFrameVersionNumber);
        }

        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidSpacecraftIdentifier);
        }

        Ok(Self { transfer_frame_version_number, spacecraft_identifier })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        let master_channel_identifier = transfer_frame_primary_header.master_channel_identifier();

        Self {
            transfer_frame_version_number: master_channel_identifier.transfer_frame_version_number(),
            spacecraft_identifier: master_channel_identifier.spacecraft_identifier(),
        }
    }
}

/// CCSDS 132.0-B-3 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalVirtualChannelIdentifier {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub virtual_channel_identifier: u8,
}

impl GlobalVirtualChannelIdentifier {
    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn new(master_channel_identifier: MasterChannelIdentifier, virtual_channel_identifier: u8) -> Result<Self, ServiceError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidVirtualChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, virtual_channel_identifier })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self {
            master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(transfer_frame_primary_header),
            virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier(),
        }
    }
}

/// CCSDS 132.0-B-3 - 3.3.2.5 Packet Quality Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketQualityIndicator {
    Complete,
    Partial,
}

/// CCSDS 132.0-B-3 - 3.3.2.6 Verification Status Code
pub use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;

/// CCSDS 132.0-B-3 - 3.4.2.3 VCA Status Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelAccessStatusFields {
    pub packet_order_flag: u8,
    pub segment_length_identifier: u8,
    pub first_header_pointer: u16,
}

impl VirtualChannelAccessStatusFields {
    /// CCSDS 132.0-B-3 - 3.4.2.3 VCA Status Fields
    pub fn new(packet_order_flag: u8, segment_length_identifier: u8, first_header_pointer: u16) -> Result<Self, ServiceError> {
        if packet_order_flag > PACKET_ORDER_FLAG_MAXIMUM {
            return Err(ServiceError::InvalidPacketOrderFlag);
        }

        if segment_length_identifier > SEGMENT_LENGTH_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidSegmentLengthIdentifier);
        }

        if first_header_pointer > FIRST_HEADER_POINTER_MAXIMUM {
            return Err(ServiceError::InvalidFirstHeaderPointer);
        }

        Ok(Self { packet_order_flag, segment_length_identifier, first_header_pointer })
    }
}

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceError;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::sending_end::ChannelCodingRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_indication::VirtualChannelFrameSecondaryHeaderIndication;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
    use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_indication::MasterChannelFrameSecondaryHeaderIndication;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    pub(crate) const TRANSFER_FRAME_LENGTH: usize = 32;
    pub(crate) const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 3] = [0, 1, 2];
    pub(crate) const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];
    pub(crate) const LONG_SPACE_PACKET: [u8; 12] = [0x00, 0x01, 0xC0, 0x00, 0x00, 0x05, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    pub(crate) const SHORT_SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
    const LOOPBACK_LENGTH: usize = 512;
    const RECORD_COUNT: usize = 8;
    const RECORD_LENGTH: usize = 32;

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    pub(crate) struct Loopback {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self { buffer: [0u8; LOOPBACK_LENGTH], length: 0 }
        }
    }

    impl SyncSender<ChannelCodingRequest<'_>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) -> Result<(), Self::Error> {
            let transfer_frame_start = self.length;
            let transfer_frame_end = transfer_frame_start + channel_coding_request.transfer_frame.len();

            self.buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(channel_coding_request.transfer_frame);
            self.length = transfer_frame_end;

            Ok(())
        }
    }

    impl AsyncSender<ChannelCodingRequest<'_>> for Loopback {
        type Error = Infallible;

        async fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, channel_coding_request)
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingUser {
        pub(crate) packets: [[u8; RECORD_LENGTH]; RECORD_COUNT],
        pub(crate) packet_lengths: [usize; RECORD_COUNT],
        pub(crate) packet_global_virtual_channel_identifiers: [Option<GlobalVirtualChannelIdentifier>; RECORD_COUNT],
        pub(crate) packet_quality_indicators: [Option<PacketQualityIndicator>; RECORD_COUNT],
        pub(crate) packet_count: usize,
        pub(crate) virtual_channel_access_service_data_unit: [u8; RECORD_LENGTH],
        pub(crate) virtual_channel_access_count: usize,
        pub(crate) virtual_channel_frame_secondary_header_service_data_unit: [u8; 2],
        pub(crate) virtual_channel_frame_secondary_header_count: usize,
        pub(crate) virtual_channel_operational_control_field_count: usize,
        pub(crate) virtual_channel_frame_count: usize,
        pub(crate) master_channel_frame_secondary_header_count: usize,
        pub(crate) master_channel_operational_control_field_service_data_unit: [u8; 4],
        pub(crate) master_channel_operational_control_field_count: usize,
        pub(crate) master_channel_frame_count: usize,
        pub(crate) frame_loss_flags: [Option<bool>; RECORD_COUNT],
        pub(crate) frame_loss_flag_count: usize,
        pub(crate) loss_flags: bool,
    }

    impl RecordingUser {
        pub(crate) fn packet(&self, index: usize) -> &[u8] {
            &self.packets[index][..self.packet_lengths[index]]
        }
    }

    impl SyncSender<VirtualChannelPacketIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &VirtualChannelPacketIndication<'_>) -> Result<(), Self::Error> {
            self.packets[self.packet_count][..indication.packet.buffer.len()].copy_from_slice(indication.packet.buffer);
            self.packet_lengths[self.packet_count] = indication.packet.buffer.len();
            self.packet_global_virtual_channel_identifiers[self.packet_count] = Some(indication.global_virtual_channel_identifier);
            self.packet_quality_indicators[self.packet_count] = indication.packet_quality_indicator;
            self.packet_count += 1;

            Ok(())
        }
    }

    impl AsyncSender<VirtualChannelPacketIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &VirtualChannelPacketIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<VirtualChannelAccessIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &VirtualChannelAccessIndication<'_>) -> Result<(), Self::Error> {
            self.virtual_channel_access_service_data_unit[..indication.virtual_channel_access_service_data_unit.buffer.len()].copy_from_slice(indication.virtual_channel_access_service_data_unit.buffer);
            self.virtual_channel_access_count += 1;

            Ok(())
        }
    }

    impl AsyncSender<VirtualChannelAccessIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &VirtualChannelAccessIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<VirtualChannelFrameSecondaryHeaderIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &VirtualChannelFrameSecondaryHeaderIndication<'_>) -> Result<(), Self::Error> {
            self.virtual_channel_frame_secondary_header_service_data_unit[..indication.frame_secondary_header_service_data_unit.buffer.len()].copy_from_slice(indication.frame_secondary_header_service_data_unit.buffer);
            self.virtual_channel_frame_secondary_header_count += 1;

            Ok(())
        }
    }

    impl AsyncSender<VirtualChannelFrameSecondaryHeaderIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &VirtualChannelFrameSecondaryHeaderIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<VirtualChannelOperationalControlFieldIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &VirtualChannelOperationalControlFieldIndication<'_>) -> Result<(), Self::Error> {
            self.virtual_channel_operational_control_field_count += 1;
            self.loss_flags |= indication.operational_control_field_service_data_unit_loss_flag == Some(true);

            Ok(())
        }
    }

    impl AsyncSender<VirtualChannelOperationalControlFieldIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &VirtualChannelOperationalControlFieldIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<VirtualChannelFrameIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &VirtualChannelFrameIndication<'_>) -> Result<(), Self::Error> {
            self.virtual_channel_frame_count += 1;
            self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
            self.frame_loss_flag_count += 1;

            Ok(())
        }
    }

    impl AsyncSender<VirtualChannelFrameIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &VirtualChannelFrameIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<MasterChannelFrameSecondaryHeaderIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &MasterChannelFrameSecondaryHeaderIndication<'_>) -> Result<(), Self::Error> {
            self.master_channel_frame_secondary_header_count += 1;
            self.loss_flags |= indication.frame_secondary_header_service_data_unit_loss_flag == Some(true);

            Ok(())
        }
    }

    impl AsyncSender<MasterChannelFrameSecondaryHeaderIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &MasterChannelFrameSecondaryHeaderIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<MasterChannelOperationalControlFieldIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &MasterChannelOperationalControlFieldIndication<'_>) -> Result<(), Self::Error> {
            self.master_channel_operational_control_field_service_data_unit.copy_from_slice(indication.operational_control_field_service_data_unit.buffer);
            self.master_channel_operational_control_field_count += 1;
            self.loss_flags |= indication.operational_control_field_service_data_unit_loss_flag == Some(true);

            Ok(())
        }
    }

    impl AsyncSender<MasterChannelOperationalControlFieldIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &MasterChannelOperationalControlFieldIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    impl SyncSender<MasterChannelFrameIndication<'_>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, indication: &MasterChannelFrameIndication<'_>) -> Result<(), Self::Error> {
            self.master_channel_frame_count += 1;
            self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
            self.frame_loss_flag_count += 1;

            Ok(())
        }
    }

    impl AsyncSender<MasterChannelFrameIndication<'_>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &MasterChannelFrameIndication<'_>) -> Result<(), Self::Error> {
            SyncSender::send(self, indication)
        }
    }

    macro_rules! loopback_fixture {
        ($sending_end:ident, $receiving_end:ident) => {
            let physical_channel = crate::function::managed_parameters::test::physical_channel(crate::service::test::TRANSFER_FRAME_LENGTH);
            let master_channel = crate::function::managed_parameters::MasterChannelManagedParameters { valid_virtual_channel_identifiers: &crate::service::test::VALID_VIRTUAL_CHANNEL_IDENTIFIERS, ..crate::function::managed_parameters::test::master_channel(None, true) };
            let packet_transfer = crate::function::managed_parameters::PacketTransferManagedParameters { valid_packet_version_numbers: &crate::service::test::VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 16, incomplete_packets_required: false, idle_packet: crate::function::managed_parameters::IdlePacket::SpacePacket };
            let virtual_channel_0 = crate::function::managed_parameters::VirtualChannelManagedParameters { virtual_channel_identifier: 0, data_field_content: crate::function::managed_parameters::DataFieldContent::Packets(packet_transfer), ..crate::function::managed_parameters::test::virtual_channel(None, false, None) };
            let virtual_channel_1 = crate::function::managed_parameters::VirtualChannelManagedParameters { virtual_channel_identifier: 1, data_field_content: crate::function::managed_parameters::DataFieldContent::VirtualChannelAccessServiceDataUnit, ..crate::function::managed_parameters::test::virtual_channel(None, false, None) };
            let virtual_channel_2 = crate::function::managed_parameters::VirtualChannelManagedParameters { virtual_channel_identifier: 2, data_field_content: crate::function::managed_parameters::DataFieldContent::Packets(packet_transfer), ..crate::function::managed_parameters::test::virtual_channel(Some(2), false, None) };
            let mut packet_processing_buffer_0 = [0u8; 20];
            let mut packet_processing_buffer_2 = [0u8; 18];
            let mut generation_buffers = [[0u8; crate::service::test::TRANSFER_FRAME_LENGTH]; 5];
            let [generation_buffer_0, generation_buffer_1, generation_buffer_2, master_channel_generation_buffer, all_frames_generation_buffer] = generation_buffers.each_mut();
            let mut only_idle_data_buffer = [0u8; 20];
            let mut packet_extraction_buffers = [[0u8; 16]; 2];
            let [packet_extraction_buffer_0, packet_extraction_buffer_2] = packet_extraction_buffers.each_mut();
            let mut packet_processing_functions = [
                crate::service::test::expect(crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), packet_transfer, &mut packet_processing_buffer_0)),
                crate::service::test::expect(crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction::new(crate::service::test::global_virtual_channel_identifier(1, 2), packet_transfer, &mut packet_processing_buffer_2)),
            ];
            let mut virtual_channel_generation_functions = [
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_0, crate::function::NoSpaceDataLinkSecurity, generation_buffer_0)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_1, crate::function::NoSpaceDataLinkSecurity, generation_buffer_1)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_2, crate::function::NoSpaceDataLinkSecurity, generation_buffer_2)),
            ];
            let mut virtual_channel_multiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction::new(physical_channel, master_channel, Some(virtual_channel_0), &mut only_idle_data_buffer))];
            let mut master_channel_generation_functions = [crate::service::test::expect(crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction::new(physical_channel, master_channel, master_channel_generation_buffer))];
            let all_frames_generation_function = crate::service::test::expect(crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction::new(physical_channel, all_frames_generation_buffer));
            let mut $sending_end = crate::service::sending_end::sending_end::SendingEnd::new(&mut packet_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, &mut master_channel_generation_functions, None, all_frames_generation_function, crate::service::test::Loopback::new());
            let mut master_channel_reception_functions = [crate::service::test::expect(crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction::new(physical_channel, master_channel))];
            let mut virtual_channel_demultiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction::new(master_channel, &mut []))];
            let mut virtual_channel_reception_functions = [
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_0, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_1, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_2, crate::function::NoSpaceDataLinkSecurity)),
            ];
            let mut packet_extraction_functions = [
                crate::service::test::expect(crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), packet_transfer, crate::function::SpacePacketAndEncapsulationPacket, packet_extraction_buffer_0)),
                crate::service::test::expect(crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction::new(crate::service::test::global_virtual_channel_identifier(1, 2), packet_transfer, crate::function::SpacePacketAndEncapsulationPacket, packet_extraction_buffer_2)),
            ];
            let all_frames_reception_function = crate::service::test::expect(crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction::new(physical_channel));
            let mut $receiving_end = crate::service::receiving_end::receiving_end::ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);
        };
    }

    pub(crate) use loopback_fixture;

    pub(crate) fn expect<Value, Error: core::fmt::Debug>(result: Result<Value, Error>) -> Value {
        match result {
            Ok(value) => value,
            Err(error) => panic!("{error:?}"),
        }
    }

    fn assert_received(user: &RecordingUser) {
        assert_eq!(user.packet_count, 3);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.packet(1), &LONG_SPACE_PACKET);
        assert_eq!(user.packet(2), &SHORT_SPACE_PACKET);
        assert_eq!(user.packet_global_virtual_channel_identifiers[0], Some(global_virtual_channel_identifier(1, 0)));
        assert_eq!(user.packet_global_virtual_channel_identifiers[2], Some(global_virtual_channel_identifier(1, 2)));
        assert_eq!(user.packet_quality_indicators[0], Some(PacketQualityIndicator::Complete));
        assert_eq!(user.virtual_channel_access_count, 1);
        assert_eq!(&user.virtual_channel_access_service_data_unit[..20], &[0xC0; 20]);
        assert_eq!(user.virtual_channel_frame_secondary_header_count, 1);
        assert_eq!(user.virtual_channel_frame_secondary_header_service_data_unit, [0x01, 0xAB]);
        assert_eq!(user.master_channel_operational_control_field_count, 5);
        assert_eq!(user.master_channel_operational_control_field_service_data_unit, [0x01, 0x02, 0x03, 0x04]);
        assert!(!user.loss_flags);
    }

    #[test]
    fn transfers_service_data_units_sync() {
        loopback_fixture!(sending_end, receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 }));
        expect(sending_end.release_sync());
        expect(SyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&SHORT_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0 }));
        expect(sending_end.release_sync());
        expect(sending_end.release_sync());

        assert_eq!(sending_end.channel_coding.length, 5 * TRANSFER_FRAME_LENGTH);

        let mut user = RecordingUser::default();
        let length = sending_end.channel_coding.length;

        expect(receiving_end.receive_sync(&mut sending_end.channel_coding.buffer[..length], &mut user));

        assert_received(&user);
    }

    #[test]
    fn transfers_service_data_units_async() {
        loopback_fixture!(sending_end, receiving_end);

        expect(block_on(AsyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) })));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) })));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(sending_end.release_async()));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&SHORT_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0 })));
        expect(block_on(sending_end.release_async()));
        expect(block_on(sending_end.release_async()));

        assert_eq!(sending_end.channel_coding.length, 5 * TRANSFER_FRAME_LENGTH);

        let mut user = RecordingUser::default();
        let length = sending_end.channel_coding.length;

        expect(block_on(receiving_end.receive_async(&mut sending_end.channel_coding.buffer[..length], &mut user)));

        assert_received(&user);
    }

    pub(crate) fn master_channel_identifier(spacecraft_identifier: u16) -> MasterChannelIdentifier {
        match MasterChannelIdentifier::new(0, spacecraft_identifier) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(service_error) => panic!("invalid master channel identifier: {:?}", service_error),
        }
    }

    pub(crate) fn global_virtual_channel_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> GlobalVirtualChannelIdentifier {
        match GlobalVirtualChannelIdentifier::new(master_channel_identifier(spacecraft_identifier), virtual_channel_identifier) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(service_error) => panic!("invalid global virtual channel identifier: {:?}", service_error),
        }
    }

    #[test]
    fn validates_addresses() {
        assert!(MasterChannelIdentifier::new(0, 0x3FF).is_ok());
        assert_eq!(MasterChannelIdentifier::new(1, 0), Err(ServiceError::InvalidTransferFrameVersionNumber));
        assert_eq!(MasterChannelIdentifier::new(0, 0x400), Err(ServiceError::InvalidSpacecraftIdentifier));
        assert!(GlobalVirtualChannelIdentifier::new(master_channel_identifier(1), 7).is_ok());
        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier(1), 8), Err(ServiceError::InvalidVirtualChannelIdentifier));
    }

    #[test]
    fn validates_virtual_channel_access_status_fields() {
        assert!(VirtualChannelAccessStatusFields::new(1, 3, 0x7FF).is_ok());
        assert_eq!(VirtualChannelAccessStatusFields::new(2, 0, 0), Err(ServiceError::InvalidPacketOrderFlag));
        assert_eq!(VirtualChannelAccessStatusFields::new(0, 4, 0), Err(ServiceError::InvalidSegmentLengthIdentifier));
        assert_eq!(VirtualChannelAccessStatusFields::new(0, 0, 0x800), Err(ServiceError::InvalidFirstHeaderPointer));
    }
}
