# security_association_management_service

Implements the Security Association Management Service parameters (3.4) and data base (4.2.2).

## Submodules

| Name | Description |
| --- | --- |
| [security_association](./security_association.rs) | Implements the Security Association parameters (3.4.2) validated against the managed parameters (6). |
| [security_association_data_base](./security_association_data_base.rs) | Holds Security Associations in a caller-supplied pool and enforces SA uniqueness at the sending end (4.2.2.2.2). |
