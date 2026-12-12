# service

Implements the LTP service primitives (4), the SDA service interface (7.2.2), the underlying communication protocol primitives (RFC 5326 5), and the LTP engine.

## Submodules

| Name | Description |
| --- | --- |
| [engine](./engine/) | Implements the asynchronous LTP engine service provider (RFC 5326 6). |
| [licklider_transmission_protocol_service](./licklider_transmission_protocol_service/) | Implements the LTP service primitives (4.4). |
| [service_data_aggregation_service](./service_data_aggregation_service/) | Implements the LTP Service Data Aggregation service interface (7.2.2). |
| [underlying_communication_protocol_service](./underlying_communication_protocol_service.rs) | Implements the segment request and indication primitives of the underlying communication protocol (RFC 5326 5). |
