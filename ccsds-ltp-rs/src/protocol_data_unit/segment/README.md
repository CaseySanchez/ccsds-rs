# segment

Implements the LTP segment (RFC 5326 3).

## Submodules

| Name | Description |
| --- | --- |
| [cancel_segment](./cancel_segment/) | Implements the cancel segment and its reason codes (RFC 5326 3.2.4). |
| [data_segment](./data_segment/) | Implements the data segment (RFC 5326 3.2.1). |
| [extension](./extension/) | Implements the extensions field and the LTP authentication extension (RFC 5326 3.1.4, RFC 5327 2.1). |
| [report_acknowledgment_segment](./report_acknowledgment_segment/) | Implements the report acknowledgment segment (RFC 5326 3.2.3). |
| [report_segment](./report_segment/) | Implements the report segment and its reception claims (RFC 5326 3.2.2). |
| [segment](./segment.rs) | Encodes and decodes a segment and its content (RFC 5326 3, 3.2, 3.3). |
| [segment_header](./segment_header/) | Implements the segment header and segment type codes (RFC 5326 3.1). |
