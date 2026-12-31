//! Transfers Space Packets with the Sequence-Controlled Service through the `ccsds-tc-rs` async wrappers over `ccsds-io-rs` embassy-sync channels on `embassy-executor` (`platform-std`), returning each CLCW reported by FARM-1 to FOP-1 over a second channel.

use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueue;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry;
use ccsds_cop1_rs::function::frame_operation_procedure::wait_queue::WaitQueue;
use ccsds_cop1_rs::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::FrameOperationProcedureManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::TimeoutType;
use ccsds_cop1_rs::function::managed_parameters::TypeAdFrameRetransmission;
use ccsds_cop1_rs::service::directive_request::DirectiveType;
use ccsds_cop1_rs::service::transfer_notification::NotificationType;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::embassy::channel::ChannelDeliver;
use ccsds_io_rs::embassy::channel::ChannelReceive;
use ccsds_io_rs::embassy::channel::ChannelReceiveError;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_tc_rs::function::NoSpaceDataLinkSecurity;
use ccsds_tc_rs::function::NoSpaceDataLinkSecurityError;
use ccsds_tc_rs::function::PacketLengthField;
use ccsds_tc_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_tc_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_tc_rs::function::managed_parameters::Blocking;
use ccsds_tc_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PresenceOfSegmentHeader;
use ccsds_tc_rs::function::managed_parameters::VirtualChannelDataFieldContent;
use ccsds_tc_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_tc_rs::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use ccsds_tc_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_tc_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use ccsds_tc_rs::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use ccsds_tc_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_tc_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_tc_rs::service::MasterChannelIdentifier;
use ccsds_tc_rs::service::ServiceType;
use ccsds_tc_rs::service::TcSpaceDataLinkProtocolParameters;
use ccsds_tc_rs::service::communications_operation_procedure_management_service::TcCommunicationsOperationProcedureParameters;
use ccsds_tc_rs::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use ccsds_tc_rs::service::receiving_end::Indication;
use ccsds_tc_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_tc_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_tc_rs::service::sending_end::AsyncSendingEndError;
use ccsds_tc_rs::service::sending_end::SendingEndError;
use ccsds_tc_rs::service::sending_end::SendingEndInput;
use ccsds_tc_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_tc_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_tc_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::channel::Channel;

const MAXIMUM_TRANSFER_FRAME_LENGTH: usize = 64;
const COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH: usize = 4;
const CHANNEL_DEPTH: usize = 2;
const SPACECRAFT_IDENTIFIER: u16 = 0x2A;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 2;
const DIRECTIVE_IDENTIFIER: u32 = 1;
const SPACE_PACKETS: [&[u8]; 3] = [&[0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB], &[0x00, 0x02, 0xC0, 0x01, 0x00, 0x02, 0xCC, 0xDD, 0xEE], &[0x00, 0x02, 0xC0, 0x02, 0x00, 0x00, 0xFF]];

// Managed parameters: Virtual Channel 2 of spacecraft 0x2A carries Space Packets without a Segment Header.
const PHYSICAL_CHANNEL: PhysicalChannelManagedParameters = PhysicalChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    transfer_frame_version_number: 0,
    valid_spacecraft_identifiers: &[SPACECRAFT_IDENTIFIER],
    presence_of_frame_error_control: true,
    maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
    maximum_length_of_data_unit_given_to_the_coding_sublayer: MAXIMUM_TRANSFER_FRAME_LENGTH,
    maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer: 1,
};

const MASTER_CHANNEL: MasterChannelManagedParameters = MasterChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
};

const VIRTUAL_CHANNEL: VirtualChannelManagedParameters = VirtualChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
    presence_of_segment_header: PresenceOfSegmentHeader::Absent {
        data_field_content: VirtualChannelDataFieldContent::Packets {
            blocking: Blocking::Permitted,
            packet_transfer: PacketTransferManagedParameters {
                valid_packet_version_numbers: &[0],
                maximum_packet_length: 48,
                incomplete_packets_required: false,
            },
        },
        space_data_link_security: None,
    },
    repetitions_for_type_a_service: 1,
    repetitions_for_control_commands: 1,
};

const FRAME_OPERATION_PROCEDURE: FrameOperationProcedureManagedParameters = FrameOperationProcedureManagedParameters {
    timer_initial_value: 100,
    transmission_limit: 3,
    fop_sliding_window_width: 2,
    timeout_type: TimeoutType::Alert,
};

const FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM: FrameAcceptanceAndReportingMechanismManagedParameters = FrameAcceptanceAndReportingMechanismManagedParameters {
    type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
    farm_sliding_window_width: 20,
    farm_positive_window_width: 10,
    farm_negative_window_width: 10,
    communications_link_control_word_reporting_period: 1_000_000,
};

type TransferFrameChannel = Channel<NoopRawMutex, heapless::Vec<u8, MAXIMUM_TRANSFER_FRAME_LENGTH>, CHANNEL_DEPTH>;
type CommunicationsLinkControlWordChannel = Channel<NoopRawMutex, heapless::Vec<u8, COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH>, CHANNEL_DEPTH>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

impl TcSpaceDataLinkProtocolParameters for Parameters {
    type ServiceDataUnitIdentifier = u32;
    type DirectiveIdentifier = u32;
}

// No timer expires before each Transfer Frame is acknowledged, so no `SendingEndInput::TimerExpired` is input.
struct TransmissionTimer {
    remaining: Option<u32>,
}

impl Timer for TransmissionTimer {
    fn start(&mut self, timer_initial_value: u32) {
        self.remaining = Some(timer_initial_value);
    }

    fn cancel(&mut self) {
        self.remaining = None;
    }
}

// The caller supplies the Packet Version Number and length of each Packet format that it uses.
struct SpacePacketLengthField;

impl PacketLengthField for SpacePacketLengthField {
    fn packet_version_number(&self, packet: &[u8]) -> Option<u8> {
        packet.first().map(|octet| octet >> 5)
    }

    fn packet_length(&self, _packet_version_number: u8, packet: &[u8]) -> Option<usize> {
        match (packet.get(4), packet.get(5)) {
            (Some(high), Some(low)) => Some(usize::from(u16::from_be_bytes([*high, *low])) + 7),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SendingEndInputsError {
    ChannelReceiveError(ChannelReceiveError),
    Completed,
}

/// Inputs a Directive.request, then each VCP.request followed by the CLCW that FARM-1 reports for it, then completes.
struct SendingEndInputs<'c> {
    communications_link_control_word_receive: ChannelReceive<'c, NoopRawMutex, heapless::Vec<u8, COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH>, CHANNEL_DEPTH>,
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    master_channel_identifier: MasterChannelIdentifier,
    inputs: usize,
}

impl ErrorType for SendingEndInputs<'_> {
    type Error = SendingEndInputsError;
}

impl Receive for SendingEndInputs<'_> {
    type Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let input = self.inputs;

        self.inputs += 1;

        if input == 0 {
            return Ok(SendingEndInput::DirectiveRequest(DirectiveRequest::new(self.global_virtual_channel_identifier, DIRECTIVE_IDENTIFIER, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck)));
        }

        let index = (input - 1) / 2;

        let space_packet = match SPACE_PACKETS.get(index) {
            Some(space_packet) => *space_packet,
            None => return Err(SendingEndInputsError::Completed),
        };

        if input % 2 == 1 {
            // The Service Data Unit Identifier of each VCP.request is its index.
            let service_data_unit_identifier = index as u32;

            return Ok(SendingEndInput::VirtualChannelPacketRequest(VirtualChannelPacketRequest::new(space_packet, self.global_virtual_channel_identifier, 0, service_data_unit_identifier, ServiceType::SequenceControlled)));
        }

