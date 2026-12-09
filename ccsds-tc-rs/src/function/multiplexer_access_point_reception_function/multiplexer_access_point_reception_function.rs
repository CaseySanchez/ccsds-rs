use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ReassemblyBuffer;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::Segmentation;
use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

pub use crate::function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
pub struct MultiplexerAccessPointReceptionFunction<'p, 'b> {
    reassembly_buffers: &'p mut [ReassemblyBuffer<'b>],
}

/// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
enum Reception {
    Discard,
    Reassembling,
    Complete,
    Reassembled,
}

impl<'p, 'b> MultiplexerAccessPointReceptionFunction<'p, 'b> {
    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn new(reassembly_buffers: &'p mut [ReassemblyBuffer<'b>]) -> Self {
        Self { reassembly_buffers }
    }

    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn multiplexer_access_point_reception_function_sync<User, UserError>(&mut self, multiplexer_access_point_channel: &MultiplexerAccessPointChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), MultiplexerAccessPointReceptionFunctionError<UserError>>
    where
        User: for<'x> SyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>,
    {
        let (reception, index) = match self.reception(multiplexer_access_point_channel, frame_data_unit_indication) {
            Ok(reception) => reception,
            Err(multiplexer_access_point_reception_function_error) => return Err(multiplexer_access_point_reception_function_error),
        };

        let result = match reception {
            Reception::Discard | Reception::Reassembling => return Ok(()),
            Reception::Complete => user.send(&indication(frame_data_unit_indication.user_data, frame_data_unit_indication)),
            Reception::Reassembled => user.send(&indication(self.reassembly_buffers[index].reassembled(), frame_data_unit_indication)),
        };

        self.reassembly_buffers[index].reset();

        match result {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MultiplexerAccessPointReceptionFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub async fn multiplexer_access_point_reception_function_async<User, UserError>(&mut self, multiplexer_access_point_channel: &MultiplexerAccessPointChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), MultiplexerAccessPointReceptionFunctionError<UserError>>
    where
        User: for<'x> AsyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>,
    {
        let (reception, index) = match self.reception(multiplexer_access_point_channel, frame_data_unit_indication) {
            Ok(reception) => reception,
            Err(multiplexer_access_point_reception_function_error) => return Err(multiplexer_access_point_reception_function_error),
        };

        let result = match reception {
            Reception::Discard | Reception::Reassembling => return Ok(()),
            Reception::Complete => user.send(&indication(frame_data_unit_indication.user_data, frame_data_unit_indication)).await,
            Reception::Reassembled => user.send(&indication(self.reassembly_buffers[index].reassembled(), frame_data_unit_indication)).await,
        };

        self.reassembly_buffers[index].reset();

        match result {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MultiplexerAccessPointReceptionFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    fn reception<UserError>(&mut self, multiplexer_access_point_channel: &MultiplexerAccessPointChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> Result<(Reception, usize), MultiplexerAccessPointReceptionFunctionError<UserError>> {
        if multiplexer_access_point_channel.data_field_content != MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit {
            return Ok((Reception::Discard, 0));
        }

        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return Ok((Reception::Discard, 0)),
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        let index = match self.reassembly_buffers.iter().position(|reassembly_buffer| reassembly_buffer.global_multiplexer_access_point_identifier == global_multiplexer_access_point_identifier) {
            Some(index) => index,
            None => return Err(MultiplexerAccessPointReceptionFunctionError::ReassemblyBufferUnavailable),
        };

        let maximum_multiplexer_access_point_service_data_unit_length = match multiplexer_access_point_channel.segmentation {
            Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length } => maximum_multiplexer_access_point_service_data_unit_length,
            Segmentation::Prohibited => 0,
        };

        let reassembly_buffer = &mut self.reassembly_buffers[index];

        match segment_header.sequence_flags {
            SequenceFlags::NoSegmentation => {
                reassembly_buffer.reset();

                Ok((Reception::Complete, index))
            },
            SequenceFlags::FirstPortion => {
                reassembly_buffer.reset();

                if !reassembly_buffer.append(frame_data_unit_indication.user_data, maximum_multiplexer_access_point_service_data_unit_length) {
                    return Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                Ok((Reception::Reassembling, index))
            },
            SequenceFlags::ContinuingPortion | SequenceFlags::LastPortion if !reassembly_buffer.in_progress() => Ok((Reception::Discard, index)),
            SequenceFlags::ContinuingPortion | SequenceFlags::LastPortion => {
                if !reassembly_buffer.append(frame_data_unit_indication.user_data, maximum_multiplexer_access_point_service_data_unit_length) {
                    return Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
                }

                if segment_header.sequence_flags == SequenceFlags::LastPortion { Ok((Reception::Reassembled, index)) } else { Ok((Reception::Reassembling, index)) }
            },
        }
    }
}

/// CCSDS 232.0-B-4 - 3.5.3.4 MAPA.indication
fn indication<'x>(multiplexer_access_point_service_data_unit: &'x [u8], frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> MultiplexerAccessPointAccessIndication<'x> {
    MultiplexerAccessPointAccessIndication {
        multiplexer_access_point_service_data_unit: MultiplexerAccessPointServiceDataUnit::new(multiplexer_access_point_service_data_unit),
        global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
        multiplexer_access_point_identifier: frame_data_unit_indication.segment_header.map_or(0, |segment_header| segment_header.multiplexer_access_point_identifier),
        service_type: Some(frame_data_unit_indication.service_type),
        verification_status_code: None,
    }
}

#[cfg(test)]
mod test {
    use crate::function::ReassemblyBuffer;
    use crate::function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunctionError;
    use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
    use crate::function::test::FailingUser;
    use crate::function::test::Indication;
    use crate::function::test::Recorder;
    use crate::function::test::block_on;
    use crate::function::test::global_multiplexer_access_point_identifier;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
    use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn frame_data_unit_indication(sequence_flags: SequenceFlags, multiplexer_access_point_identifier: u8, user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), segment_header: Some(SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier }), user_data, service_type: ServiceType::SequenceControlled }
    }

    #[test]
    fn reassembles_multiplexer_access_point_service_data_units() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; 64];
        let mut reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 6), &mut buffer)];
        let mut multiplexer_access_point_reception = MultiplexerAccessPointReceptionFunction::new(&mut reassembly_buffers);
        let mut recorder = Recorder::new();

        let frame_data_unit_indications = [
            frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &[1, 2]),
            frame_data_unit_indication(SequenceFlags::LastPortion, 6, &[9]),
            frame_data_unit_indication(SequenceFlags::FirstPortion, 6, &[3]),
            frame_data_unit_indication(SequenceFlags::ContinuingPortion, 6, &[4]),
            frame_data_unit_indication(SequenceFlags::LastPortion, 6, &[5]),
        ];

        for (index, frame_data_unit_indication) in frame_data_unit_indications.iter().enumerate() {
            let result = if index % 2 == 0 { multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(&multiplexer_access_point_channels[1], frame_data_unit_indication, &mut recorder) } else { block_on(multiplexer_access_point_reception.multiplexer_access_point_reception_function_async(&multiplexer_access_point_channels[1], frame_data_unit_indication, &mut recorder)) };

            assert_eq!(result, Ok(()));
        }

        let mut records = recorder.find(Indication::MultiplexerAccessPointAccess);

        for data in [[1u8, 2].as_slice(), [3u8, 4, 5].as_slice()] {
            match records.next() {
                Some(record) => {
                    assert_eq!(record.data(), data);
                    assert_eq!(record.multiplexer_access_point_identifier, Some(6));
                    assert_eq!(record.service_type, Some(ServiceType::SequenceControlled));
                },
                None => panic!("missing MAP_SDU indication"),
            }
        }

        assert_eq!(records.next(), None);
    }

    #[test]
    fn rejects_unavailable_buffers_and_invalid_lengths() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; 64];
        let mut reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 6), &mut buffer)];
        let mut multiplexer_access_point_reception = MultiplexerAccessPointReceptionFunction::new(&mut reassembly_buffers);
        let mut recorder = Recorder::new();
        let portion = [0u8; 40];

        assert_eq!(multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(&multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &[1]), &mut recorder), Err(MultiplexerAccessPointReceptionFunctionError::ReassemblyBufferUnavailable));
        assert_eq!(multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(&multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::FirstPortion, 6, &portion), &mut recorder), Ok(()));
        assert_eq!(multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(&multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::LastPortion, 6, &portion), &mut recorder), Err(MultiplexerAccessPointReceptionFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength));
        assert_eq!(multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(&multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &[1]), &mut FailingUser), Err(MultiplexerAccessPointReceptionFunctionError::UserError(())));
        assert_eq!(block_on(multiplexer_access_point_reception.multiplexer_access_point_reception_function_async(&multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &[1]), &mut FailingUser)), Err(MultiplexerAccessPointReceptionFunctionError::UserError(())));
        assert_eq!(recorder.count, 0);
    }
}
