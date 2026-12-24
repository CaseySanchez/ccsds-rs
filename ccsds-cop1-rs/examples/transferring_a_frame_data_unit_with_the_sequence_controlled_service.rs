//! Transfers a Frame Data Unit with the Sequence-Controlled Service from FOP-1 to FARM-1 and confirms it through the CLCW reported by FARM-1.

use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
use ccsds_cop1_rs::function::frame_operation_procedure::Event;
use ccsds_cop1_rs::function::frame_operation_procedure::HigherProceduresNotification;
use ccsds_cop1_rs::function::frame_operation_procedure::LowerProceduresRequest;
use ccsds_cop1_rs::function::frame_operation_procedure::Output;
use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueue;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry;
use ccsds_cop1_rs::function::frame_operation_procedure::wait_queue::WaitQueue;
use ccsds_cop1_rs::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::FrameOperationProcedureManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::TimeoutType;
use ccsds_cop1_rs::function::managed_parameters::TypeAdFrameRetransmission;
use ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters;
use ccsds_cop1_rs::service::ServiceType;
use ccsds_cop1_rs::service::directive_request::DirectiveRequest;
use ccsds_cop1_rs::service::directive_request::DirectiveType;
use ccsds_cop1_rs::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
use ccsds_cop1_rs::service::response::Response;
use ccsds_cop1_rs::service::response::ResponseType;
use ccsds_cop1_rs::service::transfer_notification::NotificationType;
use ccsds_cop1_rs::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

const GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u32 = 1;
const FRAME_DATA_UNIT: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

impl CommunicationsOperationProcedureParameters for Parameters {
    type GlobalVirtualChannelIdentifier = u32;
    type RequestIdentifier = u8;
}

// The caller passes `Event::TimerExpired` to FOP-1 when the timer expires.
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

fn run() -> Result<(), &'static str> {
    // FOP-1 at the sending end, with caller-supplied Wait_Queue and Sent_Queue storage.
    let frame_operation_procedure_managed_parameters = FrameOperationProcedureManagedParameters {
        timer_initial_value: 100,
        transmission_limit: 3,
        fop_sliding_window_width: 2,
        timeout_type: TimeoutType::Alert,
    };

    let mut wait_queue_buffer = [0u8; 16];
    let mut sent_queue_buffers = [[0u8; 16]; 2];
    let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));

    let mut frame_operation_procedure = match FrameOperationProcedure::<Parameters, TransmissionTimer>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame_operation_procedure_managed_parameters, TransmissionTimer { remaining: None }, WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
        Ok(frame_operation_procedure) => frame_operation_procedure,
        Err(_) => return Err("invalid FOP-1"),
    };

    // FARM-1 at the receiving end.
    let frame_acceptance_and_reporting_mechanism_managed_parameters = FrameAcceptanceAndReportingMechanismManagedParameters {
        type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
        farm_sliding_window_width: 20,
        farm_positive_window_width: 10,
        farm_negative_window_width: 10,
        communications_link_control_word_reporting_period: 1_000_000,
    };

    let mut frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::<Parameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame_acceptance_and_reporting_mechanism_managed_parameters) {
        Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
        Err(_) => return Err("invalid FARM-1"),
    };

    // Initiate the AD Service, then request the transfer of a Frame Data Unit.
    let directive_request = DirectiveRequest::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);
    let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(2, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &FRAME_DATA_UNIT, ServiceType::SequenceControlledService);
    let mut received = false;

    for event in [Event::DirectiveRequest(directive_request), Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)] {
        // `operate` returns a Type-BD frame only for the Expedited Service.
        match frame_operation_procedure.operate(&event) {
            Ok(None) => (),
            Ok(Some(_)) => return Err("unexpected Type-BD frame"),
            Err(_) => return Err("FOP-1 failed"),
        }

        loop {
            match frame_operation_procedure.output() {
                Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame)))) => {
                    println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: {transmit_request_for_frame:02X?}");

                    // The Lower Procedures transmit the Transfer Frame; FARM-1 accepts it and delivers the Frame Data Unit at the receiving end.
                    let valid_frame_arrived_indication = ValidFrameArrivedIndication::new(transmit_request_for_frame.global_virtual_channel_identifier, transmit_request_for_frame.bypass_flag, transmit_request_for_frame.control_command_flag, transmit_request_for_frame.frame_sequence_number, transmit_request_for_frame.transfer_frame_data_field);

                    if let Some(frame_data_unit_arrived_indication) = frame_acceptance_and_reporting_mechanism.accept(&valid_frame_arrived_indication, true) {
                        println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: {frame_data_unit_arrived_indication:02X?}");

                        if frame_data_unit_arrived_indication.frame_data_unit != FRAME_DATA_UNIT {
                            return Err("unexpected frame data unit");
                        }

                        received = true;
                    }
                },
                Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::AbortRequest(_)))) => return Err("unexpected abort request"),
                Ok(Some(Output::HigherProceduresNotification(higher_procedures_notification))) => println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: {higher_procedures_notification:?}"),
                Ok(None) => break,
                Err(_) => return Err("FOP-1 failed"),
            }
        }
    }

    if !received {
        return Err("frame data unit not received");
    }

    // Report that the Lower Procedures accepted the Type-AD frame, then pass on the CLCW from FARM-1, which acknowledges it.
    let communications_link_control_word_report = frame_acceptance_and_reporting_mechanism.report();

    println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: {communications_link_control_word_report:?}");

    let mut confirmed = false;

    for event in [Event::Response(Response::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, ResponseType::AdAccept)), Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report)] {
        match frame_operation_procedure.operate(&event) {
            Ok(None) => (),
            Ok(Some(_)) => return Err("unexpected Type-BD frame"),
            Err(_) => return Err("FOP-1 failed"),
        }

        loop {
            match frame_operation_procedure.output() {
                Ok(Some(Output::HigherProceduresNotification(higher_procedures_notification))) => {
                    println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: {higher_procedures_notification:?}");

                    if let HigherProceduresNotification::TransferNotification(transfer_notification) = higher_procedures_notification {
                        confirmed = transfer_notification.notification_type == NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit;
                    }
                },
                Ok(Some(Output::LowerProceduresRequest(_))) => return Err("unexpected lower procedures request"),
                Ok(None) => break,
                Err(_) => return Err("FOP-1 failed"),
            }
        }
    }

    if !confirmed {
        return Err("frame data unit not confirmed");
    }

    if !frame_operation_procedure.sent_queue.is_empty() {
        return Err("sent queue not empty");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("transferring_a_frame_data_unit_with_the_sequence_controlled_service: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
