# encapsulation_service

Implements the Encapsulation Service primitives (3.3) and provider.

## Submodules

| Name | Description |
| --- | --- |
| [encapsulation_request](./encapsulation_request.rs) | Implements the ENCAPSULATION.request primitive (3.3.2). |
| [encapsulation_indication](./encapsulation_indication.rs) | Implements the ENCAPSULATION.indication primitive (3.3.3). |
| [encapsulation_service_provider](./encapsulation_service_provider.rs) | Passes ENCAPSULATION.request primitives through the Encapsulation Function to the Packet Service of the underlying Space Data Link Protocol. |
