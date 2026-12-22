# ccsds-cop1-rs

Implements the [CCSDS 232.1-B-2 Communications Operation Procedure-1](https://ccsds.org/publications/bluebooks/entry/3269/) standard.

## Dependencies

None. CCSDS 232.1-B-2 references CCSDS 232.0-B-2 and 732.1-B-1 normatively (1.7 [3], [4]). Those crates depend on this crate instead; this crate exchanges the inter-procedure signals of section 3 as plain values.

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the FOP-1 and FARM-1 interface signals (3) and the COP-1 directives and notifications (4). |
| [function](./src/function/) | Implements FOP-1 (5), FARM-1 (6), and the managed parameters (7). |

## Examples

FOP-1 and FARM-1 are sans-I/O state machines. The caller passes each event to FOP-1 through `operate`, then calls `output` until it returns `None` to obtain the notifications for the Higher Procedures and the requests for the Lower Procedures. For the Expedited Service, `operate` itself returns the Type-BD frame to transmit after those outputs. FARM-1 returns each accepted Frame Data Unit. The caller implements `Timer` and supplies the Wait_Queue and Sent_Queue storage.

### Transferring a Frame Data Unit with the Sequence-Controlled Service

```rust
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

struct Parameters;

impl CommunicationsOperationProcedureParameters for Parameters {
    type GlobalVirtualChannelIdentifier = u32;
    type RequestIdentifier = u8;
}

// Pass `Event::TimerExpired` to FOP-1 when the timer expires.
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

const GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u32 = 1;

// FOP-1 at the sending end.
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
    Err(frame_operation_procedure_error) => panic!("invalid FOP-1: {:?}", frame_operation_procedure_error),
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
    Err(frame_acceptance_and_reporting_mechanism_error) => panic!("invalid FARM-1: {:?}", frame_acceptance_and_reporting_mechanism_error),
};

// Initiate the AD Service, then request the transfer of a Frame Data Unit.
let frame_data_unit = [0xDE, 0xAD, 0xBE, 0xEF];
let directive_request = DirectiveRequest::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);
let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(2, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, ServiceType::SequenceControlledService);
let mut received = None;

for event in [Event::DirectiveRequest(directive_request), Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)] {
    if let Err(frame_operation_procedure_error) = frame_operation_procedure.operate(&event) {
        panic!("FOP-1 failed: {:?}", frame_operation_procedure_error);
    }

    loop {
        match frame_operation_procedure.output() {
            Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame)))) => {
                // Transmit the Transfer Frame. FARM-1 accepts it and delivers the Frame Data Unit at the receiving end.
                let valid_frame_arrived_indication = ValidFrameArrivedIndication::new(
                    transmit_request_for_frame.global_virtual_channel_identifier,
                    transmit_request_for_frame.bypass_flag,
                    transmit_request_for_frame.control_command_flag,
                    transmit_request_for_frame.frame_sequence_number,
                    transmit_request_for_frame.transfer_frame_data_field,
                );

                if let Some(frame_data_unit_arrived_indication) = frame_acceptance_and_reporting_mechanism.accept(&valid_frame_arrived_indication, true) {
                    received = Some(frame_data_unit_arrived_indication.frame_data_unit == frame_data_unit);
                }
            },
            Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::AbortRequest(_)))) => (),
            Ok(Some(Output::HigherProceduresNotification(_))) => (),
            Ok(None) => break,
            Err(frame_operation_procedure_error) => panic!("FOP-1 failed: {:?}", frame_operation_procedure_error),
        }
    }
}

assert_eq!(received, Some(true));

// Report that the Lower Procedures accepted the Type-AD frame, then pass on the CLCW from FARM-1, which acknowledges it.
let mut confirmed = false;

for event in [Event::Response(Response::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, ResponseType::AdAccept)), Event::CommunicationsLinkControlWordArrived(frame_acceptance_and_reporting_mechanism.report())] {
    if let Err(frame_operation_procedure_error) = frame_operation_procedure.operate(&event) {
        panic!("FOP-1 failed: {:?}", frame_operation_procedure_error);
    }

    loop {
        match frame_operation_procedure.output() {
            Ok(Some(Output::HigherProceduresNotification(HigherProceduresNotification::TransferNotification(transfer_notification)))) => confirmed = transfer_notification.notification_type == NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit,
            Ok(Some(_)) => (),
            Ok(None) => break,
            Err(frame_operation_procedure_error) => panic!("FOP-1 failed: {:?}", frame_operation_procedure_error),
        }
    }
}

assert!(confirmed);
assert!(frame_operation_procedure.sent_queue.is_empty());
```
