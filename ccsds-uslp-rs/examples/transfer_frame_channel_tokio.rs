//! Transfers Space Packets with the sequence-controlled service (COP-1) through the `ccsds-uslp-rs` async wrappers over `ccsds-io-rs` tokio channels on a tokio current-thread runtime, returning each CLCW report of FARM-1 to FOP-1 through the inputs of `run`.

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
use ccsds_cop1_rs::service::ControlCommand;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::directive_notification::NotificationType as DirectiveNotificationType;
use ccsds_cop1_rs::service::directive_request::DirectiveType;
use ccsds_cop1_rs::service::transfer_notification::NotificationType as TransferNotificationType;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::tokio::channel::ChannelDeliver;
use ccsds_io_rs::tokio::channel::ChannelReceive;
use ccsds_uslp_rs::function::NoSpaceDataLinkSecurity;
use ccsds_uslp_rs::function::NoSpaceDataLinkSecurityError;
use ccsds_uslp_rs::function::SpacePacketAndEncapsulationPacket;
use ccsds_uslp_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_uslp_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_uslp_rs::function::managed_parameters::CommunicationsOperationProcedureInEffect;
use ccsds_uslp_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::TransferFrameType;
use ccsds_uslp_rs::function::managed_parameters::VirtualChannelDataFieldContent;
use ccsds_uslp_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_uslp_rs::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use ccsds_uslp_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_uslp_rs::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use ccsds_uslp_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_uslp_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_uslp_rs::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use ccsds_uslp_rs::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use ccsds_uslp_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_uslp_rs::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use ccsds_uslp_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_uslp_rs::service::MasterChannelIdentifier;
use ccsds_uslp_rs::service::ServiceType;
use ccsds_uslp_rs::service::UslpSpaceDataLinkProtocolParameters;
use ccsds_uslp_rs::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
use ccsds_uslp_rs::service::receiving_end::AsyncReceivingEndError;
use ccsds_uslp_rs::service::receiving_end::Indication;
use ccsds_uslp_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_uslp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_uslp_rs::service::sending_end::AsyncSendingEndError;
use ccsds_uslp_rs::service::sending_end::SendingEndError;
use ccsds_uslp_rs::service::sending_end::SendingEndInput;
use ccsds_uslp_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_uslp_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_uslp_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use tokio::sync::mpsc::Receiver;
use tokio::sync::mpsc::Sender;

const TRANSFER_FRAME_VERSION_NUMBER: u8 = 0b1100;
const SPACECRAFT_IDENTIFIER: u16 = 0x1234;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 2;
const TRANSFER_FRAME_LENGTH: usize = 64;
const SENT_QUEUE_LENGTH: usize = 4;
const CHANNEL_CAPACITY: usize = 4;
const DIRECTIVE_IDENTIFIER: u32 = 1;
const SPACE_PACKETS: [[u8; 8]; 3] = [[0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD], [0x00, 0x02, 0xC0, 0x01, 0x00, 0x01, 0xBE, 0xEF], [0x00, 0x02, 0xC0, 0x02, 0x00, 0x01, 0xCA, 0xFE]];

// Managed parameters: variable-length Transfer Frames of up to 64 octets on spacecraft 0x1234, whose Virtual Channel 2 carries Space Packets under COP-1.
const PHYSICAL_CHANNEL: PhysicalChannelManagedParameters<'static> = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    physical_channel_transfer_frame_type: TransferFrameType::VariableLength,
    transfer_frame_length: TRANSFER_FRAME_LENGTH,
    transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER,
    presence_of_insert_zone: false,
    insert_zone_length: 0,
    presence_of_frame_error_control: true,
    maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
    maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer: 1,
    only_idle_data_unified_space_data_link_protocol_identifier: 31,
    control_commands_unified_space_data_link_protocol_identifier: 1,
};

