# protocol_data_unit

Implements the bundle format (RFC 5050 4), administrative records (RFC 5050 6.1), the "ipn" scheme (RFC 6260 2.1), the Extended Class of Service block (CCSDS 734.2-B-1 C2), the aggregate custody signal and Custody Transfer Enhancement Block (CCSDS 734.2-B-1 D3), and the DTPC protocol data unit (CCSDS 734.2-B-1 E4).

## Submodules

| Name | Description |
| --- | --- |
| [administrative_record](./administrative_record/) | Implements administrative records (RFC 5050 6.1) and the aggregate custody signal (CCSDS 734.2-B-1 D3.2). |
| [block_processing_control_flags](./block_processing_control_flags/) | Implements the block processing control flags (RFC 5050 4.3). |
| [bundle](./bundle/) | Implements the bundle (RFC 5050 4). |
| [bundle_processing_control_flags](./bundle_processing_control_flags/) | Implements the bundle processing control flags (RFC 5050 4.2). |
| [canonical_bundle_block](./canonical_bundle_block/) | Implements the canonical bundle block format and the bundle payload block (RFC 5050 4.5.2, 4.5.3). |
| [custody_transfer_enhancement_block](./custody_transfer_enhancement_block/) | Implements the Custody Transfer Enhancement Block (CCSDS 734.2-B-1 D3.3). |
| [delay_tolerant_payload_conditioning_protocol_data_unit](./delay_tolerant_payload_conditioning_protocol_data_unit/) | Implements the DTPC protocol data unit (CCSDS 734.2-B-1 E4). |
| [endpoint_identifier](./endpoint_identifier/) | Implements endpoint IDs and the dictionary (RFC 5050 4.4) and the "ipn" scheme (RFC 6260 2.1). |
| [extended_class_of_service_block](./extended_class_of_service_block/) | Implements the Extended Class of Service block (CCSDS 734.2-B-1 C2). |
| [primary_bundle_block](./primary_bundle_block/) | Implements the primary bundle block (RFC 5050 4.5.1). |
| [self_delimiting_numeric_value](./self_delimiting_numeric_value/) | Implements the self-delimiting numeric value (RFC 5050 4.1). |
