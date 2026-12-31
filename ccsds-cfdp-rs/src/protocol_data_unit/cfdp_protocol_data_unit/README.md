# cfdp_protocol_data_unit

Implements the CFDP PDU (5.1).

## Submodules

| Name | Description |
| --- | --- |
| [protocol_data_unit_header](./protocol_data_unit_header/) | Implements the PDU header (table 5-1). |
| [file_directive](./file_directive/) | Implements the data field of File Directive PDUs (5.2). |
| [file_data](./file_data/) | Implements the data field of the File Data PDU (5.3). |
| [cfdp_protocol_data_unit](./cfdp_protocol_data_unit.rs) | Implements the CFDP PDU (5.1). |
| [cfdp_protocol_data_unit_mut](./cfdp_protocol_data_unit_mut.rs) | Implements the mutable CFDP PDU (5.1). |
| [cfdp_protocol_data_unit_framing](./cfdp_protocol_data_unit_framing.rs) | Implements the `ccsds-io-rs` `Framing` of CFDP PDUs by their PDU Data field length (table 5-1) (`async` feature). |
