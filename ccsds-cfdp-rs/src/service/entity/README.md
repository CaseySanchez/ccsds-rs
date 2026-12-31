# entity

Implements the CFDP entity service provider (4.6).

## Submodules

| Name | Description |
| --- | --- |
| [entity](./entity.rs) | Implements the CFDP entity service provider (4.6). |
| [async_entity](./async_entity.rs) | Wraps the entity, delivering PDUs to the UT layer, requests to the virtual filestore, and indications to the user, and running until an error through `ccsds-io-rs` (`async` feature). |