const MASTER_CHANNEL: MasterChannelManagedParameters<'static> = MasterChannelManagedParameters {
    master_channel_transfer_frame_type: TransferFrameType::VariableLength,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    source_or_destination_identifier: SourceOrDestinationIdentifier::Source,
    valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
    inclusion_of_operational_control_field_required: false,
};

const VIRTUAL_CHANNEL: VirtualChannelManagedParameters<'static> = VirtualChannelManagedParameters {
    virtual_channel_transfer_frame_type: TransferFrameType::VariableLength,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
    virtual_channel_count_length_for_sequence_control_quality_of_service: 1,
    virtual_channel_count_length_for_expedited_quality_of_service: 1,
    communications_operation_procedure_in_effect: CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1,
    truncated_transfer_frame_length: None,
    data_field_content: VirtualChannelDataFieldContent::Packets {
        packet_transfer: PacketTransferManagedParameters {
            valid_packet_version_numbers: &[0],
            maximum_packet_length: 48,
            incomplete_packets_required: false,
        },
        unified_space_data_link_protocol_identifier: 0,
    },
    inclusion_of_operational_control_field_allowed: false,
    inclusion_of_operational_control_field_required: false,
    repetitions_for_sequence_controlled_service: 1,
    repetitions_for_control_commands: 1,
    space_data_link_security: None,
};

const FRAME_OPERATION_PROCEDURE: FrameOperationProcedureManagedParameters = FrameOperationProcedureManagedParameters { timer_initial_value: 1_000, transmission_limit: 3, fop_sliding_window_width: SENT_QUEUE_LENGTH as u8, timeout_type: TimeoutType::Alert };

const FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM: FrameAcceptanceAndReportingMechanismManagedParameters = FrameAcceptanceAndReportingMechanismManagedParameters {
    type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
    farm_sliding_window_width: 20,
    farm_positive_window_width: 10,
    farm_negative_window_width: 10,
    communications_link_control_word_reporting_period: 1_000,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

// The Directive Initiate AD Service without CLCW check exchanges no Control Command.
impl UslpSpaceDataLinkProtocolParameters for Parameters {
    type ServiceDataUnitIdentifier = u32;
    type DirectiveIdentifier = u32;

    fn encode_control_command(_control_command: ControlCommand, _buffer: &mut [u8]) -> Option<usize> {
        None
    }

    fn decode_control_command(_buffer: &[u8]) -> Option<ControlCommand> {
        None
    }
}

// The timer of FOP-1. The channels lose no Transfer Frame, so the example never reports an expiration.
struct NoTimer;

impl Timer for NoTimer {
    fn start(&mut self, _timer_initial_value: u32) {}

    fn cancel(&mut self) {}
}

/// An input to the sending end, owned while it waits in the input channel.
enum Input {
    VirtualChannelPacketRequest { packet: Vec<u8>, service_data_unit_identifier: u32 },
    DirectiveRequest(DirectiveRequest<Parameters>),
    CommunicationsLinkControlWordReport(CommunicationsLinkControlWordReport),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputsError {
    BufferTooShort,
    Closed,
}

/// Receives each `Input` from a tokio channel, copying its octets into the input buffer of `run`.
struct Inputs {
    receiver: Receiver<Input>,
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl ErrorType for Inputs {
    type Error = InputsError;
}

impl Receive for Inputs {
    type Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let input = match self.receiver.recv().await {
            Some(input) => input,
            None => return Err(InputsError::Closed),
        };

        match input {
            Input::VirtualChannelPacketRequest { packet, service_data_unit_identifier } => {
                let destination = match buffer.get_mut(..packet.len()) {
                    Some(destination) => destination,
                    None => return Err(InputsError::BufferTooShort),
                };

                destination.copy_from_slice(&packet);

                Ok(SendingEndInput::VirtualChannelPacketRequest(VirtualChannelPacketRequest::new(destination, self.global_virtual_channel_identifier, 0, service_data_unit_identifier, ServiceType::SequenceControlled)))
            },
            Input::DirectiveRequest(directive_request) => Ok(SendingEndInput::DirectiveRequest(directive_request)),
            Input::CommunicationsLinkControlWordReport(communications_link_control_word_report) => Ok(SendingEndInput::CommunicationsLinkControlWordReport { global_virtual_channel_identifier: self.global_virtual_channel_identifier, communications_link_control_word_report }),
        }
    }
}

/// The COP Management user, forwarding each notification to the task issuing the requests.
struct Management {
    sender: Sender<CommunicationsOperationProcedureNotification<Parameters>>,
}

impl ErrorType for Management {
    type Error = &'static str;
}

impl Deliver<CommunicationsOperationProcedureNotification<Parameters>> for Management {
    async fn deliver(&mut self, communications_operation_procedure_notification: CommunicationsOperationProcedureNotification<Parameters>) -> Result<(), Self::Error> {
        match communications_operation_procedure_notification {
            CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(directive_notify_indication) => println!("transfer_frame_channel_tokio: DirectiveNotify.indication {}, {:?}", directive_notify_indication.directive_identifier, directive_notify_indication.notification_type),
            CommunicationsOperationProcedureNotification::AsyncNotifyIndication(async_notify_indication) => println!("transfer_frame_channel_tokio: AsyncNotify.indication {:?}", async_notify_indication.notification_type),
            CommunicationsOperationProcedureNotification::TransferFrameDataFieldNotifyIndication(transfer_frame_data_field_notify_indication) => println!("transfer_frame_channel_tokio: Transfer Notification {:?}, {:?}", transfer_frame_data_field_notify_indication.service_data_unit_identifier, transfer_frame_data_field_notify_indication.notification_type),
        }

        if self.sender.send(communications_operation_procedure_notification).await.is_err() {
            return Err("management closed");
        }

        Ok(())
    }
}

// `AsyncSendingEnd::run` delivers an error of its provider here, and ends when the user rejects it.
impl Deliver<SendingEndError<NoSpaceDataLinkSecurityError>> for Management {
    async fn deliver(&mut self, sending_end_error: SendingEndError<NoSpaceDataLinkSecurityError>) -> Result<(), Self::Error> {
        println!("transfer_frame_channel_tokio: {sending_end_error:?}");

        Err("unexpected sending end error")
    }
}

/// The user of the Virtual Channel Packet Service, checking each VCP.indication.
struct PacketUser {
    packets: usize,
}

impl ErrorType for PacketUser {
    type Error = &'static str;
}

impl<'a> Deliver<Indication<'a>> for PacketUser {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        match indication {
            Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication) => {
                println!("transfer_frame_channel_tokio: VCP.indication {:02X?}", virtual_channel_packet_indication.packet);

                match SPACE_PACKETS.get(self.packets) {
                    Some(space_packet) if virtual_channel_packet_indication.packet == space_packet => {
                        self.packets += 1;

                        Ok(())
                    },
                    _ => Err("unexpected packet"),
                }
            },
            _ => Err("unexpected indication"),
        }
    }
}

fn global_virtual_channel_identifier() -> Result<GlobalVirtualChannelIdentifier, &'static str> {
    let master_channel_identifier = match MasterChannelIdentifier::new(TRANSFER_FRAME_VERSION_NUMBER, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => Ok(global_virtual_channel_identifier),
        Err(_) => Err("invalid global virtual channel identifier"),
    }
}

