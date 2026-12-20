use core::mem;
use core::slice::ChunksExactMut;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::packet_extraction_function::packet_extraction_function::ExtractedPacket;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtraction;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

pub use crate::service::receiving_end::Indication;
pub use crate::service::receiving_end::ReceivingEndError;

type ProviderError<Security> = ReceivingEndError<<Security as ProcessSecurity>::Error>;

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Security, Length> {
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
    pub packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
    pub bitstream_extraction_functions: &'p mut [BitstreamExtractionFunction],
}

impl<'p, 'c, 'b, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEnd<'p, 'c, 'b, Security, Length> {
    /// CCSDS 732.0-B-5 - 2.2.4 Restrictions on Services
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
        packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
        bitstream_extraction_functions: &'p mut [BitstreamExtractionFunction],
    ) -> Result<Self, ReceivingEndError> {
        let master_channel_frame_service_access_points = match &master_channel_demultiplexing_function {
            Some(master_channel_demultiplexing_function) => master_channel_demultiplexing_function.master_channel_frame_service_access_points(),
            None => &[],
        };

        let virtual_channel_frame_service = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| !virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().is_empty());

        if all_frames_reception_function.physical_channel().presence_of_insert_zone && (!master_channel_frame_service_access_points.is_empty() || virtual_channel_frame_service) {
            return Err(ReceivingEndError::ViolatedServiceRestriction);
        }

        for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
            let master_channel_identifier = master_channel_frame_service_access_point.master_channel_identifier;
            let virtual_channel_demultiplexing = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier));
            let virtual_channel_reception = virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.global_virtual_channel_identifier().master_channel_identifier == master_channel_identifier);

            if virtual_channel_demultiplexing || virtual_channel_reception {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        for virtual_channel_demultiplexing_function in virtual_channel_demultiplexing_functions.iter() {
            for virtual_channel_frame_service_access_point in virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().iter() {
                if virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier)) {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        for packet_extraction_function in packet_extraction_functions.iter() {
            let global_virtual_channel_identifier = packet_extraction_function.global_virtual_channel_identifier();

            if !virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::MultiplexingProtocolDataUnit { .. })) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        for bitstream_extraction_function in bitstream_extraction_functions.iter() {
            let global_virtual_channel_identifier = bitstream_extraction_function.global_virtual_channel_identifier();

            if !virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::BitstreamProtocolDataUnit { .. })) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        Ok(Self { all_frames_reception_function, master_channel_demultiplexing_function, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions, bitstream_extraction_functions })
    }

    /// CCSDS 732.0-B-5 - 3.8.2.4 Frame Loss Flag
    pub fn frame_loss_signal(&mut self) {
        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            master_channel_demultiplexing_function.frame_loss_signal();
        }

        self.all_frames_reception_function.frame_loss_signal();
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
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

        Ok(GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header))
    }

    /// CCSDS 732.0-B-5 - 4.3.7 All Frames Reception Function
    pub fn receive<'e>(&'e mut self, data: &'e mut [u8]) -> Result<ReceivingEndIndications<'e, 'p, 'c, 'b, Security, Length>, ProviderError<Security>> {
        let transfer_frame_length = self.all_frames_reception_function.transfer_frame_length();

        if transfer_frame_length == 0 || !data.len().is_multiple_of(transfer_frame_length) {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        Ok(ReceivingEndIndications { receiving_end: self, transfer_frames: data.chunks_exact_mut(transfer_frame_length), procedure: PendingProcedure::AllFramesReception })
    }
}

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
enum PendingProcedure<'e> {
    AllFramesReception,
    MasterChannelDemultiplexing(&'e mut [u8]),
    VirtualChannelReception(VirtualChannelReceptionOutput<'e>),
    PacketExtraction { index: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_extraction: PacketExtraction<'e> },
}

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
enum ReceivedServiceDataUnit<'e> {
    Indication(Indication<'e>),
    InsertServiceDataUnit,
    Packet { index: usize, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, extracted_packet: ExtractedPacket<'e> },
}

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEndIndications<'e, 'p, 'c, 'b, Security, Length> {
    receiving_end: &'e mut ReceivingEnd<'p, 'c, 'b, Security, Length>,
    transfer_frames: ChunksExactMut<'e, u8>,
    procedure: PendingProcedure<'e>,
}

impl<'e, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEndIndications<'e, '_, '_, '_, Security, Length> {
    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    pub fn poll(&mut self) -> Result<Option<Indication<'_>>, ProviderError<Security>> {
        let received_service_data_unit = loop {
            let received_service_data_unit = match mem::replace(&mut self.procedure, PendingProcedure::AllFramesReception) {
                PendingProcedure::AllFramesReception => match self.transfer_frames.next() {
                    Some(transfer_frame) => Ok(self.transfer_frame(transfer_frame)),
                    None => return Ok(None),
                },
                PendingProcedure::MasterChannelDemultiplexing(transfer_frame) => self.master_channel_demultiplexing(transfer_frame),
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
            ReceivedServiceDataUnit::InsertServiceDataUnit => Ok(Some(self.insert_indication())),
            ReceivedServiceDataUnit::Packet { index, global_virtual_channel_identifier, extracted_packet } => {
                let packet_extraction_output = self.receiving_end.packet_extraction_functions[index].packet(extracted_packet);

                Ok(Some(Indication::VirtualChannelPacketIndication(VirtualChannelPacketIndication { packet: packet_extraction_output.packet, global_virtual_channel_identifier, packet_version_number: packet_extraction_output.packet_version_number, packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator), verification_status_code: None })))
            },
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.7 All Frames Reception Function
    fn transfer_frame(&mut self, transfer_frame: &'e mut [u8]) -> Option<ReceivedServiceDataUnit<'e>> {
        let transfer_frame = match self.receiving_end.all_frames_reception_function.receive(transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(_) => return None,
        };

        self.procedure = PendingProcedure::MasterChannelDemultiplexing(transfer_frame);

        if self.receiving_end.all_frames_reception_function.physical_channel().presence_of_insert_zone { Some(ReceivedServiceDataUnit::InsertServiceDataUnit) } else { None }
    }

    /// CCSDS 732.0-B-5 - 4.3.6 Master Channel Demultiplexing Function
    fn master_channel_demultiplexing(&mut self, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let global_virtual_channel_identifier = match ReceivingEnd::<Security, Length>::global_virtual_channel_identifier(transfer_frame) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        if let Some(master_channel_demultiplexing_function) = &mut self.receiving_end.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::MasterChannelFrameIndication(MasterChannelFrameIndication { frame: transfer_frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) })))),
                Ok(Some(MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_))) => {},
                Ok(None) => return Ok(None),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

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
            None => return Ok(None),
        };

        match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(virtual_channel_reception_output) => {
                self.procedure = PendingProcedure::VirtualChannelReception(virtual_channel_reception_output);

                Ok(None)
            },
            Err(virtual_channel_reception_function_error) => Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.4 Virtual Channel Reception Function
    fn virtual_channel_reception(&mut self, mut virtual_channel_reception_output: VirtualChannelReceptionOutput<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let global_virtual_channel_identifier = virtual_channel_reception_output.global_virtual_channel_identifier;
        let loss_flag = virtual_channel_reception_output.loss_flag;

        if let Some(operational_control_field_service_data_unit) = virtual_channel_reception_output.operational_control_field_service_data_unit.take() {
            self.procedure = PendingProcedure::VirtualChannelReception(virtual_channel_reception_output);

            return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelOperationalControlFieldIndication(VirtualChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }))));
        }

        match virtual_channel_reception_output.data_unit {
            VirtualChannelReceptionDataUnit::MultiplexingProtocolDataUnit(multiplexing_protocol_data_unit) => {
                let index = match self.receiving_end.packet_extraction_functions.iter().position(|packet_extraction_function| packet_extraction_function.matches(&global_virtual_channel_identifier)) {
                    Some(index) => index,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match self.receiving_end.packet_extraction_functions[index].extract(multiplexing_protocol_data_unit, loss_flag) {
                    Ok(packet_extraction) => {
                        self.procedure = PendingProcedure::PacketExtraction { index, global_virtual_channel_identifier, packet_extraction };

                        Ok(None)
                    },
                    Err(packet_extraction_function_error) => Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
                }
            },
            VirtualChannelReceptionDataUnit::BitstreamProtocolDataUnit(bitstream_protocol_data_unit) => {
                let bitstream_extraction_function = match self.receiving_end.bitstream_extraction_functions.iter_mut().find(|bitstream_extraction_function| bitstream_extraction_function.matches(&global_virtual_channel_identifier)) {
                    Some(bitstream_extraction_function) => bitstream_extraction_function,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match bitstream_extraction_function.extract(bitstream_protocol_data_unit, loss_flag) {
                    Ok(bitstream_extraction_output) => Ok(bitstream_extraction_output.map(|bitstream_extraction_output| ReceivedServiceDataUnit::Indication(Indication::BitstreamIndication(BitstreamIndication { bitstream_data: bitstream_extraction_output.bitstream_data, number_of_bits: bitstream_extraction_output.number_of_bits, global_virtual_channel_identifier, bitstream_data_loss_flag: Some(bitstream_extraction_output.bitstream_data_loss_flag), verification_status_code: None })))),
                    Err(bitstream_extraction_function_error) => Err(ReceivingEndError::BitstreamExtractionFunctionError(bitstream_extraction_function_error)),
                }
            },
            VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit(virtual_channel_access_service_data_unit) => Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelAccessIndication(VirtualChannelAccessIndication { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag: Some(loss_flag), verification_status_code: None })))),
            VirtualChannelReceptionDataUnit::IdleData => Ok(None),
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.2 Packet Extraction Function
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

    /// CCSDS 732.0-B-5 - 3.9.3.3 INSERT.indication
    fn insert_indication(&mut self) -> Indication<'_> {
        let transfer_frame = match &self.procedure {
            PendingProcedure::MasterChannelDemultiplexing(transfer_frame) => transfer_frame,
            _ => unreachable!(),
        };

        let physical_channel_name = self.receiving_end.all_frames_reception_function.physical_channel().physical_channel_name;

        match self.receiving_end.all_frames_reception_function.insert_service_data_unit(transfer_frame) {
            Ok((insert_service_data_unit, insert_service_data_unit_loss_flag)) => Indication::InsertIndication(InsertIndication { insert_service_data_unit, physical_channel_name, insert_service_data_unit_loss_flag: Some(insert_service_data_unit_loss_flag) }),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexing_protocol_data_unit;
    use crate::function::managed_parameters::test::packet_transfer;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::Loopback;
    use crate::service::test::RecordingUser;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::frame_service_fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::insert_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::transfer_frame;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn receiving_end<'c, 'b>(
        physical_channel: PhysicalChannelManagedParameters<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        virtual_channel_demultiplexing_functions: &mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &mut [VirtualChannelReceptionFunction<'c, NoSpaceDataLinkSecurity>],
        packet_extraction_functions: &mut [PacketExtractionFunction<'c, 'b, SpacePacketAndEncapsulationPacket>],
        bitstream_extraction_functions: &mut [BitstreamExtractionFunction],
    ) -> Result<(), ReceivingEndError> {
        let all_frames_reception_function = expect(AllFramesReceptionFunction::new(physical_channel));

        match ReceivingEnd::new(all_frames_reception_function, master_channel_demultiplexing_function, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions, bitstream_extraction_functions) {
            Ok(_) => Ok(()),
            Err(receiving_end_error) => Err(receiving_end_error),
        }
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let insert_physical_channel = PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, ..physical_channel };
        let virtual_channel_0 = virtual_channel(0, multiplexing_protocol_data_unit(), false, None);
        let virtual_channel_1 = virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None);
        let mut packet_extraction_buffer = [0u8; 64];
        let mut master_channel_frame_service_access_points_1 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_2 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_3 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_4 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];
        let mut virtual_channel_frame_service_access_points_1 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];
        let mut virtual_channel_frame_service_access_points_2 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 0))];
        let mut virtual_channel_frame_service_access_points_3 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];
        let mut virtual_channel_demultiplexing_functions_1 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut []))];
        let mut virtual_channel_demultiplexing_functions_2 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_1))];
        let mut virtual_channel_demultiplexing_functions_3 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_2))];
        let mut virtual_channel_demultiplexing_functions_4 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_3))];
        let mut virtual_channel_reception_functions = [
            expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel(1), virtual_channel_0, NoSpaceDataLinkSecurity)),
            expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel(1), virtual_channel_1, NoSpaceDataLinkSecurity)),
        ];
        let mut packet_extraction_functions = [expect(PacketExtractionFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(), SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer))];
        let mut bitstream_extraction_functions = [BitstreamExtractionFunction::new(global_virtual_channel_identifier(1, 0))];

        assert_eq!(receiving_end(insert_physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(insert_physical_channel, &mut master_channel_frame_service_access_points_1))), &mut [], &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(insert_physical_channel, None, &mut virtual_channel_demultiplexing_functions_2, &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_2))), &mut virtual_channel_demultiplexing_functions_1, &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_3))), &mut [], &mut virtual_channel_reception_functions, &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut virtual_channel_demultiplexing_functions_3, &mut virtual_channel_reception_functions, &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut [], &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut [], &mut virtual_channel_reception_functions, &mut [], &mut bitstream_extraction_functions), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_4))), &mut virtual_channel_demultiplexing_functions_4, &mut virtual_channel_reception_functions, &mut [], &mut []), Ok(()));
    }

    #[test]
    fn receives_from_lower_layer() {
        frame_service_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());

        let mut user = RecordingUser::default();
        let length = channel_coding.length;

        expect(user.receive(receiving_end.receive(&mut channel_coding.buffer[..length])));

        assert_eq!(user.packet_count, 1);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert!(matches!(receiving_end.receive(&mut channel_coding.buffer[..TRANSFER_FRAME_LENGTH - 1]), Err(ReceivingEndError::InvalidReceivedLength)));
    }

    #[test]
    fn discards_transfer_frames() {
        frame_service_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let virtual_channel_frame = transfer_frame(1, 1, 0);
        let mut corrupted_transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];

        channel_coding.store(expect(sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        corrupted_transfer_frame.copy_from_slice(&channel_coding.buffer[..TRANSFER_FRAME_LENGTH]);
        corrupted_transfer_frame[8] ^= 0x01;

        let mut transfer_frames = [corrupted_transfer_frame, transfer_frame(3, 0, 0), transfer_frame(1, 63, 0), transfer_frame(1, 3, 0)];
        let mut user = RecordingUser::default();

        expect(user.receive(receiving_end.receive(transfer_frames.as_flattened_mut())));

        assert_eq!(user.virtual_channel_frame_count, 0);
        assert_eq!(user.master_channel_frame_count, 0);
        assert_eq!(user.packet_count, 0);
    }

    #[test]
    fn signals_frame_loss() {
        insert_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.insert_request(&InsertRequest { insert_service_data_unit: &[0x11, 0x22], physical_channel_name: "test" }));
        channel_coding.store_all(sending_end.release());
        channel_coding.store_all(sending_end.release());

        let mut user = RecordingUser::default();
        let length = channel_coding.length;

        receiving_end.frame_loss_signal();

        expect(user.receive(receiving_end.receive(&mut channel_coding.buffer[..length])));

        assert_eq!(user.insert_count, 2);
        assert_eq!(&user.insert_service_data_unit_loss_flags[..2], &[Some(true), Some(false)]);
    }
}
