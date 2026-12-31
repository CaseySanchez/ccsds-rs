# function

Implements the protocol procedures (4), the management information base (8), and the transaction state they act on.

## Submodules

| Name | Description |
| --- | --- |
| [checksum_procedure](./checksum_procedure/) | Implements the checksum procedures (4.2). |
| [cyclic_redundancy_check_procedure](./cyclic_redundancy_check_procedure/) | Implements the CRC procedures (4.1). |
| [fault_handling_procedure](./fault_handling_procedure/) | Implements the fault handling procedures (4.8). |
| [filestore_procedure](./filestore_procedure/) | Implements the filestore procedures (4.9). |
| [inactivity_monitor_procedure](./inactivity_monitor_procedure/) | Implements the inactivity monitor procedures (4.10). |
| [keep_alive_procedure](./keep_alive_procedure/) | Implements the keep alive procedures (4.6.5). |
| [link_state_change_procedure](./link_state_change_procedure/) | Implements the link state change procedures (4.12). |
| [lost_segment_detection_procedure](./lost_segment_detection_procedure/) | Implements the lost segment detection procedures (4.6.4.3 to 4.6.4.6). |
| [management_information_base](./management_information_base.rs) | Implements the management information base (8). |
| [notice_of_cancellation_procedure](./notice_of_cancellation_procedure/) | Implements the notice of cancellation procedures (4.11.2.1 to 4.11.2.3). |
| [notice_of_completion_procedure](./notice_of_completion_procedure/) | Implements the notice of completion procedures (4.11.1). |
| [notice_of_suspension_procedure](./notice_of_suspension_procedure/) | Implements the notice of suspension procedures (4.11.2.4 to 4.11.2.7). |
| [positive_acknowledgment_procedure](./positive_acknowledgment_procedure/) | Implements the positive acknowledgment procedures (4.7). |
| [protocol_data_unit_forwarding_procedure](./protocol_data_unit_forwarding_procedure/) | Implements the PDU forwarding procedures (4.5). |
| [protocol_data_unit_generation_procedure](./protocol_data_unit_generation_procedure/) | Implements the generation of PDUs (5). |
| [report_procedure](./report_procedure/) | Implements the report procedures (4.6.8). |
| [resume_procedure](./resume_procedure/) | Implements the resume procedures (4.6.7). |
| [store_and_forward_overlay](./store_and_forward_overlay/) | Implements the Store and Forward Overlay procedures (annex B). |
| [transaction](./transaction/) | Implements the state of the transactions of an entity. |
| [transaction_start_notification_procedure](./transaction_start_notification_procedure/) | Implements the transaction start notification procedure (4.4). |
| [user_operation](./user_operation/) | Implements the user operations (6). |
| [virtual_filestore](./virtual_filestore/) | Defines the requests an entity makes of the virtual filestore and their results (2.2.4). |
