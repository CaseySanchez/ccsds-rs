# function

Implements the Contact Graph Routing procedures of Schedule-Aware Bundle Routing (CCSDS 734.3-B-1 3).

## Submodules

| Name | Description |
| --- | --- |
| [bundle_protocol_routing](./bundle_protocol_routing/) | Implements the Bundle Protocol routing interface with Contact Graph Routing (CCSDS 734.3-B-1 3.2). |
| [contact_graph_routing](./contact_graph_routing/) | Implements CGR preparation, candidate route selection, and CGR forwarding (CCSDS 734.3-B-1 3.2.2-3.2.8). |
| [contact_graph_routing_state](./contact_graph_routing_state/) | Implements the routing state of the local node: backlog and excluded neighbors (CCSDS 734.3-B-1 2.4.4, 3.2.6). |
| [contact_plan](./contact_plan/) | Implements contact plans and the OWLT margin (CCSDS 734.3-B-1 2.3.1, 2.4.2). |
| [route_computation](./route_computation/) | Implements route lists and next-best route computation through the contact graph (CCSDS 734.3-B-1 2.3.2, 3.2.4, 3.2.6.10). |
