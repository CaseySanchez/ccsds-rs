pub mod virtual_channel_packet_service;
pub mod bitstream_service;
pub mod virtual_channel_access_service;
pub mod virtual_channel_operational_control_field_service;
pub mod virtual_channel_frame_service;
pub mod master_channel_frame_service;
pub mod insert_service;
pub mod sending_end;
pub mod receiving_end;

use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_2;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service_data_unit::bitstream_data::BitstreamDataError;
use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    BitstreamDataError(BitstreamDataError),
    AosTransferFrameError(AosTransferFrameError),
    InsertServiceDataUnitError(InsertServiceDataUnitError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
}

/// CCSDS 732.0-B-5 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelIdentifier {
    pub transfer_frame_version_number: u8,
    pub spacecraft_identifier: u16,
}

impl MasterChannelIdentifier {
    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn new(transfer_frame_version_number: u8, spacecraft_identifier: u16) -> Result<Self, ServiceError> {
        if transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_2 {
            return Err(ServiceError::InvalidTransferFrameVersionNumber);
        }

        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidSpacecraftIdentifier);
        }

        Ok(Self { transfer_frame_version_number, spacecraft_identifier })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self { transfer_frame_version_number: transfer_frame_primary_header.transfer_frame_version_number(), spacecraft_identifier: transfer_frame_primary_header.spacecraft_identifier() }
    }
}

/// CCSDS 732.0-B-5 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalVirtualChannelIdentifier {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub virtual_channel_identifier: u8,
}

impl GlobalVirtualChannelIdentifier {
    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn new(master_channel_identifier: MasterChannelIdentifier, virtual_channel_identifier: u8) -> Result<Self, ServiceError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidVirtualChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, virtual_channel_identifier })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self { master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(transfer_frame_primary_header), virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier() }
    }
}

/// CCSDS 732.0-B-5 - 3.3.2.5 Packet Quality Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketQualityIndicator {
    Complete,
    Partial,
}

/// CCSDS 732.0-B-5 - 3.3.2.6 Verification Status Code
pub use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;

#[cfg(test)]
pub(crate) mod test {
    use crate::function::ApplySecurity;
    use crate::function::PacketLengthField;
    use crate::function::ProcessSecurity;
    use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceError;
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEndIndications;
    use crate::service::sending_end::ChannelCodingRequest;
    use crate::service::sending_end::sending_end::ChannelCodingRequests;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    pub(crate) const TRANSFER_FRAME_LENGTH: usize = 32;
    pub(crate) const LONG_SPACE_PACKET: [u8; 12] = [0x00, 0x01, 0xC0, 0x00, 0x00, 0x05, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    const LOOPBACK_LENGTH: usize = 512;
    const RECORD_COUNT: usize = 8;
    const RECORD_LENGTH: usize = 32;

    pub(crate) struct Loopback {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self { buffer: [0u8; LOOPBACK_LENGTH], length: 0 }
        }

        pub(crate) fn store<'a>(&mut self, channel_coding_request: impl Into<Option<ChannelCodingRequest<'a>>>) {
            let channel_coding_request = match channel_coding_request.into() {
                Some(channel_coding_request) => channel_coding_request,
                None => return,
            };

            let transfer_frame_start = self.length;
            let transfer_frame_end = transfer_frame_start + channel_coding_request.transfer_frame.len();

            self.buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(channel_coding_request.transfer_frame);
            self.length = transfer_frame_end;
        }

