# embassy

Implements `Deliver` and `Receive` over embassy.

## Submodules

| Name | Description |
| --- | --- |
| [channel](./channel.rs) | Implements `Deliver` and `Receive` over an embassy-sync `Channel` of a caller-chosen element type (`embassy-channel` feature). |
| [udp](./udp.rs) | Implements `Deliver` and `Receive` over an embassy-net UDP socket, one data unit per datagram (`embassy-udp` feature). |