        match self.communications_link_control_word_receive.receive(buffer).await {
            Ok(communications_link_control_word) => Ok(SendingEndInput::CommunicationsLinkControlWordArrived { master_channel_identifier: self.master_channel_identifier, communications_link_control_word }),
            Err(channel_receive_error) => Err(SendingEndInputsError::ChannelReceiveError(channel_receive_error)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnexpectedNotification;

/// The COP Management user, counting the positive confirm response to each VCP.request.
struct CommunicationsOperationProcedureManagement {
    positive_confirms: usize,
}

impl ErrorType for CommunicationsOperationProcedureManagement {
    type Error = UnexpectedNotification;
}

impl Deliver<CommunicationsOperationProcedureNotification<Parameters>> for CommunicationsOperationProcedureManagement {
    async fn deliver(&mut self, communications_operation_procedure_notification: CommunicationsOperationProcedureNotification<Parameters>) -> Result<(), Self::Error> {
        match communications_operation_procedure_notification {
            CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(directive_notify_indication) => {
                println!("transfer_frame_channel_embassy: Directive-Notify.indication {}, {:?}", directive_notify_indication.directive_identifier, directive_notify_indication.notification_type);
            },
            CommunicationsOperationProcedureNotification::AsyncNotifyIndication(async_notify_indication) => {
                println!("transfer_frame_channel_embassy: Async-Notify.indication {:?}", async_notify_indication.notification_type);

                return Err(UnexpectedNotification);
            },
            CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(frame_data_unit_notify_indication) => {
                println!("transfer_frame_channel_embassy: VCP-Notify.indication {:?}, {:?}", frame_data_unit_notify_indication.service_data_unit_identifier, frame_data_unit_notify_indication.notification_type);

                match frame_data_unit_notify_indication.notification_type {
                    NotificationType::AcceptResponseToRequestToTransferFrameDataUnit => (),
                    NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit => self.positive_confirms += 1,
                    _ => return Err(UnexpectedNotification),
                }
            },
        }

        Ok(())
    }
}

// `AsyncSendingEnd::run` delivers an error of its provider here, and ends when the user rejects it.
impl Deliver<SendingEndError<NoSpaceDataLinkSecurityError>> for CommunicationsOperationProcedureManagement {
    async fn deliver(&mut self, sending_end_error: SendingEndError<NoSpaceDataLinkSecurityError>) -> Result<(), Self::Error> {
        println!("transfer_frame_channel_embassy: {sending_end_error:?}");

        Err(UnexpectedNotification)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnexpectedIndication;

/// The VCP user, checking each VCP.indication against the Space Packets sent.
struct VirtualChannelPacketUser {
    packets: usize,
}

impl ErrorType for VirtualChannelPacketUser {
    type Error = UnexpectedIndication;
}

impl<'a> Deliver<Indication<'a>> for VirtualChannelPacketUser {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        let virtual_channel_packet_indication = match indication {
            Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication) => virtual_channel_packet_indication,
            _ => return Err(UnexpectedIndication),
        };

        println!("transfer_frame_channel_embassy: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.service_type);

        if SPACE_PACKETS.get(self.packets) != Some(&virtual_channel_packet_indication.packet) {
            return Err(UnexpectedIndication);
        }

        self.packets += 1;

        Ok(())
    }
}

fn global_virtual_channel_identifier() -> Result<GlobalVirtualChannelIdentifier, &'static str> {
    let master_channel_identifier = match MasterChannelIdentifier::new(0, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => Ok(global_virtual_channel_identifier),
        Err(_) => Err("invalid global virtual channel identifier"),
    }
}

async fn send(transfer_frame_channel: &TransferFrameChannel, communications_link_control_word_channel: &CommunicationsLinkControlWordChannel) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    // FOP-1 holds the Frame Data Units that wait for transmission or acknowledgement. The Virtual Channel Generation Function buffer holds two Transfer Frames.
    let mut wait_queue_buffer = [0u8; MAXIMUM_TRANSFER_FRAME_LENGTH];
    let mut sent_queue_buffers = [[0u8; MAXIMUM_TRANSFER_FRAME_LENGTH]; 2];
    let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));
    let mut virtual_channel_generation_buffer = [0u8; 2 * MAXIMUM_TRANSFER_FRAME_LENGTH];

    let frame_operation_procedure = match FrameOperationProcedure::new(global_virtual_channel_identifier, FRAME_OPERATION_PROCEDURE, TransmissionTimer { remaining: None }, WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
        Ok(frame_operation_procedure) => frame_operation_procedure,
        Err(_) => return Err("invalid FOP-1"),
    };

    let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(VIRTUAL_CHANNEL) {
        Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
        Err(_) => return Err("invalid virtual channel packet processing function"),
    };

    let virtual_channel_generation_function = match VirtualChannelGenerationFunction::<Parameters, _, _>::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, &[], frame_operation_procedure, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(&PHYSICAL_CHANNEL, MASTER_CHANNEL) {
        Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    let virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
    let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
    let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];
    let sending_end = SendingEnd::new(&[], &[], &[], &virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, None, all_frames_generation_function);
    let channel_coding = ChannelDeliver::new(transfer_frame_channel);
    let mut async_sending_end = AsyncSendingEnd::new(sending_end, channel_coding, CommunicationsOperationProcedureManagement { positive_confirms: 0 });

