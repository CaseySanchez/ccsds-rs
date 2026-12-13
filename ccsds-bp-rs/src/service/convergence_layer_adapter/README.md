# convergence_layer_adapter

Implements the LTP and CCSDS Encapsulation Service convergence layer adapters (CCSDS 734.2-B-1 B3, B5) with Compressed Bundle Header Encoding (B2.2).

## Submodules

| Name | Description |
| --- | --- |
| [encapsulation_service_convergence_layer_adapter](./encapsulation_service_convergence_layer_adapter.rs) | Passes bundles to and from the CCSDS Encapsulation Service (CCSDS 734.2-B-1 B5). |
| [licklider_transmission_protocol_convergence_layer_adapter](./licklider_transmission_protocol_convergence_layer_adapter.rs) | Passes bundles to and from an LTP engine as red-part, aggregated, or green-part blocks (CCSDS 734.2-B-1 B3). |
