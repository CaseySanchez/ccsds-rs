# delay_tolerant_payload_conditioning

Implements the Delay-Tolerant Payload Conditioning procedures, transmission profiles, and elision functions (CCSDS 734.2-B-1 annex E).

## Submodules

| Name | Description |
| --- | --- |
| [acknowledgment_handling_procedure](./acknowledgment_handling_procedure/) | Implements DTPC acknowledgment handling (CCSDS 734.2-B-1 E3.9). |
| [data_protocol_data_unit_handling_procedure](./data_protocol_data_unit_handling_procedure/) | Implements DTPC data PDU handling (CCSDS 734.2-B-1 E3.10). |
| [data_protocol_data_unit_transmission_procedure](./data_protocol_data_unit_transmission_procedure/) | Implements DTPC data PDU transmission (CCSDS 734.2-B-1 E3.5). |
| [delay_tolerant_payload_conditioning_state](./delay_tolerant_payload_conditioning_state/) | Holds the caller-supplied pools of a DTPC entity (CCSDS 734.2-B-1 E1.3). |
| [payload_aggregation_procedure](./payload_aggregation_procedure/) | Implements DTPC payload aggregation and elision (CCSDS 734.2-B-1 E3.3). |
| [payload_completion_procedure](./payload_completion_procedure/) | Implements DTPC payload completion (CCSDS 734.2-B-1 E3.4). |
| [payload_delivery_procedure](./payload_delivery_procedure/) | Implements DTPC payload delivery (CCSDS 734.2-B-1 E3.11). |
| [payload_time_limit_check_procedure](./payload_time_limit_check_procedure/) | Implements the DTPC payload time limit check (CCSDS 734.2-B-1 E3.6). |
| [placeholder_expiration_procedure](./placeholder_expiration_procedure/) | Implements DTPC placeholder expiration (CCSDS 734.2-B-1 E3.12). |
| [retransmission_check_procedure](./retransmission_check_procedure/) | Implements the DTPC retransmission check (CCSDS 734.2-B-1 E3.7). |
| [topic_registration_procedure](./topic_registration_procedure/) | Implements the DTPC registration procedures (CCSDS 734.2-B-1 E3.2). |
