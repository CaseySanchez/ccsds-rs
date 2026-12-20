# delay_tolerant_payload_conditioning_entity

Implements the DTPC protocol entity service provider (CCSDS 734.2-B-1 E3).

## Submodules

| Name | Description |
| --- | --- |
| [async_delay_tolerant_payload_conditioning_entity](./async_delay_tolerant_payload_conditioning_entity.rs) | Implements `AsyncDelayTolerantPayloadConditioningEntity`, which calls the `DelayTolerantPayloadConditioningEntity` and awaits the BP service, the user application, and the clock (feature `async`). |
| [delay_tolerant_payload_conditioning_entity](./delay_tolerant_payload_conditioning_entity.rs) | Passes requests, BP indications, and timer events through the DTPC procedures. |
