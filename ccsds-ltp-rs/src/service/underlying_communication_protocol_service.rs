/// RFC 5326 - 5 Requirements from the Operating Environment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentRequest<'a, Address> {
    pub segment: &'a [u8],
    pub underlying_communication_protocols_address: Address,
}

impl<'a, Address> SegmentRequest<'a, Address> {
    /// RFC 5326 - 5 Requirements from the Operating Environment
    pub fn new(segment: &'a [u8], underlying_communication_protocols_address: Address) -> Self {
        Self {
            segment,
            underlying_communication_protocols_address,
        }
    }
}

/// RFC 5326 - 5 Requirements from the Operating Environment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentIndication<'a, Address> {
    pub segment: &'a [u8],
    pub underlying_communication_protocols_address: Address,
}

impl<'a, Address> SegmentIndication<'a, Address> {
    /// RFC 5326 - 5 Requirements from the Operating Environment
    pub fn new(segment: &'a [u8], underlying_communication_protocols_address: Address) -> Self {
        Self {
            segment,
            underlying_communication_protocols_address,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::underlying_communication_protocol_service::SegmentIndication;
    use crate::service::underlying_communication_protocol_service::SegmentRequest;

    #[test]
    fn carries_the_segment_and_address() {
        let segment = [1u8, 2, 3];

        assert_eq!(SegmentRequest::new(&segment, 7u16).segment, &segment);
        assert_eq!(SegmentRequest::new(&segment, 7u16).underlying_communication_protocols_address, 7);
        assert_eq!(SegmentIndication::new(&segment, 7u16).segment, &segment);
        assert_eq!(SegmentIndication::new(&segment, 7u16).underlying_communication_protocols_address, 7);
    }
}
