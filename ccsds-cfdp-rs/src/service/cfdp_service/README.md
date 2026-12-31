# cfdp_service

Implements the CFDP service primitives (3.4).

## Submodules

| Name | Description |
| --- | --- |
| [put_request](./put_request.rs) | Implements the Put.request primitive (3.4.1). |
| [cancel_request](./cancel_request.rs) | Implements the Cancel.request primitive (3.4.2). |
| [suspend_request](./suspend_request.rs) | Implements the Suspend.request primitive (3.4.3). |
| [resume_request](./resume_request.rs) | Implements the Resume.request primitive (3.4.4). |
| [report_request](./report_request.rs) | Implements the Report.request primitive (3.4.5). |
| [transaction_indication](./transaction_indication.rs) | Implements the Transaction.indication primitive (3.4.6). |
| [end_of_file_sent_indication](./end_of_file_sent_indication.rs) | Implements the EOF-Sent.indication primitive (3.4.7). |
| [transaction_finished_indication](./transaction_finished_indication.rs) | Implements the Transaction-Finished.indication primitive (3.4.8). |
| [metadata_received_indication](./metadata_received_indication.rs) | Implements the Metadata-Recv.indication primitive (3.4.9). |
| [file_segment_received_indication](./file_segment_received_indication.rs) | Implements the File-Segment-Recv.indication primitive (3.4.10). |
| [suspended_indication](./suspended_indication.rs) | Implements the Suspended.indication primitive (3.4.11). |
| [resumed_indication](./resumed_indication.rs) | Implements the Resumed.indication primitive (3.4.12). |
| [report_indication](./report_indication.rs) | Implements the Report.indication primitive (3.4.13). |
| [fault_indication](./fault_indication.rs) | Implements the Fault.indication primitive (3.4.14). |
| [abandoned_indication](./abandoned_indication.rs) | Implements the Abandoned.indication primitive (3.4.15). |
| [end_of_file_received_indication](./end_of_file_received_indication.rs) | Implements the EOF-Recv.indication primitive (3.4.16). |
| [messages_to_user](./messages_to_user.rs) | Implements an iterator over the messages to user of a transaction (5.4.3). |
| [filestore_responses](./filestore_responses.rs) | Implements an iterator over the filestore responses of a transaction (5.4.2). |
