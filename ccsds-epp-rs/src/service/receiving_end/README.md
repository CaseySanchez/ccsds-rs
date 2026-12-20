# receiving_end

Implements the service provider at the receiving end (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [receiving_end](./receiving_end.rs) | Passes Encapsulation Packets received from the underlying Space Data Link Protocol through the De-encapsulation Function to service users. |
| [async_receiving_end](./async_receiving_end.rs) | Implements `AsyncReceivingEnd`, which receives Encapsulation Packets from the underlying Space Data Link Protocol (`async` feature). |
