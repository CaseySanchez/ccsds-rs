# licklider_transmission_protocol_service

Implements the LTP service primitives (4.4).

## Submodules

| Name | Description |
| --- | --- |
| [transmission_request](./transmission_request.rs) | Implements the Transmission.request (4.4.1). |
| [cancel_transmission_request](./cancel_transmission_request.rs) | Implements the CancelTransmission.request (4.4.2). |
| [cancel_reception_request](./cancel_reception_request.rs) | Implements the CancelReception.request (4.4.3). |
| [transmission_session_start_indication](./transmission_session_start_indication.rs) | Implements the TransmissionSessionStart.indication (4.4.4). |
| [reception_session_start_indication](./reception_session_start_indication.rs) | Implements the ReceptionSessionStart.indication (4.4.5). |
| [green_part_segment_arrival_indication](./green_part_segment_arrival_indication.rs) | Implements the GreenPartSegmentArrival.indication (4.4.6). |
| [red_part_reception_indication](./red_part_reception_indication.rs) | Implements the RedPartReception.indication (4.4.7). |
| [initial_transmission_completion_indication](./initial_transmission_completion_indication.rs) | Implements the InitialTransmissionCompletion.indication (4.4.8). |
| [transmission_session_completion_indication](./transmission_session_completion_indication.rs) | Implements the TransmissionSessionCompletion.indication (4.4.9). |
| [transmission_session_cancellation_indication](./transmission_session_cancellation_indication.rs) | Implements the TransmissionSessionCancellation.indication (4.4.10). |
| [reception_session_cancellation_indication](./reception_session_cancellation_indication.rs) | Implements the ReceptionSessionCancellation.indication (4.4.11). |
