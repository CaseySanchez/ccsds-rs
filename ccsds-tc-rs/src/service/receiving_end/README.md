# receiving_end

Implements the service provider at the receiving end (4.4).

## Submodules

| Name | Description |
| --- | --- |
| [async_receiving_end](./async_receiving_end.rs) | Implements `AsyncReceivingEnd`, which calls the `ReceivingEnd` and awaits the Channel Coding Sublayer and the service users (feature `async`). |
| [receiving_end](./receiving_end.rs) | Passes received octets through the receiving end functions to the service users. |
