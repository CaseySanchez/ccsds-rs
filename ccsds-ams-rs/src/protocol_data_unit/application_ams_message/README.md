# application_ams_message

Implements the AAMS protocol data unit (5.2).

## Submodules

| Name | Description |
| --- | --- |
| [application_ams_message_header](./application_ams_message_header/) | Implements the AAMS header (5.2.1). |
| [application_ams_message](./application_ams_message.rs) | Read-only view of the AAMS protocol data unit (5.2). |
| [application_ams_message_mut](./application_ams_message_mut.rs) | Mutable view of the AAMS protocol data unit (5.2). |
| [application_ams_message_framing](./application_ams_message_framing.rs) | Implements the `ccsds-io-rs` `Framing` of AAMS protocol data units by their application data length and checksum flag (5.2.1) (`async` feature). |
