# function

Implements the Space Data Link Security Protocol functions and the Extended Procedures roles.

## Submodules

| Name | Description |
| --- | --- |
| [apply_security_function](./apply_security_function/) | Implements the ApplySecurity Function (3.2, 4.2.3). |
| [process_security_function](./process_security_function/) | Implements the ProcessSecurity Function (3.3, 4.2.4) and maintains the Frame Security Report (355.1-B-1 4.2.2). |
| [managed_parameters](./managed_parameters/) | Holds the Extended Procedures managed parameters (355.1-B-1 6). |
| [security_log](./security_log/) | Holds the security event log in a caller-supplied buffer (355.1-B-1 3.4). |
| [key_management_cryptography](./key_management_cryptography/) | Adapts caller-supplied cryptography to the Symmetric Key Management cryptography interface (355.1-B-1 5.4.2). |
| [extended_procedures_recipient](./extended_procedures_recipient/) | Implements the Recipient role of the Extended Procedures (355.1-B-1 3). |
| [extended_procedures_initiator](./extended_procedures_initiator/) | Implements the Initiator role of the Extended Procedures (355.1-B-1 3). |
