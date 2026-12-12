# endpoint_identifier

Implements endpoint IDs, endpoint ID references, and the dictionary (RFC 5050 4.4, 4.5.1) and the "ipn" scheme (RFC 6260 2.1).

## Submodules

| Name | Description |
| --- | --- |
| [dictionary](./dictionary.rs) | Read-only view of a dictionary byte array. |
| [dictionary_mut](./dictionary_mut.rs) | Builds a dictionary byte array from endpoint IDs. |
| [endpoint_identifier](./endpoint_identifier.rs) | Endpoint ID comprising a scheme name and a scheme-specific part. |
| [endpoint_identifier_reference](./endpoint_identifier_reference.rs) | Endpoint ID reference comprising a scheme offset and an SSP offset. |
| [endpoint_identifier_references](./endpoint_identifier_references.rs) | Endpoint ID reference field of a canonical bundle block. |
| [interplanetary_network_endpoint_identifier](./interplanetary_network_endpoint_identifier.rs) | Endpoint ID formed within the "ipn" scheme. |
