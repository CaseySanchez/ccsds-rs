use crate::function::FrameDataUnitIndication;
use crate::function::ReassemblyBuffer;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::Segmentation;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;

pub use crate::function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
pub struct MultiplexerAccessPointReceptionFunction<'c, 'b> {
    multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>,
    reassembly_buffer: ReassemblyBuffer<'b>,
    reassembled: bool,
}

impl<'c, 'b> MultiplexerAccessPointReceptionFunction<'c, 'b> {
    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn new(multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>, reassembly_buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointReceptionFunctionError> {
        if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
            return Err(MultiplexerAccessPointReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if multiplexer_access_point_channel.data_field_content != MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit {
            return Err(MultiplexerAccessPointReceptionFunctionError::InvalidDataFieldContent);
        }

        Ok(Self { multiplexer_access_point_channel, reassembly_buffer: ReassemblyBuffer::new(reassembly_buffer), reassembled: false })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.multiplexer_access_point_channel.matches(global_multiplexer_access_point_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn receive<'a>(&'a mut self, frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> Result<Option<MultiplexerAccessPointAccessIndication<&'a [u8]>>, MultiplexerAccessPointReceptionFunctionError> {
        match self.reassemble(frame_data_unit_indication) {
            Ok(Some(service_data_unit_location)) => Ok(Some(self.indication(service_data_unit_location, frame_data_unit_indication))),
            Ok(None) => Ok(None),
            Err(multiplexer_access_point_reception_function_error) => Err(multiplexer_access_point_reception_function_error),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    pub(crate) fn reassemble<'a>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> Result<Option<ServiceDataUnitLocation<'a>>, MultiplexerAccessPointReceptionFunctionError> {
        if self.reassembled {
            self.reassembly_buffer.reset();
            self.reassembled = false;
        }

        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return Err(MultiplexerAccessPointReceptionFunctionError::UnmanagedServiceAccessPoint),
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        if !self.multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier) {
            return Err(MultiplexerAccessPointReceptionFunctionError::UnmanagedServiceAccessPoint);
        }

        let maximum_multiplexer_access_point_service_data_unit_length = match self.multiplexer_access_point_channel.segmentation {
            Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length } => maximum_multiplexer_access_point_service_data_unit_length,
            Segmentation::Prohibited => 0,
        };

        match segment_header.sequence_flags {
            SequenceFlags::NoSegmentation => {
                self.reassembly_buffer.reset();

                Ok(Some(ServiceDataUnitLocation::FrameDataUnit(frame_data_unit_indication.user_data)))
            },
            SequenceFlags::FirstPortion => {
                self.reassembly_buffer.reset();

                if !self.reassembly_buffer.append(frame_data_unit_indication.user_data, maximum_multiplexer_access_point_service_data_unit_length) {
                    return Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                Ok(None)
            },
            SequenceFlags::ContinuingPortion | SequenceFlags::LastPortion if !self.reassembly_buffer.in_progress() => Ok(None),
            SequenceFlags::ContinuingPortion => {
                if !self.reassembly_buffer.append(frame_data_unit_indication.user_data, maximum_multiplexer_access_point_service_data_unit_length) {
                    return Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                Ok(None)
            },
            SequenceFlags::LastPortion => {
                if !self.reassembly_buffer.append(frame_data_unit_indication.user_data, maximum_multiplexer_access_point_service_data_unit_length) {
                    return Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                self.reassembled = true;

                Ok(Some(ServiceDataUnitLocation::ReassemblyBuffer))
            },
        }
    }

    /// CCSDS 232.0-B-4 - 3.5.3.4 MAPA.indication
    pub(crate) fn indication<'a>(&'a self, service_data_unit_location: ServiceDataUnitLocation<'a>, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> MultiplexerAccessPointAccessIndication<&'a [u8]> {
        let multiplexer_access_point_service_data_unit = match service_data_unit_location {
            ServiceDataUnitLocation::FrameDataUnit(user_data) => user_data,
            ServiceDataUnitLocation::ReassemblyBuffer => self.reassembly_buffer.reassembled(),
        };

        MultiplexerAccessPointAccessIndication {
            multiplexer_access_point_service_data_unit,
            global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: frame_data_unit_indication.segment_header.map_or(0, |segment_header| segment_header.multiplexer_access_point_identifier),
            service_type: Some(frame_data_unit_indication.service_type),
            verification_status_code: None,
        }
    }
}

/// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
pub(crate) enum ServiceDataUnitLocation<'a> {
    FrameDataUnit(&'a [u8]),
    ReassemblyBuffer,
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitIndication;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunctionError;
    use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn frame_data_unit_indication(sequence_flags: SequenceFlags, multiplexer_access_point_identifier: u8, user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), segment_header: Some(SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier }), user_data, service_type: ServiceType::SequenceControlled }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut reassembly_buffer = [0u8; 64];
        let channel = multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Prohibited, packet_transfer: PACKET_TRANSFER }, 25, None);

        assert!(matches!(MultiplexerAccessPointReceptionFunction::new(channel, &mut reassembly_buffer), Err(MultiplexerAccessPointReceptionFunctionError::InvalidDataFieldContent)));
    }

    #[test]
    fn delivers_and_reassembles_multiplexer_access_point_service_data_units() {
        let mut reassembly_buffer = [0u8; 64];
        let channel = multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None);

        let mut function = match MultiplexerAccessPointReceptionFunction::new(channel, &mut reassembly_buffer) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        };

        match function.receive(&frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &[1, 2])) {
            Ok(Some(indication)) => assert_eq!(indication.multiplexer_access_point_service_data_unit, &[1, 2]),
            other => panic!("{:?}", other.map(|indication| indication.is_some())),
        }

        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::ContinuingPortion, 6, &[9])), Ok(None)));
        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::FirstPortion, 6, &[3, 4])), Ok(None)));
        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::ContinuingPortion, 6, &[5])), Ok(None)));

        match function.receive(&frame_data_unit_indication(SequenceFlags::LastPortion, 6, &[6])) {
            Ok(Some(indication)) => {
                assert_eq!(indication.multiplexer_access_point_service_data_unit, &[3, 4, 5, 6]);
                assert_eq!(indication.multiplexer_access_point_identifier, 6);
                assert_eq!(indication.service_type, Some(ServiceType::SequenceControlled));
            },
            other => panic!("{:?}", other.map(|indication| indication.is_some())),
        }

        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::LastPortion, 6, &[7])), Ok(None)));
    }

    #[test]
    fn rejects_invalid_frame_data_units() {
        let mut reassembly_buffer = [0u8; 4];
        let channel = multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None);

        let mut function = match MultiplexerAccessPointReceptionFunction::new(channel, &mut reassembly_buffer) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        };

        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &[1])), Err(MultiplexerAccessPointReceptionFunctionError::UnmanagedServiceAccessPoint)));
        assert!(matches!(function.receive(&frame_data_unit_indication(SequenceFlags::FirstPortion, 6, &[1, 2, 3, 4, 5])), Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength)));
    }
}
