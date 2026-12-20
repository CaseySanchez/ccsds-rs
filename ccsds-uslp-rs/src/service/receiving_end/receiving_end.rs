use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use core::mem;
use core::ops::Range;
use crate::function::AccessServiceDataUnitExtraction;
use crate::function::ExtractedPacket;
use crate::function::PacketExtractionProgress;
use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::ReassembledServiceDataUnit;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::all_frames_reception_function::all_frames_reception_function::ReceivedTransferFrames;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
use crate::function::multiplexer_access_point_octet_stream_extraction_function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunction;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
use crate::function::transfer_frame_address;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use crate::function::virtual_channel_reception_function::ServiceAccessPoint as VirtualChannelReceptionServiceAccessPoint;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_indication::OctetStreamIndication;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
use crate::service::receiving_end::Indication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

pub use crate::service::receiving_end::ReceivingEndError;

type ProviderError<Security> = ReceivingEndError<<Security as ProcessSecurity>::Error>;

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Parameters, Security>],
    pub virtual_channel_packet_extraction_functions: &'p mut [VirtualChannelPacketExtractionFunction<'c, 'b, Length>],
    pub virtual_channel_access_service_data_unit_extractions: &'p mut [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'b>)],
    pub multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
    pub multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
    pub multiplexer_access_point_access_service_data_unit_extraction_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b>],
    pub multiplexer_access_point_octet_stream_extraction_functions: &'p [MultiplexerAccessPointOctetStreamExtractionFunction],
}