async fn send(inputs: Receiver<Input>, frame_sender: Sender<Vec<u8>>, notification_sender: Sender<CommunicationsOperationProcedureNotification<Parameters>>) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    // FOP-1 holds the Transfer Frames awaiting acknowledgment in its Sent Queue.
    let mut wait_queue_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut sent_queue_buffers = [[0u8; TRANSFER_FRAME_LENGTH]; SENT_QUEUE_LENGTH];
    let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|sent_queue_buffer| SentQueueEntry::new(sent_queue_buffer));

    let frame_operation_procedure = match FrameOperationProcedure::new(global_virtual_channel_identifier, FRAME_OPERATION_PROCEDURE, NoTimer, WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
        Ok(frame_operation_procedure) => frame_operation_procedure,
        Err(_) => return Err("invalid frame operation procedure"),
    };

    let mut virtual_channel_packet_processing_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut virtual_channel_generation_buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];
    let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut transfer_frame_data_field_buffer = [0u8; TRANSFER_FRAME_LENGTH];

    let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(&PHYSICAL_CHANNEL, &MASTER_CHANNEL, &VIRTUAL_CHANNEL, false, &mut virtual_channel_packet_processing_buffer) {
        Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
        Err(_) => return Err("invalid virtual channel packet processing function"),
    };

    let virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, Some(frame_operation_procedure), NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL) {
        Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(PHYSICAL_CHANNEL, &mut all_frames_generation_buffer) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    let mut virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
    let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
    let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];

    let sending_end = match SendingEnd::new(&mut [], &mut [], &mut [], &[], &mut virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, &mut [], None, all_frames_generation_function, &mut transfer_frame_data_field_buffer, &[], &[]) {
        Ok(sending_end) => sending_end,
        Err(_) => return Err("invalid sending end"),
    };

    let channel_coding = ChannelDeliver::new(frame_sender);
    let management = Management { sender: notification_sender };
    let mut async_sending_end = AsyncSendingEnd::new(sending_end, channel_coding, management);
    let mut inputs = Inputs { receiver: inputs, global_virtual_channel_identifier };
    let mut input_buffer = [0u8; TRANSFER_FRAME_LENGTH];

    // `run` returns once every input sender is dropped.
    match async_sending_end.run(&mut inputs, &mut input_buffer).await {
        AsyncSendingEndError::InputError(InputsError::Closed) => Ok(()),
        _ => Err("run failed"),
    }
}

async fn receive(frame_receiver: Receiver<Vec<u8>>, report_sender: Sender<Input>) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    let master_channels = [MASTER_CHANNEL];
    let virtual_channels = [VIRTUAL_CHANNEL];

    let frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::new(global_virtual_channel_identifier, FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM) {
        Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
        Err(_) => return Err("invalid frame acceptance and reporting mechanism"),
    };

    let mut virtual_channel_packet_extraction_buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];

    let all_frames_reception_function = match AllFramesReceptionFunction::new(PHYSICAL_CHANNEL, &master_channels, &virtual_channels) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let master_channel_reception_function = match MasterChannelReceptionFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL) {
        Ok(master_channel_reception_function) => master_channel_reception_function,
        Err(_) => return Err("invalid master channel reception function"),
    };

    let virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, &mut []) {
        Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
        Err(_) => return Err("invalid virtual channel demultiplexing function"),
    };

    let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, Some(frame_acceptance_and_reporting_mechanism), NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(&PHYSICAL_CHANNEL, &MASTER_CHANNEL, &VIRTUAL_CHANNEL, SpacePacketAndEncapsulationPacket, &mut virtual_channel_packet_extraction_buffer) {
        Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
        Err(_) => return Err("invalid virtual channel packet extraction function"),
    };

    let mut master_channel_reception_functions = [master_channel_reception_function];
    let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
    let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
    let mut virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];

    let receiving_end = match ReceivingEnd::<Parameters, _, _>::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut virtual_channel_packet_extraction_functions, &mut [], &[], &mut [], &mut [], &[]) {
        Ok(receiving_end) => receiving_end,
        Err(_) => return Err("invalid receiving end"),
    };

    let channel_decoding = ChannelReceive::new(frame_receiver);
    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, channel_decoding, PacketUser { packets: 0 });
    let mut buffer = [0u8; TRANSFER_FRAME_LENGTH];

    while async_receiving_end.user().packets < SPACE_PACKETS.len() {
        match async_receiving_end.receive(&mut buffer).await {
            Ok(()) => (),
            Err(AsyncReceivingEndError::UserError(user_error)) => return Err(user_error),
            Err(_) => return Err("receive failed"),
        }

        // The CLCW report of FARM-1 returns to FOP-1 at the sending end.
        let communications_link_control_word_report = match async_receiving_end.receiving_end().report(&global_virtual_channel_identifier) {
            Some(communications_link_control_word_report) => communications_link_control_word_report,
            None => return Err("missing report"),
        };

        println!("transfer_frame_channel_tokio: {communications_link_control_word_report:?}");

        if report_sender.send(Input::CommunicationsLinkControlWordReport(communications_link_control_word_report)).await.is_err() {
            return Err("inputs closed");
        }
    }

    Ok(())
}

