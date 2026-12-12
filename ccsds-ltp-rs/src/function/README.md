# function

Implements the LTP internal procedures (RFC 5326 6), LTP authentication (RFC 5327 2.1), Service Data Aggregation (7.2), and the management information base (annex C).

## Submodules

| Name | Description |
| --- | --- |
| [acknowledge_cancellation_procedure](./acknowledge_cancellation_procedure/) | Implements the Acknowledge Cancellation procedure (RFC 5326 6.17). |
| [cancel_session_procedure](./cancel_session_procedure/) | Implements the Cancel Session procedure (RFC 5326 6.19). |
| [cancellation_request_procedure](./cancellation_request_procedure/) | Implements the cancellation request handling (RFC 5326 4.2). |
| [close_session_procedure](./close_session_procedure/) | Implements the Close Session procedure (RFC 5326 6.20). |
| [data_segment_reception_procedure](./data_segment_reception_procedure/) | Implements data segment reception at the receiver (RFC 5326 6, 8.2). |
| [engine_state](./engine_state/) | Implements the LTP engine state: sessions, outbound queue, and remote engine link state. |
| [handle_miscolored_segment_procedure](./handle_miscolored_segment_procedure/) | Implements the Handle Miscolored Segment procedure (RFC 5326 6.21). |
| [handling_system_error_conditions_procedure](./handling_system_error_conditions_procedure/) | Implements the Handling System Error Conditions procedure (RFC 5326 6.22). |
| [licklider_transmission_protocol_authentication](./licklider_transmission_protocol_authentication/) | Implements LTP authentication (RFC 5327 2.1). |
| [management_information_base](./management_information_base.rs) | Implements the local and remote engine configuration information (C2, C3). |
| [reception_session](./reception_session/) | Implements the reception session state record (RFC 5326 6). |
| [resume_timers_procedure](./resume_timers_procedure/) | Implements the Resume Timers procedure (RFC 5326 6.6). |
| [retransmit_cancellation_segment_procedure](./retransmit_cancellation_segment_procedure/) | Implements the Retransmit Cancellation Segment procedure (RFC 5326 6.16). |
| [retransmit_checkpoint_procedure](./retransmit_checkpoint_procedure/) | Implements the Retransmit Checkpoint procedure (RFC 5326 6.7). |
| [retransmit_data_procedure](./retransmit_data_procedure/) | Implements the Retransmit Data procedure (RFC 5326 6.13). |
| [retransmit_report_segment_procedure](./retransmit_report_segment_procedure/) | Implements the Retransmit RS procedure (RFC 5326 6.8). |
| [scope_list](./scope_list/) | Implements block scope lists for received and claimed data. |
| [send_reception_report_procedure](./send_reception_report_procedure/) | Implements the Send Reception Report procedure (RFC 5326 6.11). |
| [service_data_aggregation](./service_data_aggregation/) | Implements LTP Service Data Aggregation (7.2). |
| [signify_green_part_segment_arrival_procedure](./signify_green_part_segment_arrival_procedure/) | Implements the Signify Green-Part Segment Arrival procedure (RFC 5326 6.10). |
| [signify_red_part_reception_procedure](./signify_red_part_reception_procedure/) | Implements the Signify Red-Part Reception procedure (RFC 5326 6.9). |
| [signify_transmission_completion_procedure](./signify_transmission_completion_procedure/) | Implements the Signify Transmission Completion procedure (RFC 5326 6.12) and the initial transmission completion notice (RFC 5326 7.7). |
| [start_cancel_timer_procedure](./start_cancel_timer_procedure/) | Implements the Start Cancel Timer procedure (RFC 5326 6.15). |
| [start_checkpoint_timer_procedure](./start_checkpoint_timer_procedure/) | Implements the Start Checkpoint Timer procedure (RFC 5326 6.2). |
| [start_report_segment_timer_procedure](./start_report_segment_timer_procedure/) | Implements the Start RS Timer procedure (RFC 5326 6.3). |
| [start_transmission_procedure](./start_transmission_procedure/) | Implements the Start Transmission procedure and segment dequeuing (RFC 5326 6.1). |
| [stop_cancel_timer_procedure](./stop_cancel_timer_procedure/) | Implements the Stop Cancel Timer procedure (RFC 5326 6.18). |
| [stop_report_segment_timer_procedure](./stop_report_segment_timer_procedure/) | Implements the Stop RS Timer procedure (RFC 5326 6.14). |
| [stop_transmission_procedure](./stop_transmission_procedure/) | Implements the Stop Transmission procedure (RFC 5326 6.4). |
| [suspend_timers_procedure](./suspend_timers_procedure/) | Implements the Suspend Timers procedure (RFC 5326 6.5). |
| [transmission_request_procedure](./transmission_request_procedure/) | Implements the transmission request handling (RFC 5326 4.1). |
| [transmission_session](./transmission_session/) | Implements the transmission session state record (RFC 5326 6). |
