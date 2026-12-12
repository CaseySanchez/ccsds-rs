# security_association_management_service

Implements the Security Association Management Service parameters (3.4), data base (4.2.2), and PDU data fields (355.1-B-1 5.5).

## Submodules

| Name | Description |
| --- | --- |
| [security_association](./security_association.rs) | Implements the Security Association parameters (3.4.2) validated against the managed parameters (6). |
| [security_association_data_base](./security_association_data_base.rs) | Holds Security Associations in a caller-supplied pool, enforces SA uniqueness at the sending end (4.2.2.2.2), and executes SA state transitions (355.1-B-1 3.3). |
| [start_security_association](./start_security_association.rs) | Implements the Start SA PDU data field (355.1-B-1 5.5.1.2). |
| [stop_security_association](./stop_security_association.rs) | Implements the Stop SA PDU data field (355.1-B-1 5.5.1.3). |
| [rekey_security_association](./rekey_security_association.rs) | Implements the Rekey SA PDU data field (355.1-B-1 5.5.1.4). |
| [expire_security_association](./expire_security_association.rs) | Implements the Expire SA PDU data field (355.1-B-1 5.5.1.5). |
| [create_security_association](./create_security_association.rs) | Implements the Create SA PDU data field (355.1-B-1 5.5.1.6). |
| [delete_security_association](./delete_security_association.rs) | Implements the Delete SA PDU data field (355.1-B-1 5.5.1.7). |
| [set_anti_replay_sequence_number](./set_anti_replay_sequence_number.rs) | Implements the Set ARSN PDU data field (355.1-B-1 5.5.1.8). |
| [set_anti_replay_sequence_number_window](./set_anti_replay_sequence_number_window.rs) | Implements the Set ARSNW PDU data field (355.1-B-1 5.5.1.9). |
| [security_association_status_request](./security_association_status_request.rs) | Implements the SA Status Request and Reply PDU data fields (355.1-B-1 5.5.1.10). |
| [read_anti_replay_sequence_number](./read_anti_replay_sequence_number.rs) | Implements the Read ARSN Request and Reply PDU data fields (355.1-B-1 5.5.1.11). |
