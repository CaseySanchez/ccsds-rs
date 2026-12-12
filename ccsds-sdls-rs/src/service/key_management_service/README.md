# key_management_service

Implements the Key Management Service PDU data fields (355.1-B-1 5.4).

## Submodules

| Name | Description |
| --- | --- |
| [over_the_air_rekeying](./over_the_air_rekeying.rs) | Implements the OTAR command PDU (5.4.2.1). |
| [key_activation](./key_activation.rs) | Implements the Key Activation Command PDU (5.4.2.2). |
| [key_deactivation](./key_deactivation.rs) | Implements the Key Deactivation Command PDU (5.4.2.3). |
| [key_destruction](./key_destruction.rs) | Implements the Key Destruction Command PDU (5.4.2.4). |
| [key_verification](./key_verification.rs) | Implements the Key Verification Command and Reply PDUs (5.4.2.5). |
| [key_inventory](./key_inventory.rs) | Implements the Key Inventory Command and Reply PDUs (5.4.2.6). |