    let mut sending_end_inputs = SendingEndInputs {
        communications_link_control_word_receive: ChannelReceive::new(communications_link_control_word_channel),
        global_virtual_channel_identifier,
        master_channel_identifier: global_virtual_channel_identifier.master_channel_identifier,
        inputs: 0,
    };

    let mut input_buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];
    let mut transfer_frame_buffer = [0u8; MAXIMUM_TRANSFER_FRAME_LENGTH];

    // `run` returns once the inputs complete.
    match async_sending_end.run(&mut sending_end_inputs, &mut input_buffer, &mut transfer_frame_buffer).await {
        AsyncSendingEndError::InputError(SendingEndInputsError::Completed) => (),
        AsyncSendingEndError::InputError(SendingEndInputsError::ChannelReceiveError(_)) => return Err("CLCW receive failed"),
        AsyncSendingEndError::SendingEndError(_) => return Err("sending end failed"),
        AsyncSendingEndError::LowerError(_) => return Err("channel coding failed"),
        AsyncSendingEndError::UserError(_) => return Err("unexpected notification"),
    }

    if async_sending_end.user().positive_confirms != SPACE_PACKETS.len() {
        return Err("unexpected number of positive confirm responses");
    }

    Ok(())
}

async fn receive(transfer_frame_channel: &TransferFrameChannel, communications_link_control_word_channel: &CommunicationsLinkControlWordChannel) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    let frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::<TcCommunicationsOperationProcedureParameters<Parameters>>::new(global_virtual_channel_identifier, FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM) {
        Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
        Err(_) => return Err("invalid FARM-1"),
    };

    let all_frames_reception_function = match AllFramesReceptionFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(PHYSICAL_CHANNEL, VIRTUAL_CHANNEL, &[], frame_acceptance_and_reporting_mechanism, NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(VIRTUAL_CHANNEL, SpacePacketLengthField) {
        Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
        Err(_) => return Err("invalid virtual channel packet extraction function"),
    };

    let virtual_channel_demultiplexing_functions = [VirtualChannelDemultiplexingFunction::new(MASTER_CHANNEL, &[])];
    let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
    let virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];
    let receiving_end = ReceivingEnd::new(all_frames_reception_function, MasterChannelDemultiplexingFunction::new(&[]), &virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &[], &mut [], &mut [], &virtual_channel_packet_extraction_functions);
    let channel_decoding = ChannelReceive::new(transfer_frame_channel);
    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, channel_decoding, VirtualChannelPacketUser { packets: 0 });
    let mut communications_link_control_word_deliver = ChannelDeliver::new(communications_link_control_word_channel);
    let mut buffer = [0u8; MAXIMUM_TRANSFER_FRAME_LENGTH];
    let mut communications_link_control_word = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

    for _ in SPACE_PACKETS {
        if async_receiving_end.receive(&mut buffer).await.is_err() {
            return Err("receive failed");
        }

        // FARM-1 reports its state in the CLCW, which the return link carries to FOP-1.
        if async_receiving_end.receiving_end().communications_link_control_word(&global_virtual_channel_identifier, 0, false, false, &mut communications_link_control_word).is_err() {
            return Err("invalid CLCW");
        }

        println!("transfer_frame_channel_embassy: CLCW {:02X?}", communications_link_control_word);

        if communications_link_control_word_deliver.deliver(&communications_link_control_word).await.is_err() {
            return Err("CLCW deliver failed");
        }
    }

    if async_receiving_end.user().packets != SPACE_PACKETS.len() {
        return Err("unexpected number of packets");
    }

    Ok(())
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let transfer_frame_channel = TransferFrameChannel::new();
    let communications_link_control_word_channel = CommunicationsLinkControlWordChannel::new();

    let passed = match join(send(&transfer_frame_channel, &communications_link_control_word_channel), receive(&transfer_frame_channel, &communications_link_control_word_channel)).await {
        (Ok(()), Ok(())) => true,
        (send_result, receive_result) => {
            println!("transfer_frame_channel_embassy: FAILED: send {send_result:?}, receive {receive_result:?}");

            false
        },
    };

    if passed {
        println!("transfer_frame_channel_embassy: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
