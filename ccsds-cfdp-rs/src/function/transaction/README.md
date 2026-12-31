# transaction

Implements the state of the transactions of an entity.

## Submodules

| Name | Description |
| --- | --- |
| [extent_list](./extent_list.rs) | Implements a fixed-capacity list of the received or requested extents of a file (4.6.4.3.1). |
| [notice_outbox](./notice_outbox.rs) | Implements a fixed-capacity queue of the notices to return to the CFDP user. |
| [receiving_transaction](./receiving_transaction.rs) | Implements the state of a transaction at the receiving entity (4.6.1.2). |
| [sending_transaction](./sending_transaction.rs) | Implements the state of a transaction at the sending entity (4.6.1.1). |
| [transaction_history](./transaction_history.rs) | Implements the history of terminated transactions (5.2.4). |
| [transaction_metadata](./transaction_metadata.rs) | Implements the storage of the file names and options of a transaction (4.6.1.2.3). |