        pub(crate) fn store_all<Security: ApplySecurity>(&mut self, mut channel_coding_requests: ChannelCodingRequests<'_, '_, '_, Security>)
        where
            Security::Error: core::fmt::Debug,
        {
            while let Some(channel_coding_request) = expect(channel_coding_requests.poll()) {
                self.store(channel_coding_request);
            }
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingUser {
        pub(crate) packets: [[u8; RECORD_LENGTH]; RECORD_COUNT],
        pub(crate) packet_lengths: [usize; RECORD_COUNT],
        pub(crate) packet_quality_indicators: [Option<PacketQualityIndicator>; RECORD_COUNT],
        pub(crate) packet_count: usize,
        pub(crate) bitstream_data: [u8; RECORD_LENGTH],
        pub(crate) number_of_bits: usize,
        pub(crate) bitstream_count: usize,
        pub(crate) virtual_channel_access_service_data_unit: [u8; RECORD_LENGTH],
        pub(crate) virtual_channel_access_count: usize,
        pub(crate) operational_control_field_service_data_unit: [u8; 4],
        pub(crate) virtual_channel_operational_control_field_count: usize,
        pub(crate) virtual_channel_frame_count: usize,
        pub(crate) master_channel_frame_count: usize,
        pub(crate) frame_loss_flags: [Option<bool>; RECORD_COUNT],
        pub(crate) frame_loss_flag_count: usize,
        pub(crate) insert_service_data_unit: [u8; 2],
        pub(crate) insert_service_data_unit_loss_flags: [Option<bool>; RECORD_COUNT],
        pub(crate) insert_count: usize,
        pub(crate) loss_flags: bool,
    }

    impl RecordingUser {
        pub(crate) fn packet(&self, index: usize) -> &[u8] {
            &self.packets[index][..self.packet_lengths[index]]
        }

        pub(crate) fn record(&mut self, indication: Indication<'_>) {
            match indication {
                Indication::VirtualChannelPacketIndication(indication) => {
                    self.packets[self.packet_count][..indication.packet.len()].copy_from_slice(indication.packet);
                    self.packet_lengths[self.packet_count] = indication.packet.len();
                    self.packet_quality_indicators[self.packet_count] = indication.packet_quality_indicator;
                    self.packet_count += 1;
                },
                Indication::BitstreamIndication(indication) => {
                    self.bitstream_data[..indication.bitstream_data.len()].copy_from_slice(indication.bitstream_data);
                    self.number_of_bits = indication.number_of_bits;
                    self.bitstream_count += 1;
                    self.loss_flags |= indication.bitstream_data_loss_flag == Some(true);
                },
                Indication::VirtualChannelAccessIndication(indication) => {
                    self.virtual_channel_access_service_data_unit[..indication.virtual_channel_access_service_data_unit.len()].copy_from_slice(indication.virtual_channel_access_service_data_unit);
                    self.virtual_channel_access_count += 1;
                    self.loss_flags |= indication.virtual_channel_access_service_data_unit_loss_flag == Some(true);
                },
                Indication::VirtualChannelOperationalControlFieldIndication(indication) => {
                    self.operational_control_field_service_data_unit.copy_from_slice(indication.operational_control_field_service_data_unit);
                    self.virtual_channel_operational_control_field_count += 1;
                    self.loss_flags |= indication.operational_control_field_service_data_unit_loss_flag == Some(true);
                },
                Indication::VirtualChannelFrameIndication(indication) => {
                    self.virtual_channel_frame_count += 1;
                    self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
                    self.frame_loss_flag_count += 1;
                },
                Indication::MasterChannelFrameIndication(indication) => {
                    self.master_channel_frame_count += 1;
                    self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
                    self.frame_loss_flag_count += 1;
                },
                Indication::InsertIndication(indication) => {
                    self.insert_service_data_unit.copy_from_slice(indication.insert_service_data_unit);
                    self.insert_service_data_unit_loss_flags[self.insert_count] = indication.insert_service_data_unit_loss_flag;
                    self.insert_count += 1;
                },
            }
        }

        pub(crate) fn receive<Security: ProcessSecurity, Length: PacketLengthField>(&mut self, receiving_end_indications: Result<ReceivingEndIndications<'_, '_, '_, '_, Security, Length>, ReceivingEndError<Security::Error>>) -> Result<(), ReceivingEndError<Security::Error>> {
            let mut receiving_end_indications = match receiving_end_indications {
                Ok(receiving_end_indications) => receiving_end_indications,
                Err(receiving_end_error) => return Err(receiving_end_error),
            };

            let mut result = Ok(());

            loop {
                match receiving_end_indications.poll() {
                    Ok(Some(indication)) => self.record(indication),
                    Ok(None) => return result,
                    Err(receiving_end_error) => {
                        if result.is_ok() {
                            result = Err(receiving_end_error);
                        }
                    },
                }
            }
        }
    }

    pub(crate) fn transfer_frame(spacecraft_identifier: u16, virtual_channel_identifier: u8, virtual_channel_frame_count: u32) -> [u8; TRANSFER_FRAME_LENGTH] {
        let mut transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let mut transfer_frame_primary_header = expect(TransferFramePrimaryHeaderMut::new(&mut transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]));

        expect(transfer_frame_primary_header.set_transfer_frame_version_number(1));
        expect(transfer_frame_primary_header.set_spacecraft_identifier(spacecraft_identifier));
        expect(transfer_frame_primary_header.set_virtual_channel_identifier(virtual_channel_identifier));
        expect(transfer_frame_primary_header.set_virtual_channel_frame_count(virtual_channel_frame_count));

        let (encoded_transfer_frame, frame_error_control_field) = transfer_frame.split_at_mut(TRANSFER_FRAME_LENGTH - 2);

        expect(FrameErrorControlFieldMut::new(frame_error_control_field)).frame_error_control_field_encoding_procedure(encoded_transfer_frame);

        transfer_frame
    }

    macro_rules! insert_fixture {
        ($sending_end:ident, $receiving_end:ident) => {
            let physical_channel = crate::function::managed_parameters::PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, presence_of_insert_zone: true, insert_zone_length: 2, ..crate::function::managed_parameters::test::physical_channel(crate::service::test::TRANSFER_FRAME_LENGTH) };
            let master_channel = crate::function::managed_parameters::test::master_channel(1);
            let virtual_channel_0 = crate::function::managed_parameters::test::virtual_channel(0, crate::function::managed_parameters::test::multiplexing_protocol_data_unit(), true, None);
            let virtual_channel_1 = crate::function::managed_parameters::test::virtual_channel(1, crate::function::managed_parameters::DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None);
            let virtual_channel_2 = crate::function::managed_parameters::test::virtual_channel(2, crate::function::managed_parameters::DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &crate::function::managed_parameters::test::IDLE_PATTERN }, false, None);
            let virtual_channel_3 = crate::function::managed_parameters::test::virtual_channel(3, crate::function::managed_parameters::DataFieldContent::IdleData { idle_pattern: &crate::function::managed_parameters::test::IDLE_PATTERN }, false, None);
            let mut packet_processing_buffer = [0u8; 16];
            let mut bitstream_processing_buffer = [0u8; 20];
            let mut generation_buffers = [[0u8; crate::service::test::TRANSFER_FRAME_LENGTH]; 6];
            let [generation_buffer_0, generation_buffer_1, generation_buffer_2, generation_buffer_3, virtual_channel_multiplexing_buffer, all_frames_generation_buffer] = generation_buffers.each_mut();
            let mut packet_extraction_buffer = [0u8; 64];
            let mut packet_processing_functions = [crate::service::test::expect(crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), crate::function::managed_parameters::test::packet_transfer(), &crate::function::managed_parameters::test::IDLE_PATTERN, &mut packet_processing_buffer))];
            let mut bitstream_processing_functions = [crate::service::test::expect(crate::function::bitstream_processing_function::bitstream_processing_function::BitstreamProcessingFunction::new(crate::service::test::global_virtual_channel_identifier(1, 2), &crate::function::managed_parameters::test::IDLE_PATTERN, &mut bitstream_processing_buffer))];
            let mut virtual_channel_generation_functions = [
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_0, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag::RealtimeTransferFrame, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag::NotUsed, crate::function::NoSpaceDataLinkSecurity, generation_buffer_0)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_1, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag::RealtimeTransferFrame, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag::NotUsed, crate::function::NoSpaceDataLinkSecurity, generation_buffer_1)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_2, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag::RealtimeTransferFrame, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag::NotUsed, crate::function::NoSpaceDataLinkSecurity, generation_buffer_2)),
                crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_3, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag::RealtimeTransferFrame, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag::NotUsed, crate::function::NoSpaceDataLinkSecurity, generation_buffer_3)),
            ];
            let mut virtual_channel_multiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction::new(physical_channel, master_channel, true, virtual_channel_multiplexing_buffer))];
            let all_frames_generation_function = crate::service::test::expect(crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction::new(physical_channel, all_frames_generation_buffer));
            #[allow(unused_mut)]
            let mut $sending_end = crate::service::test::expect(crate::service::sending_end::sending_end::SendingEnd::new(&mut packet_processing_functions, &mut bitstream_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, None, all_frames_generation_function, &[], &[]));
            let mut virtual_channel_demultiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction::new(master_channel, &mut []))];
            let mut virtual_channel_reception_functions = [
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_0, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_1, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_2, crate::function::NoSpaceDataLinkSecurity)),
                crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_3, crate::function::NoSpaceDataLinkSecurity)),
            ];
            let mut packet_extraction_functions = [crate::service::test::expect(crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), crate::function::managed_parameters::test::packet_transfer(), crate::function::SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer))];
            let mut bitstream_extraction_functions = [crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction::new(crate::service::test::global_virtual_channel_identifier(1, 2))];
            let all_frames_reception_function = crate::service::test::expect(crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction::new(physical_channel));
            #[allow(unused_mut)]
            let mut $receiving_end = crate::service::test::expect(crate::service::receiving_end::receiving_end::ReceivingEnd::new(all_frames_reception_function, None, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut bitstream_extraction_functions));
        };
    }

    pub(crate) use insert_fixture;

    macro_rules! frame_service_fixture {
        ($sending_end:ident, $receiving_end:ident) => {
            let physical_channel = crate::function::managed_parameters::test::physical_channel(crate::service::test::TRANSFER_FRAME_LENGTH);
            let master_channel = crate::function::managed_parameters::test::master_channel(1);
            let virtual_channel_0 = crate::function::managed_parameters::test::virtual_channel(0, crate::function::managed_parameters::test::multiplexing_protocol_data_unit(), false, None);
            let mut packet_processing_buffer = [0u8; 24];
            let mut generation_buffers = [[0u8; crate::service::test::TRANSFER_FRAME_LENGTH]; 3];
            let [generation_buffer_0, master_channel_multiplexing_buffer, all_frames_generation_buffer] = generation_buffers.each_mut();
            let mut packet_extraction_buffer = [0u8; 64];
            let virtual_channel_frame_services = [crate::service::test::global_virtual_channel_identifier(1, 1)];
            let master_channel_frame_services = [crate::service::test::master_channel_identifier(2)];
            let mut packet_processing_functions = [crate::service::test::expect(crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), crate::function::managed_parameters::test::packet_transfer(), &crate::function::managed_parameters::test::IDLE_PATTERN, &mut packet_processing_buffer))];
            let mut virtual_channel_generation_functions = [crate::service::test::expect(crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel_0, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag::RealtimeTransferFrame, crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag::NotUsed, crate::function::NoSpaceDataLinkSecurity, generation_buffer_0))];
            let mut virtual_channel_multiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction::new(physical_channel, master_channel, false, &mut []))];
            let master_channel_multiplexing_function = crate::service::test::expect(crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction::new(physical_channel, master_channel, master_channel_multiplexing_buffer));
            let all_frames_generation_function = crate::service::test::expect(crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction::new(physical_channel, all_frames_generation_buffer));
            #[allow(unused_mut)]
            let mut $sending_end = crate::service::test::expect(crate::service::sending_end::sending_end::SendingEnd::new(&mut packet_processing_functions, &mut [], &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, Some(master_channel_multiplexing_function), all_frames_generation_function, &virtual_channel_frame_services, &master_channel_frame_services));
            let mut master_channel_frame_service_access_points = [crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint::new(crate::service::test::master_channel_identifier(2))];
            let mut virtual_channel_frame_service_access_points = [crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint::new(crate::service::test::global_virtual_channel_identifier(1, 1))];
            let master_channel_demultiplexing_function = crate::service::test::expect(crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points));
            let mut virtual_channel_demultiplexing_functions = [crate::service::test::expect(crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction::new(master_channel, &mut virtual_channel_frame_service_access_points))];
            let mut virtual_channel_reception_functions = [crate::service::test::expect(crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel_0, crate::function::NoSpaceDataLinkSecurity))];
            let mut packet_extraction_functions = [crate::service::test::expect(crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction::new(crate::service::test::global_virtual_channel_identifier(1, 0), crate::function::managed_parameters::test::packet_transfer(), crate::function::SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer))];
            let all_frames_reception_function = crate::service::test::expect(crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction::new(physical_channel));
            #[allow(unused_mut)]
            let mut $receiving_end = crate::service::test::expect(crate::service::receiving_end::receiving_end::ReceivingEnd::new(all_frames_reception_function, Some(master_channel_demultiplexing_function), &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []));
        };
    }

    pub(crate) use frame_service_fixture;

    pub(crate) fn expect<Value, Error: core::fmt::Debug>(result: Result<Value, Error>) -> Value {
        match result {
            Ok(value) => value,
            Err(error) => panic!("unexpected error: {:?}", error),
        }
    }

    pub(crate) fn master_channel_identifier(spacecraft_identifier: u16) -> MasterChannelIdentifier {
        expect(MasterChannelIdentifier::new(1, spacecraft_identifier))
    }

    pub(crate) fn global_virtual_channel_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> GlobalVirtualChannelIdentifier {
        expect(GlobalVirtualChannelIdentifier::new(master_channel_identifier(spacecraft_identifier), virtual_channel_identifier))
    }

    #[test]
    fn validates_addresses() {
        assert_eq!(MasterChannelIdentifier::new(0, 1), Err(ServiceError::InvalidTransferFrameVersionNumber));
        assert_eq!(MasterChannelIdentifier::new(1, 0x400), Err(ServiceError::InvalidSpacecraftIdentifier));
        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier(1), 64), Err(ServiceError::InvalidVirtualChannelIdentifier));
        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier(1), 63).map(|global_virtual_channel_identifier| global_virtual_channel_identifier.virtual_channel_identifier), Ok(63));
    }

    #[test]
    fn reads_addresses_from_transfer_frame_primary_header() {
        let buffer = [0b0100_0000, 0b0100_0101, 0x00, 0x00, 0x00, 0b0001_0000];
        let transfer_frame_primary_header = expect(TransferFramePrimaryHeader::new(&buffer));

        assert_eq!(GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header), global_virtual_channel_identifier(0x101, 5));
    }

    #[test]
    fn transfers_service_data_units() {
        insert_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.insert_request(&InsertRequest { insert_service_data_unit: &[0x11, 0x22], physical_channel_name: "test" }));
        expect(sending_end.virtual_channel_operational_control_field_request(&VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store(expect(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        channel_coding.store_all(expect(sending_end.bitstream_request(&BitstreamRequest { bitstream_data: &[0xAB, 0xC0], number_of_bits: 12, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store(expect(sending_end.release_virtual_channel(&global_virtual_channel_identifier(1, 3))));
        channel_coding.store_all(sending_end.release());

        assert_eq!(channel_coding.length, 7 * TRANSFER_FRAME_LENGTH);

        let mut user = RecordingUser::default();
        let length = channel_coding.length;

        expect(user.receive(receiving_end.receive(&mut channel_coding.buffer[..length])));

        assert_eq!(user.packet_count, 2);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.packet(1), &LONG_SPACE_PACKET);
        assert_eq!(user.packet_quality_indicators[0], Some(PacketQualityIndicator::Complete));
        assert_eq!(user.virtual_channel_access_count, 1);
        assert_eq!(&user.virtual_channel_access_service_data_unit[..20], &[0xC0; 20]);
        assert_eq!(user.bitstream_count, 1);
        assert_eq!(user.number_of_bits, 12);
        assert_eq!(user.bitstream_data[0], 0xAB);
        assert_eq!(user.bitstream_data[1] & 0xF0, 0xC0);
        assert_eq!(user.virtual_channel_operational_control_field_count, 3);
        assert_eq!(user.operational_control_field_service_data_unit, [0x01, 0x02, 0x03, 0x04]);
        assert_eq!(user.insert_count, 7);
        assert_eq!(user.insert_service_data_unit, [0x11, 0x22]);
        assert_eq!(user.insert_service_data_unit_loss_flags[0], Some(false));
        assert!(!user.loss_flags);
    }

    #[test]
    fn transfers_frames() {
        frame_service_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let virtual_channel_frame = transfer_frame(1, 1, 0);
        let master_channel_frame = transfer_frame(2, 0, 0);

        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store(expect(sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        channel_coding.store(expect(sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(2) })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store_all(sending_end.release());

        assert_eq!(channel_coding.length, 4 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&channel_coding.buffer[..TRANSFER_FRAME_LENGTH], &virtual_channel_frame);

        let mut user = RecordingUser::default();
        let length = channel_coding.length;

        expect(user.receive(receiving_end.receive(&mut channel_coding.buffer[..length])));

        assert_eq!(user.virtual_channel_frame_count, 1);
        assert_eq!(user.master_channel_frame_count, 1);
        assert_eq!(user.packet_count, 1);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(&user.frame_loss_flags[..2], &[Some(false), Some(false)]);

        let mut transfer_frames = [virtual_channel_frame, master_channel_frame];

        receiving_end.frame_loss_signal();

        expect(user.receive(receiving_end.receive(transfer_frames.as_flattened_mut())));

        assert_eq!(&user.frame_loss_flags[2..4], &[Some(true), Some(true)]);
    }
}

#[cfg(all(test, feature = "async"))]
pub(crate) mod async_test {
    use core::future::ready;

    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::error_type::ErrorType;
    use ccsds_io_rs::receive::Receive;

    use crate::service::receiving_end::Indication;
    use crate::service::sending_end::ChannelCodingRequest;
    use crate::service::test::Loopback;
    use crate::service::test::RecordingUser;

    const RECEIVED_LENGTH: usize = 512;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIoError {
        Rejected,
        Exhausted,
    }

    pub(crate) struct TestChannelCoding {
        pub(crate) sent: Loopback,
        pub(crate) count: usize,
        pub(crate) capacity: usize,
    }

    impl TestChannelCoding {
        pub(crate) fn new() -> Self {
            Self { sent: Loopback::new(), count: 0, capacity: usize::MAX }
        }
    }

    impl ErrorType for TestChannelCoding {
        type Error = TestIoError;
    }

    impl<'a> Deliver<&'a ChannelCodingRequest<'a>> for TestChannelCoding {
        fn deliver(&mut self, channel_coding_request: &'a ChannelCodingRequest<'a>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.count >= self.capacity {
                return ready(Err(TestIoError::Rejected));
            }

            self.sent.store(*channel_coding_request);
            self.count += 1;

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
        pub(crate) indications: RecordingUser,
        pub(crate) failing: bool,
    }

    impl TestUser {
        pub(crate) fn new() -> Self {
            Self { indications: RecordingUser::default(), failing: false }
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

            self.indications.record(indication);

            ready(Ok(()))
        }
    }
}

#[cfg(all(test, feature = "async"))]
mod async_end_to_end {
    use ccsds_io_rs::test_support::block_on;

    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestChannelDecoding;
    use crate::service::async_test::TestUser;
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::insert_fixture;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn transfers_service_data_units_through_the_async_ends() {
        insert_fixture!(sending_end, receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        expect(async_sending_end.sending_end_mut().insert_request(&InsertRequest { insert_service_data_unit: &[0x11, 0x22], physical_channel_name: "test" }));
        expect(async_sending_end.sending_end_mut().virtual_channel_operational_control_field_request(&VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }));
        expect(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(async_sending_end.release()));
        expect(block_on(async_sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        expect(block_on(async_sending_end.bitstream_request(&BitstreamRequest { bitstream_data: &[0xAB, 0xC0], number_of_bits: 12, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) })));
        expect(block_on(async_sending_end.release()));
        expect(block_on(async_sending_end.release_virtual_channel(&global_virtual_channel_identifier(1, 3))));
        expect(block_on(async_sending_end.release()));

        let channel_coding = async_sending_end.lower();

        assert_eq!(channel_coding.sent.length, 7 * TRANSFER_FRAME_LENGTH);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 7 * TRANSFER_FRAME_LENGTH];

        async_receiving_end.lower_mut().store(&channel_coding.sent.buffer[..channel_coding.sent.length]);

        expect(block_on(async_receiving_end.receive(&mut buffer)));

        let user = &async_receiving_end.user().indications;

        assert_eq!(user.packet_count, 2);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.packet(1), &LONG_SPACE_PACKET);
        assert_eq!(user.virtual_channel_access_count, 1);
        assert_eq!(&user.virtual_channel_access_service_data_unit[..20], &[0xC0; 20]);
        assert_eq!(user.bitstream_count, 1);
        assert_eq!(user.number_of_bits, 12);
        assert_eq!(user.virtual_channel_operational_control_field_count, 3);
        assert_eq!(user.insert_count, 7);
        assert_eq!(user.insert_service_data_unit, [0x11, 0x22]);
        assert!(!user.loss_flags);
    }
}
