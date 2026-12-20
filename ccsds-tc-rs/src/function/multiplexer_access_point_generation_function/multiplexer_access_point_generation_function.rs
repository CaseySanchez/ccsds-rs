use crate::function::FrameDataUnitRequests;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::Segmentation;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;

pub use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointGenerationFunction<'c> {
    multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>,
}

impl<'c> MultiplexerAccessPointGenerationFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    pub fn new(multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>) -> Result<Self, MultiplexerAccessPointGenerationFunctionError> {
        if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
            return Err(MultiplexerAccessPointGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => Ok(Self { multiplexer_access_point_channel }),
            MultiplexerAccessPointDataFieldContent::Packets { .. } => Err(MultiplexerAccessPointGenerationFunctionError::InvalidDataFieldContent),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.multiplexer_access_point_channel.matches(global_multiplexer_access_point_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    pub fn generate<'a, MultiplexerAccessPointServiceDataUnitBuffer: AsRef<[u8]>, Parameters: TcSpaceDataLinkProtocolParameters>(&self, multiplexer_access_point_access_request: &'a MultiplexerAccessPointAccessRequest<MultiplexerAccessPointServiceDataUnitBuffer, Parameters>) -> Result<FrameDataUnitRequests<'a, Parameters>, MultiplexerAccessPointGenerationFunctionError> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier {
            global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier,
        };

        if !self.multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier) {
            return Err(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        let maximum_user_data_length = self.multiplexer_access_point_channel.maximum_frame_data_unit_length.saturating_sub(SEGMENT_HEADER_LENGTH);
        let multiplexer_access_point_service_data_unit_length = multiplexer_access_point_access_request.multiplexer_access_point_service_data_unit.as_ref().len();

        match self.multiplexer_access_point_channel.segmentation {
            Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length } => {
                if multiplexer_access_point_service_data_unit_length > maximum_multiplexer_access_point_service_data_unit_length {
                    return Err(MultiplexerAccessPointGenerationFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                if multiplexer_access_point_service_data_unit_length > maximum_user_data_length && maximum_user_data_length == 0 {
                    return Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited);
                }
            },
            Segmentation::Prohibited => {
                if multiplexer_access_point_service_data_unit_length > maximum_user_data_length {
                    return Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited);
                }
            },
        }

        Ok(FrameDataUnitRequests::new(multiplexer_access_point_access_request.multiplexer_access_point_service_data_unit.as_ref(), maximum_user_data_length, global_multiplexer_access_point_identifier, multiplexer_access_point_access_request.service_type, multiplexer_access_point_access_request.service_data_unit_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::Segmentation;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;
    use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunction;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    fn request(multiplexer_access_point_service_data_unit: &[u8], multiplexer_access_point_identifier: u8) -> MultiplexerAccessPointAccessRequest<&'_ [u8], TestParameters> {
        match MultiplexerAccessPointAccessRequest::new(multiplexer_access_point_service_data_unit, global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier, 9, ServiceType::Expedited) {
            Ok(request) => request,
            Err(service_error) => panic!("{:?}", service_error),
        }
    }

    fn function(segmentation: Segmentation) -> MultiplexerAccessPointGenerationFunction<'static> {
        let mut channel = multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None);

        channel.segmentation = segmentation;

        match MultiplexerAccessPointGenerationFunction::new(channel) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        assert_eq!(MultiplexerAccessPointGenerationFunction::new(multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Prohibited, packet_transfer: PACKET_TRANSFER }, 25, None)), Err(MultiplexerAccessPointGenerationFunctionError::InvalidDataFieldContent));
    }

    #[test]
    fn matches_global_multiplexer_access_point_identifier() {
        let function = function(Segmentation::Prohibited);

        assert!(function.matches(&GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier: 6 }));
        assert!(!function.matches(&GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 2), multiplexer_access_point_identifier: 6 }));
    }

    #[test]
    fn generates_unsegmented_frame_data_unit() {
        let function = function(Segmentation::Prohibited);
        let multiplexer_access_point_service_data_unit = [0x44; 10];

        let multiplexer_access_point_access_request = request(&multiplexer_access_point_service_data_unit, 6);

        let mut frame_data_unit_requests = match function.generate(&multiplexer_access_point_access_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(error) => panic!("{:?}", error),
        };

        let frame_data_unit_request = match frame_data_unit_requests.next() {
            Some(frame_data_unit_request) => frame_data_unit_request,
            None => panic!("missing frame data unit"),
        };

        assert_eq!(frame_data_unit_request.segment_header.map(|segment_header| (segment_header.sequence_flags, segment_header.multiplexer_access_point_identifier)), Some((SequenceFlags::NoSegmentation, 6)));
        assert_eq!(frame_data_unit_request.user_data, &multiplexer_access_point_service_data_unit[..]);
        assert_eq!(frame_data_unit_request.service_type, ServiceType::Expedited);
        assert_eq!(frame_data_unit_request.service_data_unit_identifier, Some(9));
        assert!(frame_data_unit_requests.next().is_none());
    }

    #[test]
    fn segments_multiplexer_access_point_service_data_unit() {
        let function = function(Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length: 64 });
        let multiplexer_access_point_service_data_unit = [0x55; 48];

        let multiplexer_access_point_access_request = request(&multiplexer_access_point_service_data_unit, 6);

        let frame_data_unit_requests = match function.generate(&multiplexer_access_point_access_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(error) => panic!("{:?}", error),
        };

        let expected = [(SequenceFlags::FirstPortion, 24), (SequenceFlags::LastPortion, 24)];
        let mut count = 0;

        for (frame_data_unit_request, (sequence_flags, length)) in frame_data_unit_requests.zip(expected) {
            assert_eq!(frame_data_unit_request.segment_header.map(|segment_header| segment_header.sequence_flags), Some(sequence_flags));
            assert_eq!(frame_data_unit_request.user_data.len(), length);

            count += 1;
        }

        assert_eq!(count, expected.len());
    }

    #[test]
    fn rejects_invalid_requests() {
        let multiplexer_access_point_service_data_unit = [0x66; 25];
        let oversized_multiplexer_access_point_service_data_unit = [0x66; 65];

        assert_eq!(function(Segmentation::Prohibited).generate(&request(&multiplexer_access_point_service_data_unit, 5)).err(), Some(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function(Segmentation::Prohibited).generate(&request(&multiplexer_access_point_service_data_unit, 6)).err(), Some(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited));
        assert_eq!(function(Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length: 64 }).generate(&request(&oversized_multiplexer_access_point_service_data_unit, 6)).err(), Some(MultiplexerAccessPointGenerationFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength));
    }
}
