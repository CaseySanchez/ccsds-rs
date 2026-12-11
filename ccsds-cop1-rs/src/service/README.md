# service

Implements the FOP-1 and FARM-1 interface signals (3) and the COP-1 directives and notifications (4).

## Submodules

| Name | Description |
| --- | --- |
| [directive_request](./directive_request.rs) | Implements the Directive Request (3.2.2.2.2, 4.1). |
| [directive_notification](./directive_notification.rs) | Implements the Directive Notifications (3.2.2.2.3, 4.2). |
| [asynchronous_notification](./asynchronous_notification.rs) | Implements the Asynchronous Notifications (3.2.2.2.4, 4.3). |
| [request_to_transfer_frame_data_unit](./request_to_transfer_frame_data_unit.rs) | Implements the Request to Transfer FDU (3.2.2.3.2). |
| [transfer_notification](./transfer_notification.rs) | Implements the Transfer Notifications (3.2.2.3.3, 4.4). |
| [transmit_request_for_frame](./transmit_request_for_frame.rs) | Implements the Transmit Request for Frame (3.2.3). |
| [abort_request](./abort_request.rs) | Implements the Abort Request (3.2.3). |
| [response](./response.rs) | Implements the Lower Procedures Responses (3.2.3). |
| [valid_frame_arrived_indication](./valid_frame_arrived_indication.rs) | Implements the Valid Frame Arrived signal (3.3.3). |
| [frame_data_unit_arrived_indication](./frame_data_unit_arrived_indication.rs) | Implements the FDU Arrived Indication (3.3.2). |
| [communications_link_control_word_report](./communications_link_control_word_report.rs) | Implements the CLCW values reported by FARM-1 (6.2.4). |
