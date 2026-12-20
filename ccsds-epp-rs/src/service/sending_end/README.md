# sending_end

Implements the service provider at the sending end (4.2).

## Submodules

| Name | Description |
| --- | --- |
| [sending_end](./sending_end.rs) | Passes ENCAPSULATION.request primitives through the Encapsulation Function to the Packet Service of the underlying Space Data Link Protocol. |
| [async_sending_end](./async_sending_end.rs) | Implements `AsyncSendingEnd`, which delivers each Encapsulation Packet to the underlying Space Data Link Protocol (`async` feature). |
