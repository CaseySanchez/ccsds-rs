# function

Implements the bundle protocol agent procedures (RFC 5050 5, 6), aggregate custody signals (CCSDS 734.2-B-1 annex D), Compressed Bundle Header Encoding (RFC 6260 3), and Delay-Tolerant Payload Conditioning (CCSDS 734.2-B-1 annex E).

## Submodules

| Name | Description |
| --- | --- |
| [aggregate_custody_signal_generation_procedure](./aggregate_custody_signal_generation_procedure/) | Implements generation of aggregate custody signals when their aggregation time expires (CCSDS 734.2-B-1 D4.2.2). |
| [aggregate_custody_signal_state](./aggregate_custody_signal_state/) | Implements the pending aggregate custody signals (CCSDS 734.2-B-1 D2). |
| [application_data_unit_reassembly_procedure](./application_data_unit_reassembly_procedure/) | Implements application data unit reassembly (RFC 5050 5.9). |
| [bundle_deletion_procedure](./bundle_deletion_procedure/) | Implements bundle deletion (RFC 5050 5.13). |
| [bundle_dispatching_procedure](./bundle_dispatching_procedure/) | Implements bundle dispatching (RFC 5050 5.3). |
| [bundle_expiration_procedure](./bundle_expiration_procedure/) | Implements bundle expiration (RFC 5050 5.5). |
| [bundle_forwarding_procedure](./bundle_forwarding_procedure/) | Implements bundle forwarding (RFC 5050 5.4). |
| [bundle_fragmentation_procedure](./bundle_fragmentation_procedure/) | Implements bundle fragmentation (RFC 5050 5.8). |
| [bundle_protocol_agent_state](./bundle_protocol_agent_state/) | Implements the state of the bundle protocol agent: stored bundles, retention constraints, and registrations (RFC 5050 3.1, 5). |
| [bundle_reception_procedure](./bundle_reception_procedure/) | Implements bundle reception (RFC 5050 5.6). |
| [bundle_transmission_procedure](./bundle_transmission_procedure/) | Implements bundle transmission (RFC 5050 5.2). |
| [canceling_a_transmission_procedure](./canceling_a_transmission_procedure/) | Implements canceling a transmission (RFC 5050 5.15). |
| [compressed_bundle_header_encoding](./compressed_bundle_header_encoding/) | Implements Compressed Bundle Header Encoding of the primary bundle block by convergence-layer adapters (RFC 6260 2.2, 3). |
| [custody_acceptance_procedure](./custody_acceptance_procedure/) | Implements custody acceptance (RFC 5050 5.10.1). |
| [custody_release_procedure](./custody_release_procedure/) | Implements custody release (RFC 5050 5.10.2). |
| [custody_transfer_enhancement_procedure](./custody_transfer_enhancement_procedure/) | Implements the custody transfer enhancement block update on custody acceptance (CCSDS 734.2-B-1 D3.3, D4.2.2.3). |
| [custody_transfer_failure_procedure](./custody_transfer_failure_procedure/) | Implements custody transfer failure (RFC 5050 5.12). |
| [custody_transfer_procedure](./custody_transfer_procedure/) | Implements the custody transfer decision (RFC 5050 5.10). |
| [custody_transfer_success_procedure](./custody_transfer_success_procedure/) | Implements custody transfer success (RFC 5050 5.11). |
| [delay_tolerant_payload_conditioning](./delay_tolerant_payload_conditioning/) | Implements the Delay-Tolerant Payload Conditioning procedures (CCSDS 734.2-B-1 annex E). |
| [forwarding_contraindicated_procedure](./forwarding_contraindicated_procedure/) | Implements the response to contraindication of forwarding (RFC 5050 5.4.1). |
| [forwarding_failed_procedure](./forwarding_failed_procedure/) | Implements the response to a declaration of forwarding failure (RFC 5050 5.4.2). |
| [local_bundle_delivery_procedure](./local_bundle_delivery_procedure/) | Implements local bundle delivery (RFC 5050 5.7). |
| [managed_information](./managed_information.rs) | Holds the managed information counters (CCSDS 734.2-B-1 annex F). |
| [management_information_base](./management_information_base.rs) | Defines the management information base consulted by the procedures (RFC 5050 5, CCSDS 734.2-B-1 D4.2.2). |
| [polling_procedure](./polling_procedure/) | Implements polling (RFC 5050 5.16). |
| [reception_of_aggregate_custody_signals_procedure](./reception_of_aggregate_custody_signals_procedure/) | Implements reception of aggregate custody signals (CCSDS 734.2-B-1 D4.2.2.5-D4.2.2.7). |
| [reception_of_custody_signals_procedure](./reception_of_custody_signals_procedure/) | Implements reception of custody signals (RFC 5050 6.3). |
| [registration_procedure](./registration_procedure/) | Implements registration management (RFC 5050 3.1, CCSDS 734.2-B-1 4.4). |
