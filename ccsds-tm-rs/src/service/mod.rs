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

use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::PACKET_ORDER_FLAG_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidPacketOrderFlag,
    InvalidSegmentLengthIdentifier,
    InvalidFirstHeaderPointer,
    TmTransferFrameError(TmTransferFrameError),
    FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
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
    use crate::function::ApplySecurity;
    use crate::function::PacketLengthField;
    use crate::function::ProcessSecurity;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceError;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEndIndications;
    use crate::service::sending_end::ChannelCodingRequest;
    use crate::service::sending_end::sending_end::ChannelCodingRequests;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    pub(crate) const TRANSFER_FRAME_LENGTH: usize = 32;
    pub(crate) const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 3] = [0, 1, 2];
    pub(crate) const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];
    pub(crate) const LONG_SPACE_PACKET: [u8; 12] = [0x00, 0x01, 0xC0, 0x00, 0x00, 0x05, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    pub(crate) const SHORT_SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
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

        pub(crate) fn record(&mut self, indication: Indication<'_>) {
            match indication {
                Indication::VirtualChannelPacketIndication(indication) => {
                    self.packets[self.packet_count][..indication.packet.len()].copy_from_slice(indication.packet);
                    self.packet_lengths[self.packet_count] = indication.packet.len();
                    self.packet_global_virtual_channel_identifiers[self.packet_count] = Some(indication.global_virtual_channel_identifier);
                    self.packet_quality_indicators[self.packet_count] = indication.packet_quality_indicator;
                    self.packet_count += 1;
                },
                Indication::VirtualChannelAccessIndication(indication) => {
                    self.virtual_channel_access_service_data_unit[..indication.virtual_channel_access_service_data_unit.len()].copy_from_slice(indication.virtual_channel_access_service_data_unit);
                    self.virtual_channel_access_count += 1;
                },
                Indication::VirtualChannelFrameSecondaryHeaderIndication(indication) => {
                    self.virtual_channel_frame_secondary_header_service_data_unit[..indication.frame_secondary_header_service_data_unit.len()].copy_from_slice(indication.frame_secondary_header_service_data_unit);
                    self.virtual_channel_frame_secondary_header_count += 1;
                },
                Indication::VirtualChannelOperationalControlFieldIndication(indication) => {
                    self.virtual_channel_operational_control_field_count += 1;
                    self.loss_flags |= indication.operational_control_field_service_data_unit_loss_flag == Some(true);
                },
                Indication::VirtualChannelFrameIndication(indication) => {
                    self.virtual_channel_frame_count += 1;
                    self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
                    self.frame_loss_flag_count += 1;
                },
                Indication::MasterChannelFrameSecondaryHeaderIndication(indication) => {
                    self.master_channel_frame_secondary_header_count += 1;
                    self.loss_flags |= indication.frame_secondary_header_service_data_unit_loss_flag == Some(true);
                },
                Indication::MasterChannelOperationalControlFieldIndication(indication) => {
                    self.master_channel_operational_control_field_service_data_unit.copy_from_slice(indication.operational_control_field_service_data_unit);
                    self.master_channel_operational_control_field_count += 1;
                    self.loss_flags |= indication.operational_control_field_service_data_unit_loss_flag == Some(true);
                },
                Indication::MasterChannelFrameIndication(indication) => {
                    self.master_channel_frame_count += 1;
                    self.frame_loss_flags[self.frame_loss_flag_count] = indication.frame_loss_flag;
                    self.frame_loss_flag_count += 1;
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
            #[allow(unused_mut)]
            let mut $sending_end = crate::service::sending_end::sending_end::SendingEnd::new(&mut packet_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, &mut master_channel_generation_functions, None, all_frames_generation_function);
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
            #[allow(unused_mut)]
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

    pub(crate) fn assert_received(user: &RecordingUser) {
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
    fn transfers_service_data_units() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        expect(sending_end.virtual_channel_frame_secondary_header_request(&VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) }));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store(expect(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &SHORT_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store_all(sending_end.release());

        assert_eq!(channel_coding.length, 5 * TRANSFER_FRAME_LENGTH);

        let mut user = RecordingUser::default();
        let length = channel_coding.length;

        expect(user.receive(receiving_end.receive(&mut channel_coding.buffer[..length])));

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

    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestChannelDecoding;
    use crate::service::async_test::TestUser;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::SHORT_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::assert_received;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn transfers_service_data_units_through_the_async_ends() {
        loopback_fixture!(sending_end, receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        expect(async_sending_end.sending_end_mut().master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        expect(async_sending_end.sending_end_mut().virtual_channel_frame_secondary_header_request(&VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) }));
        expect(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(async_sending_end.release()));
        expect(block_on(async_sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        expect(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &SHORT_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0 })));
        expect(block_on(async_sending_end.release()));
        expect(block_on(async_sending_end.release()));

        let channel_coding = async_sending_end.lower();

        assert_eq!(channel_coding.sent.length, 5 * TRANSFER_FRAME_LENGTH);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 5 * TRANSFER_FRAME_LENGTH];

        async_receiving_end.lower_mut().store(&channel_coding.sent.buffer[..channel_coding.sent.length]);

        expect(block_on(async_receiving_end.receive(&mut buffer)));

        assert_received(&async_receiving_end.user().indications);
    }
}
