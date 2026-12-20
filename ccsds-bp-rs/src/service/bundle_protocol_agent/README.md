# bundle_protocol_agent

Implements the bundle protocol agent service provider (RFC 5050 5).

## Submodules

| Name | Description |
| --- | --- |
| [async_bundle_protocol_agent](./async_bundle_protocol_agent.rs) | Implements `AsyncBundleProtocolAgent`, which calls the `BundleProtocolAgent` and awaits the convergence layer, the user, and the clock (feature `async`). |
| [bundle_protocol_agent](./bundle_protocol_agent.rs) | Passes requests, received bundles, and timer events through the bundle protocol agent procedures. |
