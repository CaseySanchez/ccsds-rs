# encapsulation_packet

Implements the Encapsulation Packet (4.1).

## Submodules

| Name | Description |
| --- | --- |
| [packet_header](./packet_header/) | Implements the Encapsulation Packet Header (4.1.2). |
| [encapsulated_data_field](./encapsulated_data_field/) | Implements the Encapsulated Data Field (4.1.3). |
| [encapsulation_packet](./encapsulation_packet.rs) | Read-only view of the Encapsulation Packet. |
| [encapsulation_packet_mut](./encapsulation_packet_mut.rs) | Mutable view of the Encapsulation Packet. |
| [encapsulation_packet_framing](./encapsulation_packet_framing.rs) | Implements the `ccsds-io-rs` `Framing` of Encapsulation Packets by their Length of Length and Packet Length (4.1.2.8) (`async` feature). |
