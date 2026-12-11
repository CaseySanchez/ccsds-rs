# service

Implements the service primitives (3.3 through 3.10) and the service providers at the sending end (4.2) and the receiving end (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [virtual_channel_packet_service](./virtual_channel_packet_service/) | Implements the VCP Service (3.3). |
| [virtual_channel_access_service](./virtual_channel_access_service/) | Implements the VCA Service (3.4). |
| [virtual_channel_frame_secondary_header_service](./virtual_channel_frame_secondary_header_service/) | Implements the VC_FSH Service (3.5). |
| [virtual_channel_operational_control_field_service](./virtual_channel_operational_control_field_service/) | Implements the VC_OCF Service (3.6). |
| [virtual_channel_frame_service](./virtual_channel_frame_service/) | Implements the VCF Service (3.7). |
| [master_channel_frame_secondary_header_service](./master_channel_frame_secondary_header_service/) | Implements the MC_FSH Service (3.8). |
| [master_channel_operational_control_field_service](./master_channel_operational_control_field_service/) | Implements the MC_OCF Service (3.9). |
| [master_channel_frame_service](./master_channel_frame_service/) | Implements the MCF Service (3.10). |
| [sending_end](./sending_end/) | Implements the service provider at the sending end (4.2). |
| [receiving_end](./receiving_end/) | Implements the service provider at the receiving end (4.3). |
