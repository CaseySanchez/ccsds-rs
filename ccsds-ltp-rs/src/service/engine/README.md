# engine

Implements the LTP engine service provider (RFC 5326 6).

## Submodules

| Name | Description |
| --- | --- |
| [engine](./engine.rs) | Implements the LTP engine service provider (RFC 5326 6). |
| [async_engine](./async_engine.rs) | Wraps the engine, delivering segments to the underlying communication protocol and indications to the client service, and running until an error through `ccsds-io-rs` (`async` feature). |
