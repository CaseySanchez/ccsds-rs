# service

Implements the BP service (CCSDS 734.2-B-1 4), the bundle protocol agent service provider (RFC 5050 5), the convergence layer adapters (CCSDS 734.2-B-1 annex B), and Delay-Tolerant Payload Conditioning (CCSDS 734.2-B-1 annex E).

## Submodules

| Name | Description |
| --- | --- |
| [bundle_protocol_agent](./bundle_protocol_agent/) | Implements the bundle protocol agent service provider (RFC 5050 5). |
| [bundle_protocol_service](./bundle_protocol_service/) | Implements the BP service primitives and parameters (CCSDS 734.2-B-1 4.3, 4.4). |
| [convergence_layer_adapter](./convergence_layer_adapter/) | Implements the LTP and CCSDS Encapsulation Service convergence layer adapters (CCSDS 734.2-B-1 B3, B5). |
| [delay_tolerant_payload_conditioning_entity](./delay_tolerant_payload_conditioning_entity/) | Implements the DTPC protocol entity service provider (CCSDS 734.2-B-1 E3). |
| [delay_tolerant_payload_conditioning_service](./delay_tolerant_payload_conditioning_service/) | Implements the DTPC service primitives (CCSDS 734.2-B-1 E2.1). |
