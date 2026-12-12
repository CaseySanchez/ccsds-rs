# function

Implements the Meta-AMS configuration procedures (4.2), the Application AMS communication procedures (4.3), and the Remote AMS gateway procedures (4.4).

## Submodules

| Name | Description |
| --- | --- |
| [management_information_base](./management_information_base.rs) | Implements the module, registrar, configuration server, and RAMS gateway Management Information Base interfaces (4.4, 8). |
| [module_state](./module_state/) | Implements the noted modules, subscriptions, invitations, and pending queries of a module (4.3). |
| [meta_ams_module_state](./meta_ams_module_state/) | Implements the registration state and Meta-AMS contacts of a module (4.2). |
| [registrar_state](./registrar_state/) | Implements the registered modules, noted registrars, and timers of a registrar (4.2). |
| [configuration_server_state](./configuration_server_state/) | Implements the noted registrars and timers of a configuration server (4.2). |
| [configuration_server_initialization_procedure](./configuration_server_initialization_procedure/) | Implements the Configuration Server Initialization procedure (4.2.1). |
| [configuration_server_interrogation_procedure](./configuration_server_interrogation_procedure/) | Implements the Configuration Server Interrogation procedure (4.2.2). |
| [registrar_initialization_procedure](./registrar_initialization_procedure/) | Implements the Registrar Initialization procedure (4.2.3). |
| [registrar_location_procedure](./registrar_location_procedure/) | Implements the Registrar Location procedure (4.2.4). |
| [module_registration_procedure](./module_registration_procedure/) | Implements the Module Registration procedure (4.2.5). |
| [unregistration_procedure](./unregistration_procedure/) | Implements the Unregistration procedure (4.2.6). |
| [heartbeat_procedure](./heartbeat_procedure/) | Implements the Heartbeat procedure (4.2.7). |
| [reconnection_procedure](./reconnection_procedure/) | Implements the Reconnection procedure (4.2.8). |
| [resynchronization_procedure](./resynchronization_procedure/) | Implements the Resynchronization procedure (4.2.9). |
| [subscription_assertion_procedure](./subscription_assertion_procedure/) | Implements the Subscription Assertion procedure (4.2.10). |
| [subscription_cancellation_procedure](./subscription_cancellation_procedure/) | Implements the Subscription Cancellation procedure (4.2.11). |
| [invitation_assertion_procedure](./invitation_assertion_procedure/) | Implements the Invitation Assertion procedure (4.2.12). |
| [invitation_cancellation_procedure](./invitation_cancellation_procedure/) | Implements the Invitation Cancellation procedure (4.2.13). |
| [message_transmission_procedure](./message_transmission_procedure/) | Implements the Message Transmission procedure (4.3.1). |
| [publish_procedure](./publish_procedure/) | Implements the Publish procedure (4.3.2). |
| [remote_ams_private_message_transmission_procedure](./remote_ams_private_message_transmission_procedure/) | Implements the Remote AMS Private Message Transmission procedure (4.3.3). |
| [send_procedure](./send_procedure/) | Implements the Send procedure (4.3.4). |
| [query_procedure](./query_procedure/) | Implements the Query procedure (4.3.5). |
| [reply_procedure](./reply_procedure/) | Implements the Reply procedure (4.3.6). |
| [announce_procedure](./announce_procedure/) | Implements the Announce procedure (4.3.7). |
| [receive_procedure](./receive_procedure/) | Implements the Receive procedure (4.3.8). |
| [remote_ams_gateway_state](./remote_ams_gateway_state/) | Implements the neighbors, petitions, and noted modules and invitations of a RAMS gateway (4.4). |
| [declaration_procedure](./declaration_procedure/) | Implements the Declaration and Retraction procedure (4.4.2). |
| [petition_procedure](./petition_procedure/) | Implements the Petition Assertion and Cancellation procedure (4.4.3). |
| [assertion_reporting_procedure](./assertion_reporting_procedure/) | Implements the Assertion Reporting procedure (4.4.4). |
| [cancellation_reporting_procedure](./cancellation_reporting_procedure/) | Implements the Cancellation Reporting procedure (4.4.5). |
| [assertion_replication_procedure](./assertion_replication_procedure/) | Implements the Assertion Replication procedure (4.4.6). |
| [cancellation_replication_procedure](./cancellation_replication_procedure/) | Implements the Cancellation Replication procedure (4.4.7). |
| [private_and_announced_message_forwarding_procedure](./private_and_announced_message_forwarding_procedure/) | Implements the Forwarding of Private and Announced Messages via RAMS procedure (4.4.8). |
| [published_message_forwarding_procedure](./published_message_forwarding_procedure/) | Implements the Forwarding of Published Messages via RAMS procedure (4.4.9). |
| [neighbor_forwarding_procedure](./neighbor_forwarding_procedure/) | Implements the Forwarding from Neighbors procedure (4.4.10). |
