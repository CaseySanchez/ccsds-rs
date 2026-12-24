# tokio

Implements `Deliver` and `Receive` over tokio. Requires `std`.

## Submodules

| Name | Description |
| --- | --- |
| [channel](./channel.rs) | Implements `Deliver` and `Receive` over a bounded tokio `mpsc` channel of a caller-chosen element type (`tokio-channel` feature). |
| [udp](./udp.rs) | Implements `Deliver` and `Receive` over a tokio UDP socket, one data unit per datagram (`tokio-udp` feature). |
