use crate::function::FrameDataUnitRequest;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;

pub use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointMultiplexingFunction<'c> {
    virtual_channel: VirtualChannelManagedParameters<'c>,
    valid_multiplexer_access_point_identifiers: &'c [u8],
}

impl<'c> MultiplexerAccessPointMultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    pub fn new(virtual_channel: VirtualChannelManagedParameters<'c>) -> Result<Self, MultiplexerAccessPointMultiplexingFunctionError> {
        match virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers } => Ok(Self { virtual_channel, valid_multiplexer_access_point_identifiers }),
            PresenceOfSegmentHeader::Absent { .. } => Err(MultiplexerAccessPointMultiplexingFunctionError::SegmentHeaderAbsent),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    pub fn multiplex<'a, Parameters: TcSpaceDataLinkProtocolParameters>(&self, frame_data_unit_request: FrameDataUnitRequest<'a, Parameters>) -> Result<FrameDataUnitRequest<'a, Parameters>, MultiplexerAccessPointMultiplexingFunctionError> {
        if !self.virtual_channel.matches(&frame_data_unit_request.global_virtual_channel_identifier) {
            return Err(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        let segment_header = match frame_data_unit_request.segment_header {
            Some(segment_header) => segment_header,
            None => return Err(MultiplexerAccessPointMultiplexingFunctionError::SegmentHeaderAbsent),
        };

        if !self.valid_multiplexer_access_point_identifiers.contains(&segment_header.multiplexer_access_point_identifier) {
            return Err(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        Ok(frame_data_unit_request)
    }
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitRequest;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
    use crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    fn request(virtual_channel_identifier: u8, segment_header: Option<SegmentHeaderParameters>) -> FrameDataUnitRequest<'static, TestParameters> {
        FrameDataUnitRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), segment_header, user_data: &[0x77; 4], service_type: ServiceType::SequenceControlled, service_data_unit_identifier: Some(1) }
    }

    fn segment_header(multiplexer_access_point_identifier: u8) -> Option<SegmentHeaderParameters> {
        Some(SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier })
    }

    fn function() -> MultiplexerAccessPointMultiplexingFunction<'static> {
        match MultiplexerAccessPointMultiplexingFunction::new(virtual_channel(1, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS })) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn requires_segment_header() {
        let virtual_channel = virtual_channel(1, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None });

        assert_eq!(MultiplexerAccessPointMultiplexingFunction::new(virtual_channel), Err(MultiplexerAccessPointMultiplexingFunctionError::SegmentHeaderAbsent));
    }

    #[test]
    fn forwards_frame_data_units() {
        let function = function();

        assert!(function.matches(&global_virtual_channel_identifier(0x2A, 1)));
        assert!(!function.matches(&global_virtual_channel_identifier(0x2A, 2)));

        for multiplexer_access_point_identifier in VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS {
            let frame_data_unit_request = match function.multiplex(request(1, segment_header(multiplexer_access_point_identifier))) {
                Ok(frame_data_unit_request) => frame_data_unit_request,
                Err(error) => panic!("{:?}", error),
            };

            assert_eq!(frame_data_unit_request.segment_header, segment_header(multiplexer_access_point_identifier));
        }
    }

    #[test]
    fn rejects_unmanaged_frame_data_units() {
        let function = function();

        assert_eq!(function.multiplex(request(2, segment_header(5))).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function.multiplex(request(1, segment_header(7))).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function.multiplex(request(1, None)).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::SegmentHeaderAbsent));
    }
}
