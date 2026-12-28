# ccsds-sps-rs

Implements the [CCSDS 851.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Packet Service](https://ccsds.org/publications/magentabooks/entry/3296/) standard.

## Dependencies

None. CCSDS 851.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the PACKET_SEND.request, PACKET_RECEIVE.indication, and PACKET_FAILURE.indication primitives (3.2) and the provider and user traits of the Subnetwork Packet Service. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data parameter (3.1.2). |

## Examples

The service is a pair of traits. The protocol providing the service implements `PacketServiceProvider`, and the user implements `PacketServiceUser`. Both take their parameter types, including the Failure Metadata (3.1.8), from one `PacketServiceParameters` implementation. `PacketSendRequest::validate_maximum_transmission_unit` checks the size of the Data against the MTU of the subnetwork (3.1.5.2).

| Name | Description |
| --- | --- |
| [sending_and_receiving_data](./examples/sending_and_receiving_data.rs) | Implements `PacketServiceProvider` with a subnetwork that loops each PACKET_SEND.request back to a `PacketServiceUser` as a PACKET_RECEIVE.indication, and rejects Data exceeding the MTU. |

```sh
cargo run -p ccsds-sps-rs --example sending_and_receiving_data
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
