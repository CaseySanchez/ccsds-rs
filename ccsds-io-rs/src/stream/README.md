# stream

Implements `Deliver` and `Receive` over `embedded-io-async` streams (`stream` feature).

## Submodules

| Name | Description |
| --- | --- |
| [deliver](./deliver.rs) | Implements `Deliver` over an `embedded-io-async` `Write`. |
| [receive](./receive.rs) | Implements `Receive` over an `embedded-io-async` `Read`, delimiting each data unit by a `Framing`. |
