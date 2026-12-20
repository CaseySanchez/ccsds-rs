# sending_end

Implements the service provider at the sending end (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [async_sending_end](./async_sending_end.rs) | Implements `AsyncSendingEnd`, which calls the `SendingEnd` and awaits the Channel Coding Sublayer, the COP Management user, and the inputs (feature `async`). |
| [sending_end](./sending_end.rs) | Passes service requests through the sending end functions to the Channel Coding Sublayer. |