impl<'p, 'c, 'b, Parameters, Security, Length> ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 732.1-B-3 - 2.2.5 Restrictions on Services
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Parameters, Security>],
        virtual_channel_packet_extraction_functions: &'p mut [VirtualChannelPacketExtractionFunction<'c, 'b, Length>],
        virtual_channel_access_service_data_unit_extractions: &'p mut [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'b>)],
        multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
        multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
        multiplexer_access_point_access_service_data_unit_extraction_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b>],
        multiplexer_access_point_octet_stream_extraction_functions: &'p [MultiplexerAccessPointOctetStreamExtractionFunction],
    ) -> Result<Self, ReceivingEndError> {
        for virtual_channel_demultiplexing_function in virtual_channel_demultiplexing_functions.iter() {
            for virtual_channel_frame_service_access_point in virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().iter() {
                if virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier)) {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        if let Some(master_channel_demultiplexing_function) = &master_channel_demultiplexing_function {
            let master_channel_frame_service_access_points = master_channel_demultiplexing_function.master_channel_frame_service_access_points();

            if !master_channel_frame_service_access_points.is_empty() && virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism.is_some()) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }

            for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
                let master_channel_identifier = master_channel_frame_service_access_point.master_channel_identifier;
                let master_channel_reception = master_channel_reception_functions.iter().any(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier));
                let virtual_channel_demultiplexing = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier));

                if master_channel_reception || virtual_channel_demultiplexing {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        Ok(Self {
            all_frames_reception_function,
            master_channel_demultiplexing_function,
            master_channel_reception_functions,
            virtual_channel_demultiplexing_functions,
            virtual_channel_reception_functions,
            virtual_channel_packet_extraction_functions,
            virtual_channel_access_service_data_unit_extractions,
            multiplexer_access_point_demultiplexing_functions,
            multiplexer_access_point_packet_extraction_functions,
            multiplexer_access_point_access_service_data_unit_extraction_functions,
            multiplexer_access_point_octet_stream_extraction_functions,
        })
    }

    /// CCSDS 732.1-B-3 - 3.10.2.3 Frame Loss Flag
    pub fn frame_loss_signal(&mut self) {
        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            master_channel_demultiplexing_function.frame_loss_signal();
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.3 FARM Procedure
    pub fn report(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Option<CommunicationsLinkControlWordReport> {
        match self.virtual_channel_reception_functions.iter().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function.report(),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.3 FARM Procedure
    pub fn buffer_release_signal(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) {
        if let Some(virtual_channel_reception_function) = self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            virtual_channel_reception_function.buffer_release_signal();
        }
    }

    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive<'e>(&'e mut self, data: &'e mut [u8]) -> ReceivingEndIndications<'e, 'p, 'c, 'b, Parameters, Security, Length> {
        let transfer_frames = self.all_frames_reception_function.receive(data);

        ReceivingEndIndications { receiving_end: self, transfer_frames, procedure: PendingProcedure::AllFramesReception }
    }
}

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
enum PendingProcedure<'e> {
    AllFramesReception,
    MasterChannelDemultiplexing(&'e mut [u8]),
    VirtualChannelDemultiplexing(&'e mut [u8]),
    MultiplexerAccessPointPacketExtraction { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, packet_extraction_progress: PacketExtractionProgress<'e> },
    VirtualChannelPacketExtraction { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, packet_extraction_progress: PacketExtractionProgress<'e> },
}

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
enum ReceivedServiceDataUnit<'e> {
    Indication(Indication<'e>),
    InsertServiceDataUnit,
    OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit: Range<usize>, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, operational_control_field_service_data_unit_loss_flag: bool },
    MultiplexerAccessPointPacket { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, extracted_packet: ExtractedPacket<'e> },
    VirtualChannelPacket { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, extracted_packet: ExtractedPacket<'e> },
    MultiplexerAccessPointAccessServiceDataUnit { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, reassembled_service_data_unit: ReassembledServiceDataUnit<'e> },
    VirtualChannelAccessServiceDataUnit { index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, reassembled_service_data_unit: ReassembledServiceDataUnit<'e> },
}

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEndIndications<'e, 'p, 'c, 'b, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    receiving_end: &'e mut ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>,
    transfer_frames: ReceivedTransferFrames<'c, 'e>,
    procedure: PendingProcedure<'e>,
}

impl<'e, Parameters, Security, Length> ReceivingEndIndications<'e, '_, '_, '_, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn poll(&mut self) -> Result<Option<Indication<'_>>, ProviderError<Security>> {
        let received_service_data_unit = loop {
            let received_service_data_unit = match mem::replace(&mut self.procedure, PendingProcedure::AllFramesReception) {
                PendingProcedure::AllFramesReception => match self.transfer_frames.next() {
                    Some(Ok(transfer_frame)) => Ok(self.transfer_frame(transfer_frame)),
                    Some(Err(_)) => Ok(None),
                    None => return Ok(None),
                },
                PendingProcedure::MasterChannelDemultiplexing(transfer_frame) => self.master_channel_demultiplexing(transfer_frame),
                PendingProcedure::VirtualChannelDemultiplexing(transfer_frame) => self.virtual_channel_demultiplexing(transfer_frame),
                PendingProcedure::MultiplexerAccessPointPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress } => self.multiplexer_access_point_packet_extraction(index, transfer_frame_data_field_indication, packet_extraction_progress),
                PendingProcedure::VirtualChannelPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress } => self.virtual_channel_packet_extraction(index, transfer_frame_data_field_indication, packet_extraction_progress),
            };

            match received_service_data_unit {
                Ok(Some(received_service_data_unit)) => break received_service_data_unit,
                Ok(None) => {},
                Err(receiving_end_error) => return Err(receiving_end_error),
            }
        };

        match received_service_data_unit {
            ReceivedServiceDataUnit::Indication(indication) => Ok(Some(indication)),
            ReceivedServiceDataUnit::InsertServiceDataUnit => {
                let physical_channel_name = self.receiving_end.all_frames_reception_function.physical_channel().physical_channel_name;

                match self.receiving_end.all_frames_reception_function.insert_service_data_unit(self.transfer_frame_in_process()) {
                    Some(insert_service_data_unit) => Ok(Some(Indication::InsertIndication(InsertIndication { insert_service_data_unit, physical_channel_name, insert_service_data_unit_loss_flag: None }))),
                    None => unreachable!(),
                }
            },
            ReceivedServiceDataUnit::OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag } => {
                let operational_control_field_service_data_unit = &self.transfer_frame_in_process()[operational_control_field_service_data_unit];

                Ok(Some(Indication::MasterChannelOperationalControlFieldIndication(MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(operational_control_field_service_data_unit_loss_flag) })))
            },
            ReceivedServiceDataUnit::MultiplexerAccessPointPacket { index, transfer_frame_data_field_indication, extracted_packet } => {
                let packet_extraction_output = self.receiving_end.multiplexer_access_point_packet_extraction_functions[index].packet(extracted_packet);

                Ok(Some(Indication::MultiplexerAccessPointPacketIndication(MultiplexerAccessPointPacketIndication {
                    packet: packet_extraction_output.packet,
                    global_multiplexer_access_point_identifier: transfer_frame_data_field_indication.global_multiplexer_access_point_identifier,
                    packet_version_number: packet_extraction_output.packet_version_number,
                    quality_of_service: Some(transfer_frame_data_field_indication.service_type),
                    packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator),
                    verification_status_code: transfer_frame_data_field_indication.verification_status_code,
                })))
            },
            ReceivedServiceDataUnit::VirtualChannelPacket { index, transfer_frame_data_field_indication, extracted_packet } => {
                let packet_extraction_output = self.receiving_end.virtual_channel_packet_extraction_functions[index].packet(extracted_packet);

                Ok(Some(Indication::VirtualChannelPacketIndication(VirtualChannelPacketIndication {
                    packet: packet_extraction_output.packet,
                    global_virtual_channel_identifier: transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier,
                    packet_version_number: packet_extraction_output.packet_version_number,
                    service_type: Some(transfer_frame_data_field_indication.service_type),
                    packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator),
                    verification_status_code: transfer_frame_data_field_indication.verification_status_code,
                })))
            },
            ReceivedServiceDataUnit::MultiplexerAccessPointAccessServiceDataUnit { index, transfer_frame_data_field_indication, reassembled_service_data_unit } => Ok(Some(Indication::MultiplexerAccessPointAccessIndication(MultiplexerAccessPointAccessIndication {
                multiplexer_access_point_access_service_data_unit: self.receiving_end.multiplexer_access_point_access_service_data_unit_extraction_functions[index].service_data_unit(reassembled_service_data_unit),
                global_multiplexer_access_point_identifier: transfer_frame_data_field_indication.global_multiplexer_access_point_identifier,
                quality_of_service: Some(transfer_frame_data_field_indication.service_type),
                multiplexer_access_point_access_service_data_unit_loss_flag: Some(transfer_frame_data_field_indication.loss_flag),
                verification_status_code: transfer_frame_data_field_indication.verification_status_code,
            }))),
            ReceivedServiceDataUnit::VirtualChannelAccessServiceDataUnit { index, transfer_frame_data_field_indication, reassembled_service_data_unit } => {
                let (_, access_service_data_unit_extraction) = &self.receiving_end.virtual_channel_access_service_data_unit_extractions[index];

                Ok(Some(Indication::VirtualChannelAccessIndication(VirtualChannelAccessIndication {
                    virtual_channel_access_service_data_unit: access_service_data_unit_extraction.service_data_unit(reassembled_service_data_unit),
                    global_virtual_channel_identifier: transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier,
                    service_type: Some(transfer_frame_data_field_indication.service_type),
                    verification_status_code: transfer_frame_data_field_indication.verification_status_code,
                })))
            },
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.1 Overview
    fn transfer_frame_in_process(&self) -> &[u8] {
        match &self.procedure {
            PendingProcedure::MasterChannelDemultiplexing(transfer_frame) | PendingProcedure::VirtualChannelDemultiplexing(transfer_frame) => transfer_frame,
            _ => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
    fn transfer_frame(&mut self, transfer_frame: &'e mut [u8]) -> Option<ReceivedServiceDataUnit<'e>> {
        let insert_service_data_unit = self.receiving_end.all_frames_reception_function.insert_service_data_unit(transfer_frame).is_some();

        self.procedure = PendingProcedure::MasterChannelDemultiplexing(transfer_frame);

        if insert_service_data_unit { Some(ReceivedServiceDataUnit::InsertServiceDataUnit) } else { None }
    }

    /// CCSDS 732.1-B-3 - 4.3.10 Master Channel Demultiplexing Function
    fn master_channel_demultiplexing(&mut self, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let master_channel_identifier = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        if let Some(master_channel_demultiplexing_function) = &mut self.receiving_end.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => {
                    if let Err(receiving_end_error) = self.uslp_transfer_frame(transfer_frame) {
                        return Err(receiving_end_error);
                    }

                    return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::MasterChannelFrameIndication(MasterChannelFrameIndication { frame: transfer_frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }))));
                },
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(_))) => {},
                Ok(None) => return Ok(None),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        let received_service_data_unit = match self.receiving_end.master_channel_reception_functions.iter_mut().find(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier)) {
            Some(master_channel_reception_function) => match master_channel_reception_function.reception(transfer_frame) {
                Ok(Some(operational_control_field_reception)) => Some(ReceivedServiceDataUnit::OperationalControlFieldServiceDataUnit {
                    operational_control_field_service_data_unit: operational_control_field_reception.operational_control_field,
                    global_virtual_channel_identifier: operational_control_field_reception.global_virtual_channel_identifier,
                    operational_control_field_service_data_unit_loss_flag: operational_control_field_reception.operational_control_field_service_data_unit_loss_flag,
                }),
                Ok(None) => None,
                Err(master_channel_reception_function_error) => return Err(ReceivingEndError::MasterChannelReceptionFunctionError(master_channel_reception_function_error)),
            },
            None => None,
        };

        self.procedure = PendingProcedure::VirtualChannelDemultiplexing(transfer_frame);

        Ok(received_service_data_unit)
    }

    /// CCSDS 732.1-B-3 - 4.3.8 Virtual Channel Demultiplexing Function
    fn virtual_channel_demultiplexing(&mut self, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let global_virtual_channel_identifier = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        if let Some(virtual_channel_demultiplexing_function) = self.receiving_end.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => {
                    if let Err(receiving_end_error) = self.uslp_transfer_frame(transfer_frame) {
                        return Err(receiving_end_error);
                    }

                    return Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelFrameIndication(VirtualChannelFrameIndication { frame: transfer_frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }))));
                },
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_))) => {},
                Ok(None) => return Ok(None),
                Err(virtual_channel_demultiplexing_function_error) => return Err(ReceivingEndError::VirtualChannelDemultiplexingFunctionError(virtual_channel_demultiplexing_function_error)),
            }
        }

        let virtual_channel_reception_function = match self.receiving_end.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Ok(None),
        };

        let virtual_channel_reception_output = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(Some(virtual_channel_reception_output)) => virtual_channel_reception_output,
            Ok(None) => return Ok(None),
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        let transfer_frame_data_field_indication = virtual_channel_reception_output.transfer_frame_data_field_indication;

        match virtual_channel_reception_output.service_access_point {
            VirtualChannelReceptionServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction => self.multiplexer_access_point_demultiplexing(transfer_frame_data_field_indication),
            VirtualChannelReceptionServiceAccessPoint::VirtualChannelPacketExtractionFunction => {
                let index = match self.receiving_end.virtual_channel_packet_extraction_functions.iter().position(|virtual_channel_packet_extraction_function| virtual_channel_packet_extraction_function.matches(&global_virtual_channel_identifier)) {
                    Some(index) => index,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match self.receiving_end.virtual_channel_packet_extraction_functions[index].extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
                    Ok(packet_extraction_progress) => {
                        self.procedure = PendingProcedure::VirtualChannelPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress };

                        Ok(None)
                    },
                    Err(virtual_channel_packet_extraction_function_error) => Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
                }
            },
            VirtualChannelReceptionServiceAccessPoint::VirtualChannelAccessServiceUser => {
                let index = match self.receiving_end.virtual_channel_access_service_data_unit_extractions.iter().position(|(extraction_global_virtual_channel_identifier, _)| *extraction_global_virtual_channel_identifier == global_virtual_channel_identifier) {
                    Some(index) => index,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                let (_, access_service_data_unit_extraction) = &mut self.receiving_end.virtual_channel_access_service_data_unit_extractions[index];

                match access_service_data_unit_extraction.reassemble(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
                    Ok(Some(reassembled_service_data_unit)) => Ok(Some(ReceivedServiceDataUnit::VirtualChannelAccessServiceDataUnit { index, transfer_frame_data_field_indication, reassembled_service_data_unit })),
                    Ok(None) => Ok(None),
                    Err(transfer_frame_data_field_extraction_error) => Err(ReceivingEndError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
                }
            },
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.5 MAP Demultiplexing Function
    fn multiplexer_access_point_demultiplexing(&mut self, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_demultiplexing_function = match self.receiving_end.multiplexer_access_point_demultiplexing_functions.iter().find(|multiplexer_access_point_demultiplexing_function| multiplexer_access_point_demultiplexing_function.matches(&global_multiplexer_access_point_identifier.global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let (service_access_point, transfer_frame_data_field_indication) = match multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication) {
            Ok(Some(multiplexer_access_point_demultiplexing_output)) => multiplexer_access_point_demultiplexing_output,
            Ok(None) => return Ok(None),
            Err(multiplexer_access_point_demultiplexing_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointDemultiplexingFunctionError(multiplexer_access_point_demultiplexing_function_error)),
        };

        match service_access_point {
            ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction => {
                let index = match self.receiving_end.multiplexer_access_point_packet_extraction_functions.iter().position(|multiplexer_access_point_packet_extraction_function| multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(index) => index,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match self.receiving_end.multiplexer_access_point_packet_extraction_functions[index].extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
                    Ok(packet_extraction_progress) => {
                        self.procedure = PendingProcedure::MultiplexerAccessPointPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress };

                        Ok(None)
                    },
                    Err(multiplexer_access_point_packet_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
                }
            },
            ServiceAccessPoint::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction => {
                let index = match self.receiving_end.multiplexer_access_point_access_service_data_unit_extraction_functions.iter().position(|multiplexer_access_point_access_service_data_unit_extraction_function| multiplexer_access_point_access_service_data_unit_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(index) => index,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match self.receiving_end.multiplexer_access_point_access_service_data_unit_extraction_functions[index].reassemble(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
                    Ok(Some(reassembled_service_data_unit)) => Ok(Some(ReceivedServiceDataUnit::MultiplexerAccessPointAccessServiceDataUnit { index, transfer_frame_data_field_indication, reassembled_service_data_unit })),
                    Ok(None) => Ok(None),
                    Err(multiplexer_access_point_access_service_data_unit_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError(multiplexer_access_point_access_service_data_unit_extraction_function_error)),
                }
            },
            ServiceAccessPoint::MultiplexerAccessPointOctetStreamExtractionFunction => {
                let multiplexer_access_point_octet_stream_extraction_function = match self.receiving_end.multiplexer_access_point_octet_stream_extraction_functions.iter().find(|multiplexer_access_point_octet_stream_extraction_function| multiplexer_access_point_octet_stream_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_octet_stream_extraction_function) => multiplexer_access_point_octet_stream_extraction_function,
                    None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
                };

                match multiplexer_access_point_octet_stream_extraction_function.extract(transfer_frame_data_field_indication.transfer_frame_data_field) {
                    Ok(octet_stream_data) => Ok(Some(ReceivedServiceDataUnit::Indication(Indication::OctetStreamIndication(OctetStreamIndication { octet_stream_data, global_multiplexer_access_point_identifier, octet_stream_data_loss_flag: Some(transfer_frame_data_field_indication.loss_flag), verification_status_code: transfer_frame_data_field_indication.verification_status_code })))),
                    Err(multiplexer_access_point_octet_stream_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointOctetStreamExtractionFunctionError(multiplexer_access_point_octet_stream_extraction_function_error)),
                }
            },
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    fn multiplexer_access_point_packet_extraction(&mut self, index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, mut packet_extraction_progress: PacketExtractionProgress<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let extracted_packet = match self.receiving_end.multiplexer_access_point_packet_extraction_functions[index].next_packet(&mut packet_extraction_progress) {
            Some(extracted_packet) => extracted_packet,
            None => return Ok(None),
        };

        self.procedure = PendingProcedure::MultiplexerAccessPointPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress };

        match extracted_packet {
            Ok(extracted_packet) => Ok(Some(ReceivedServiceDataUnit::MultiplexerAccessPointPacket { index, transfer_frame_data_field_indication, extracted_packet })),
            Err(multiplexer_access_point_packet_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    fn virtual_channel_packet_extraction(&mut self, index: usize, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'e>, mut packet_extraction_progress: PacketExtractionProgress<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let extracted_packet = match self.receiving_end.virtual_channel_packet_extraction_functions[index].next_packet(&mut packet_extraction_progress) {
            Some(extracted_packet) => extracted_packet,
            None => return Ok(None),
        };

        self.procedure = PendingProcedure::VirtualChannelPacketExtraction { index, transfer_frame_data_field_indication, packet_extraction_progress };

        match extracted_packet {
            Ok(extracted_packet) => Ok(Some(ReceivedServiceDataUnit::VirtualChannelPacket { index, transfer_frame_data_field_indication, extracted_packet })),
            Err(virtual_channel_packet_extraction_function_error) => Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    fn uslp_transfer_frame(&self, transfer_frame: &[u8]) -> Result<(), ProviderError<Security>> {
        let physical_channel = self.receiving_end.all_frames_reception_function.physical_channel();

        match UslpTransferFrame::new(transfer_frame, physical_channel.insert_zone_length(), physical_channel.presence_of_frame_error_control) {
            Ok(_) => Ok(()),
            Err(uslp_transfer_frame_error) => Err(ReceivingEndError::UslpTransferFrameError(uslp_transfer_frame_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::AccessServiceDataUnitExtraction;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::test::frame_acceptance_and_reporting_mechanism;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::OTHER_SPACECRAFT_IDENTIFIER;
    use crate::service::test::Recorder;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::master_channels;
    use crate::service::test::receive;
    use crate::service::test::transfer;
    use crate::service::test::virtual_channels;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn polls_indications_in_order() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        for _ in 0..2 {
            assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        }

        let mut receiving_end_indications = receiving_end.receive(channel_coding.received());

        for _ in 0..2 {
            match receiving_end_indications.poll() {
                Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
                    assert_eq!(virtual_channel_packet_indication.packet, &packet);
                    assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2));
                    assert_eq!(virtual_channel_packet_indication.service_type, Some(ServiceType::Expedited));
                },
                _ => panic!("missing VCP.indication"),
            }
        }

        assert!(matches!(receiving_end_indications.poll(), Ok(None)));
    }

    #[test]
    fn rejects_unmanaged_packet_extraction_functions() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));

        receiving_end.virtual_channel_packet_extraction_functions = &mut [];

        assert_eq!(receive(&mut receiving_end.receive(channel_coding.received()), &mut Recorder::new()), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn reports_frame_acceptance_and_reporting_mechanism() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let mut recorder = Recorder::new();
        let mut corrupted = [0u8; 12];

        receiving_end.frame_loss_signal();
        receiving_end.buffer_release_signal(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3));

        assert!(receiving_end.report(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)).is_some());
        assert_eq!(receiving_end.report(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)), None);
        assert_eq!(receive(&mut receiving_end.receive(&mut corrupted), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 0);
        assert_eq!(transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder), Ok(()));
    }

    fn violates_service_restriction(virtual_channel_identifier: u8, master_channel_frame_service: Option<MasterChannelIdentifier>) -> bool {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, TRANSFER_FRAME_LENGTH, false);
        let master_channels = master_channels();
        let virtual_channels = virtual_channels();
        let master_channel = master_channels[0];
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier))];
        let mut master_channel_frame_service_access_points = master_channel_frame_service.map(MasterChannelFrameServiceAccessPoint::new);
        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_demultiplexing_functions = [expect(VirtualChannelDemultiplexingFunction::new(physical_channel, master_channel, &mut virtual_channel_frame_service_access_points))];
        let mut virtual_channel_reception_functions = [expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channels[2], Some(frame_acceptance_and_reporting_mechanism(3)), NoSpaceDataLinkSecurity))];
        let mut virtual_channel_packet_extraction_functions: [VirtualChannelPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut virtual_channel_access_service_data_unit_extractions: [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'_>); 0] = [];
        let mut multiplexer_access_point_packet_extraction_functions: [MultiplexerAccessPointPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_extraction_functions: [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'_>; 0] = [];

        let receiving_end = ReceivingEnd::new(
            expect(AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels)),
            Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &master_channels, master_channel_frame_service_access_points.as_mut_slice()))),
            &mut master_channel_reception_functions,
            &mut virtual_channel_demultiplexing_functions,
            &mut virtual_channel_reception_functions,
            &mut virtual_channel_packet_extraction_functions,
            &mut virtual_channel_access_service_data_unit_extractions,
            &[],
            &mut multiplexer_access_point_packet_extraction_functions,
            &mut multiplexer_access_point_access_service_data_unit_extraction_functions,
            &[],
        );

        matches!(receiving_end, Err(ReceivingEndError::ViolatedServiceRestriction))
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        assert!(!violates_service_restriction(0, None));
        assert!(violates_service_restriction(3, None));
        assert!(violates_service_restriction(0, Some(master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER))));
    }
}
