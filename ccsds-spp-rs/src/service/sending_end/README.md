# sending_end

Implements the service provider at the sending end (4.2).

## Submodules

| Name | Description |
| --- | --- |
| [sending_end](./sending_end.rs) | Passes PACKET.request and OCTET_STRING.request primitives through the Packet Assembly and Packet Transfer Functions and returns the Space Packet for the underlying subnetwork (4.2). |
| [async_sending_end](./async_sending_end.rs) | Wraps the sending end, delivering each returned Space Packet to the underlying subnetwork through `ccsds_io_rs::deliver::Deliver` (`async` feature). |
