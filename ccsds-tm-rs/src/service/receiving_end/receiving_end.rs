use core::mem;
use core::slice::ChunksExactMut;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use crate::function::packet_extraction_function::packet_extraction_function::ExtractedPacket;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtraction;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_indication::MasterChannelFrameSecondaryHeaderIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_indication::VirtualChannelFrameSecondaryHeaderIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

pub use crate::service::receiving_end::Indication;
pub use crate::service::receiving_end::ReceivingEndError;

type ProviderError<Security> = ReceivingEndError<<Security as ProcessSecurity>::Error>;

/// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Security, Length> {
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
    pub packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
}

impl<'p, 'c, 'b, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEnd<'p, 'c, 'b, Security, Length> {
    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
        packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
    ) -> Self {
        Self { all_frames_reception_function, master_channel_demultiplexing_function, master_channel_reception_functions, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions }
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    fn global_virtual_channel_identifier(transfer_frame: &[u8]) -> Result<GlobalVirtualChannelIdentifier, ProviderError<Security>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
            Some(transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(ReceivingEndError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        Ok(GlobalVirtualChannelIdentifier { master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header), virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier() })
    }

    /// CCSDS 132.0-B-3 - 4.3.7 All Frames Reception Function
    pub fn receive<'e>(&'e mut self, data: &'e mut [u8]) -> Result<ReceivingEndIndications<'e, 'p, 'c, 'b, Security, Length>, ProviderError<Security>> {
        let transfer_frame_length = self.all_frames_reception_function.transfer_frame_length();

        if transfer_frame_length == 0 || !data.len().is_multiple_of(transfer_frame_length) {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        Ok(ReceivingEndIndications { receiving_end: self, transfer_frames: data.chunks_exact_mut(transfer_frame_length), procedure: PendingProcedure::AllFramesReception })
    }
}

/// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
enum PendingProcedure<'e> {
    AllFramesReception,
    MasterChannelReception(PendingMasterChannelReception<'e>),
    VirtualChannelReception(VirtualChannelReceptionOutput<'e>),
    PacketExtraction { index: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_extraction: PacketExtraction<'e> },
}

/// CCSDS 132.0-B-3 - 4.3.5 Master Channel Reception Function
struct PendingMasterChannelReception<'e> {
    transfer_frame: &'e mut [u8],
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    frame_secondary_header_service_data_unit: bool,
    operational_control_field_service_data_unit: bool,
    loss_flag: bool,
}

/// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
enum ReceivedServiceDataUnit<'e> {
    Indication(Indication<'e>),
    MasterChannelFrameSecondaryHeaderServiceDataUnit,
    MasterChannelOperationalControlFieldServiceDataUnit,
    Packet { index: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, extracted_packet: ExtractedPacket<'e> },
}

/// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEndIndications<'e, 'p, 'c, 'b, Security, Length> {
    receiving_end: &'e mut ReceivingEnd<'p, 'c, 'b, Security, Length>,
    transfer_frames: ChunksExactMut<'e, u8>,
    procedure: PendingProcedure<'e>,
}

impl<'e, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEndIndications<'e, '_, '_, '_, Security, Length> {
    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn poll(&mut self) -> Result<Option<Indication<'_>>, ProviderError<Security>> {
        let received_service_data_unit = loop {
            let received_service_data_unit = match mem::replace(&mut self.procedure, PendingProcedure::AllFramesReception) {
                PendingProcedure::AllFramesReception => match self.transfer_frames.next() {
                    Some(transfer_frame) => self.transfer_frame(transfer_frame),
                    None => return Ok(None),
                },
                PendingProcedure::MasterChannelReception(pending_master_channel_reception) => self.master_channel_reception(pending_master_channel_reception),
                PendingProcedure::VirtualChannelReception(virtual_channel_reception_output) => self.virtual_channel_reception(virtual_channel_reception_output),
                PendingProcedure::PacketExtraction { index, global_virtual_channel_identifier, packet_extraction } => self.packet_extraction(index, global_virtual_channel_identifier, packet_extraction),
            };

            match received_service_data_unit {
                Ok(Some(received_service_data_unit)) => break received_service_data_unit,
                Ok(None) => {},
                Err(receiving_end_error) => return Err(receiving_end_error),
            }
        };

        match received_service_data_unit {
            ReceivedServiceDataUnit::Indication(indication) => Ok(Some(indication)),
            ReceivedServiceDataUnit::MasterChannelFrameSecondaryHeaderServiceDataUnit => Ok(Some(self.master_channel_frame_secondary_header_indication())),
            ReceivedServiceDataUnit::MasterChannelOperationalControlFieldServiceDataUnit => Ok(Some(self.master_channel_operational_control_field_indication())),
            ReceivedServiceDataUnit::Packet { index, global_virtual_channel_identifier, extracted_packet } => {
                let packet_extraction_output = self.receiving_end.packet_extraction_functions[index].packet(extracted_packet);

                Ok(Some(Indication::VirtualChannelPacketIndication(VirtualChannelPacketIndication { packet: packet_extraction_output.packet, global_virtual_channel_identifier, packet_version_number: packet_extraction_output.packet_version_number, packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator), verification_status_code: None })))
            },
        }
    }

    /// CCSDS 132.0-B-3 - 4.3.6 Master Channel Demultiplexing Function
    fn transfer_frame(&mut self, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let transfer_frame = match self.receiving_end.all_frames_reception_function.receive(transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(_) => return Ok(None),
        };

        let global_virtual_channel_identifier = match ReceivingEnd::<Security, Length>::global_virtual_channel_identifier(transfer_frame) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        if let Some(master_channel_demultiplexing_function) = &mut self.receiving_end.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::MasterChannelFrameIndication(MasterChannelFrameIndication { frame: transfer_frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) })))),
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(_))) => {},
                Ok(None) => return Ok(None),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        let master_channel_reception_function = match self.receiving_end.master_channel_reception_functions.iter_mut().find(|master_channel_reception_function| master_channel_reception_function.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            Some(master_channel_reception_function) => master_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let (frame_secondary_header_service_data_unit, operational_control_field_service_data_unit, loss_flag) = match master_channel_reception_function.receive(transfer_frame) {
            Ok(master_channel_reception_output) => (master_channel_reception_output.frame_secondary_header_service_data_unit.is_some(), master_channel_reception_output.operational_control_field_service_data_unit.is_some(), master_channel_reception_output.loss_flag),
            Err(master_channel_reception_function_error) => return Err(ReceivingEndError::MasterChannelReceptionFunctionError(master_channel_reception_function_error)),
        };

        self.procedure = PendingProcedure::MasterChannelReception(PendingMasterChannelReception { transfer_frame, global_virtual_channel_identifier, frame_secondary_header_service_data_unit, operational_control_field_service_data_unit, loss_flag });

        Ok(None)
    }

    /// CCSDS 132.0-B-3 - 4.3.5 Master Channel Reception Function
    fn master_channel_reception(&mut self, mut pending_master_channel_reception: PendingMasterChannelReception<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        if pending_master_channel_reception.frame_secondary_header_service_data_unit {
            pending_master_channel_reception.frame_secondary_header_service_data_unit = false;

            self.procedure = PendingProcedure::MasterChannelReception(pending_master_channel_reception);

            return Ok(Some(ReceivedServiceDataUnit::MasterChannelFrameSecondaryHeaderServiceDataUnit));
        }

        if pending_master_channel_reception.operational_control_field_service_data_unit {
            pending_master_channel_reception.operational_control_field_service_data_unit = false;

            self.procedure = PendingProcedure::MasterChannelReception(pending_master_channel_reception);

            return Ok(Some(ReceivedServiceDataUnit::MasterChannelOperationalControlFieldServiceDataUnit));
        }

        let global_virtual_channel_identifier = pending_master_channel_reception.global_virtual_channel_identifier;
        let transfer_frame = pending_master_channel_reception.transfer_frame;

        if let Some(virtual_channel_demultiplexing_function) = self.receiving_end.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelFrameIndication(VirtualChannelFrameIndication { frame: transfer_frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) })))),
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_))) => {},
                Ok(None) => return Ok(None),
                Err(virtual_channel_demultiplexing_function_error) => return Err(ReceivingEndError::VirtualChannelDemultiplexingFunctionError(virtual_channel_demultiplexing_function_error)),
            }
        }

        let virtual_channel_reception_function = match self.receiving_end.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(virtual_channel_reception_output) => {
                self.procedure = PendingProcedure::VirtualChannelReception(virtual_channel_reception_output);

                Ok(None)
            },
            Err(virtual_channel_reception_function_error) => Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.3.3 Virtual Channel Reception Function
    fn virtual_channel_reception(&mut self, mut virtual_channel_reception_output: VirtualChannelReceptionOutput<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let global_virtual_channel_identifier = virtual_channel_reception_output.global_virtual_channel_identifier;
        let loss_flag = virtual_channel_reception_output.loss_flag;

        if let Some(frame_secondary_header_service_data_unit) = virtual_channel_reception_output.frame_secondary_header_service_data_unit.take() {
            self.procedure = PendingProcedure::VirtualChannelReception(virtual_channel_reception_output);

            return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelFrameSecondaryHeaderIndication(VirtualChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit, global_virtual_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(loss_flag) }))));
        }

        if let Some(operational_control_field_service_data_unit) = virtual_channel_reception_output.operational_control_field_service_data_unit.take() {
            self.procedure = PendingProcedure::VirtualChannelReception(virtual_channel_reception_output);

            return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelOperationalControlFieldIndication(VirtualChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }))));
        }

        let transfer_frame_data_field_indication = match virtual_channel_reception_output.data_unit {
            VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields } => return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelAccessIndication(VirtualChannelAccessIndication { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag: Some(loss_flag), verification_status_code: None })))),
            VirtualChannelReceptionDataUnit::TransferFrameDataField(transfer_frame_data_field_indication) => transfer_frame_data_field_indication,
        };

        let index = match self.receiving_end.packet_extraction_functions.iter().position(|packet_extraction_function| packet_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(index) => index,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        match self.receiving_end.packet_extraction_functions[index].extract(transfer_frame_data_field_indication) {
            Ok(packet_extraction) => {
                self.procedure = PendingProcedure::PacketExtraction { index, global_virtual_channel_identifier, packet_extraction };

                Ok(None)
            },
            Err(packet_extraction_function_error) => Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.3.2 Packet Extraction Function
    fn packet_extraction(&mut self, index: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, mut packet_extraction: PacketExtraction<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let extracted_packet = match self.receiving_end.packet_extraction_functions[index].next_packet(&mut packet_extraction) {
            Some(extracted_packet) => extracted_packet,
            None => return Ok(None),
        };

        self.procedure = PendingProcedure::PacketExtraction { index, global_virtual_channel_identifier, packet_extraction };

        match extracted_packet {
            Ok(extracted_packet) => Ok(Some(ReceivedServiceDataUnit::Packet { index, global_virtual_channel_identifier, extracted_packet })),
            Err(packet_extraction_function_error) => Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.8.3.3 MC_FSH.indication
    fn master_channel_frame_secondary_header_indication(&self) -> Indication<'_> {
        let pending_master_channel_reception = match &self.procedure {
            PendingProcedure::MasterChannelReception(pending_master_channel_reception) => pending_master_channel_reception,
            _ => unreachable!(),
        };

        let tm_transfer_frame = match TmTransferFrame::new(pending_master_channel_reception.transfer_frame, self.receiving_end.all_frames_reception_function.presence_of_frame_error_control()) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(_) => unreachable!(),
        };

        match tm_transfer_frame.transfer_frame_secondary_header() {
            Some(transfer_frame_secondary_header) => Indication::MasterChannelFrameSecondaryHeaderIndication(MasterChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit: transfer_frame_secondary_header.buffer(), master_channel_identifier: pending_master_channel_reception.global_virtual_channel_identifier.master_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(pending_master_channel_reception.loss_flag) }),
            None => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
    fn master_channel_operational_control_field_indication(&self) -> Indication<'_> {
        let pending_master_channel_reception = match &self.procedure {
            PendingProcedure::MasterChannelReception(pending_master_channel_reception) => pending_master_channel_reception,
            _ => unreachable!(),
        };

        let tm_transfer_frame = match TmTransferFrame::new(pending_master_channel_reception.transfer_frame, self.receiving_end.all_frames_reception_function.presence_of_frame_error_control()) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(_) => unreachable!(),
        };

        match tm_transfer_frame.operational_control_field() {
            Some(operational_control_field) => Indication::MasterChannelOperationalControlFieldIndication(MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit: operational_control_field.buffer(), master_channel_identifier: pending_master_channel_reception.global_virtual_channel_identifier.master_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(pending_master_channel_reception.loss_flag) }),
            None => unreachable!(),
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::Loopback;
    use crate::service::test::RecordingUser;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::VALID_VIRTUAL_CHANNEL_IDENTIFIERS;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    pub(crate) fn generate(transfer_frames: &mut [u8; 2 * TRANSFER_FRAME_LENGTH]) {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());
        channel_coding.store_all(sending_end.release());

        transfer_frames.copy_from_slice(&channel_coding.buffer[..2 * TRANSFER_FRAME_LENGTH]);
    }

    fn encode_frame_error_control_field(transfer_frame: &mut [u8]) {
        let (encoded_transfer_frame, frame_error_control_field) = transfer_frame.split_at_mut(TRANSFER_FRAME_LENGTH - 2);

        expect(FrameErrorControlFieldMut::new(frame_error_control_field)).frame_error_control_field_encoding_procedure(encoded_transfer_frame);
    }

    #[test]
    fn receives_transfer_frames() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();

        expect(user.receive(receiving_end.receive(&mut transfer_frames)));

        assert_eq!(user.packet_count, 1);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.master_channel_operational_control_field_count, 2);

        expect(user.receive(receiving_end.receive(&mut transfer_frames[..TRANSFER_FRAME_LENGTH])));

        assert_eq!(user.master_channel_operational_control_field_count, 3);
        assert!(user.loss_flags);
    }

    #[test]
    fn discards_transfer_frames_with_detected_errors() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        transfer_frames[10] ^= 0xFF;

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();

        expect(user.receive(receiving_end.receive(&mut transfer_frames)));

        assert_eq!(user.packet_count, 0);
        assert_eq!(user.master_channel_operational_control_field_count, 1);
        assert_eq!(user.receive(receiving_end.receive(&mut transfer_frames[..TRANSFER_FRAME_LENGTH + 1])), Err(ReceivingEndError::InvalidReceivedLength));
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        transfer_frames[1] = 0x21;

        encode_frame_error_control_field(&mut transfer_frames[..TRANSFER_FRAME_LENGTH]);

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();

        assert_eq!(user.receive(receiving_end.receive(&mut transfer_frames[..TRANSFER_FRAME_LENGTH])), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn routes_frame_services() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let master_channel = MasterChannelManagedParameters { valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS, ..master_channel(None, true) };
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 0))];
        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_demultiplexing_functions = [expect(VirtualChannelDemultiplexingFunction::new(master_channel, &mut virtual_channel_frame_service_access_points))];
        let mut virtual_channel_reception_functions: [VirtualChannelReceptionFunction<'_, NoSpaceDataLinkSecurity>; 0] = [];
        let mut packet_extraction_functions: [PacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];

        let mut receiving_end = ReceivingEnd::new(expect(AllFramesReceptionFunction::new(physical_channel)), None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);
        let mut user = RecordingUser::default();
        let mut virtual_channel_frames = transfer_frames;

        expect(user.receive(receiving_end.receive(&mut virtual_channel_frames)));

        assert_eq!(user.virtual_channel_frame_count, 2);
        assert_eq!(user.frame_loss_flags[..2], [Some(false), Some(false)]);
        assert_eq!(user.master_channel_operational_control_field_count, 2);

        receiving_end.master_channel_demultiplexing_function = Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points)));

        expect(user.receive(receiving_end.receive(&mut transfer_frames)));

        assert_eq!(user.master_channel_frame_count, 2);
        assert_eq!(user.virtual_channel_frame_count, 2);
        assert_eq!(user.master_channel_operational_control_field_count, 2);
    }

    #[test]
    fn polls_indications_in_order() {
        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let master_channel = MasterChannelManagedParameters { valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS, ..master_channel(Some(2), false) };
        let virtual_channel = VirtualChannelManagedParameters { data_field_content: DataFieldContent::VirtualChannelAccessServiceDataUnit, ..virtual_channel(None, true, None) };
        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_reception_functions = [expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel, NoSpaceDataLinkSecurity))];
        let mut packet_extraction_functions: [PacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut receiving_end = ReceivingEnd::new(expect(AllFramesReceptionFunction::new(physical_channel)), None, &mut master_channel_reception_functions, &mut [], &mut virtual_channel_reception_functions, &mut packet_extraction_functions);
        let mut transfer_frame = [0xA5u8; TRANSFER_FRAME_LENGTH];

        transfer_frame[..8].copy_from_slice(&[0x00, 0x13, 0x00, 0x00, 0xD8, 0x00, 0x01, 0xAB]);
        transfer_frame[26..30].copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);

        encode_frame_error_control_field(&mut transfer_frame);

        let mut receiving_end_indications = expect(receiving_end.receive(&mut transfer_frame));

        match expect(receiving_end_indications.poll()) {
            Some(Indication::MasterChannelFrameSecondaryHeaderIndication(master_channel_frame_secondary_header_indication)) => {
                assert_eq!(master_channel_frame_secondary_header_indication.frame_secondary_header_service_data_unit, &[0x01, 0xAB]);
                assert_eq!(master_channel_frame_secondary_header_indication.master_channel_identifier, master_channel_identifier(1));
                assert_eq!(master_channel_frame_secondary_header_indication.frame_secondary_header_service_data_unit_loss_flag, Some(false));
            },
            _ => panic!("missing MC_FSH.indication"),
        }

        match expect(receiving_end_indications.poll()) {
            Some(Indication::VirtualChannelOperationalControlFieldIndication(virtual_channel_operational_control_field_indication)) => {
                assert_eq!(virtual_channel_operational_control_field_indication.operational_control_field_service_data_unit, &[0x01, 0x02, 0x03, 0x04]);
                assert_eq!(virtual_channel_operational_control_field_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
                assert_eq!(virtual_channel_operational_control_field_indication.operational_control_field_service_data_unit_loss_flag, Some(false));
            },
            _ => panic!("missing VC_OCF.indication"),
        }

        match expect(receiving_end_indications.poll()) {
            Some(Indication::VirtualChannelAccessIndication(virtual_channel_access_indication)) => {
                assert_eq!(virtual_channel_access_indication.virtual_channel_access_service_data_unit, &[0xA5; 18]);
                assert_eq!(virtual_channel_access_indication.virtual_channel_access_status_fields, VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 });
                assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
            },
            _ => panic!("missing VCA.indication"),
        }

        assert!(expect(receiving_end_indications.poll()).is_none());
    }

    #[test]
    fn rejects_unmanaged_packet_extraction_functions() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        loopback_fixture!(_sending_end, receiving_end);

        receiving_end.packet_extraction_functions = &mut [];

        let mut user = RecordingUser::default();

        assert_eq!(user.receive(receiving_end.receive(&mut transfer_frames)), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(user.packet_count, 0);
        assert_eq!(user.master_channel_operational_control_field_count, 2);
    }
}