async fn manage(input_sender: Sender<Input>, mut notification_receiver: Receiver<CommunicationsOperationProcedureNotification<Parameters>>) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    // Directive.request: Initiate AD Service without CLCW check.
    let directive_request = DirectiveRequest::new(global_virtual_channel_identifier, DIRECTIVE_IDENTIFIER, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);

    if input_sender.send(Input::DirectiveRequest(directive_request)).await.is_err() {
        return Err("inputs closed");
    }

    loop {
        match notification_receiver.recv().await {
            Some(CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(directive_notify_indication)) if directive_notify_indication.notification_type == DirectiveNotificationType::PositiveConfirmResponseToDirective => break,
            Some(CommunicationsOperationProcedureNotification::AsyncNotifyIndication(_)) => return Err("unexpected asynchronous notification"),
            Some(_) => (),
            None => return Err("notifications closed"),
        }
    }

    // VCP.request with the sequence-controlled service, each awaiting its positive confirm before the next.
    for (index, space_packet) in SPACE_PACKETS.iter().enumerate() {
        let service_data_unit_identifier = match u32::try_from(index) {
            Ok(service_data_unit_identifier) => service_data_unit_identifier,
            Err(_) => return Err("invalid service data unit identifier"),
        };

        if input_sender.send(Input::VirtualChannelPacketRequest { packet: space_packet.to_vec(), service_data_unit_identifier }).await.is_err() {
            return Err("inputs closed");
        }

        loop {
            match notification_receiver.recv().await {
                Some(CommunicationsOperationProcedureNotification::TransferFrameDataFieldNotifyIndication(transfer_frame_data_field_notify_indication)) if transfer_frame_data_field_notify_indication.service_data_unit_identifier == Some(service_data_unit_identifier) => match transfer_frame_data_field_notify_indication.notification_type {
                    TransferNotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit => break,
                    TransferNotificationType::AcceptResponseToRequestToTransferFrameDataUnit => (),
                    _ => return Err("transfer frame data field not confirmed"),
                },
                Some(CommunicationsOperationProcedureNotification::AsyncNotifyIndication(_)) => return Err("unexpected asynchronous notification"),
                Some(_) => (),
                None => return Err("notifications closed"),
            }
        }
    }

    // Dropping the input sender ends `run` once the receiving end has dropped its own.
    drop(input_sender);

    while notification_receiver.recv().await.is_some() {}

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (frame_sender, frame_receiver) = tokio::sync::mpsc::channel(CHANNEL_CAPACITY);
    let (input_sender, input_receiver) = tokio::sync::mpsc::channel(CHANNEL_CAPACITY);
    let (notification_sender, notification_receiver) = tokio::sync::mpsc::channel(CHANNEL_CAPACITY);
    let report_sender = input_sender.clone();

    let passed = match tokio::join!(send(input_receiver, frame_sender, notification_sender), receive(frame_receiver, report_sender), manage(input_sender, notification_receiver)) {
        (Ok(()), Ok(()), Ok(())) => true,
        (send_result, receive_result, manage_result) => {
            println!("transfer_frame_channel_tokio: FAILED: send {send_result:?}, receive {receive_result:?}, manage {manage_result:?}");

            false
        },
    };

    if passed {
        println!("transfer_frame_channel_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
