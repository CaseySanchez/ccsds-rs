# receiving_end

Implements the service provider at the receiving end (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [receiving_end](./receiving_end.rs) | Passes Space Packets from the underlying subnetwork through the Packet Reception and Packet Extraction Functions and returns the indication for the service user (4.3). |
| [async_receiving_end](./async_receiving_end.rs) | Wraps the receiving end, awaiting each Space Packet from the underlying subnetwork through `ccsds_io_rs::receive::Receive` (`async` feature). |
