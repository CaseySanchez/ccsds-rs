# service

Implements the messages exchanged by the key management service procedures (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [key_activation](./key_activation.rs) | Implements the Key Activation message (4.3.1.3.3). |
| [key_deactivation](./key_deactivation.rs) | Implements the Key Deactivation message (4.3.2.3.3). |
| [key_destruction](./key_destruction.rs) | Implements the Key Destruction message (4.3.3.3.3). |
| [key_verification](./key_verification.rs) | Implements the Key Verification and Key Verification Response messages (4.3.4.3.3, 4.3.4.3.5). |
| [over_the_air_rekeying](./over_the_air_rekeying.rs) | Implements the OTAR message (4.3.5.3.3). |
| [zeroize](./zeroize.rs) | Implements the Zeroize Request and Zeroize report (4.3.6.3.2, 4.3.6.3.4). |
| [key_generation](./key_generation.rs) | Implements the Key Generation message (4.3.7.3.2.1). |
| [key_suspension](./key_suspension.rs) | Implements the Key Suspension message (4.3.8.3.3). |
| [key_un_suspension](./key_un_suspension.rs) | Implements the Key Un-Suspension message (4.3.9.3.3). |
