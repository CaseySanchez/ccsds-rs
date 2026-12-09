use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::PacketLengthField;
use crate::function::Packets;
use crate::function::ReassemblyBuffer;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
use crate::service_data_unit::packet::packet::Packet;

pub use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
pub struct MultiplexerAccessPointPacketExtractionFunction<'p, 'b> {
    reassembly_buffers: &'p mut [ReassemblyBuffer<'b>],
}

/// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
enum Extraction {
    Discard,
    Reassembling,
    Packets,
    Reassembled,
}

impl<'p, 'b> MultiplexerAccessPointPacketExtractionFunction<'p, 'b> {
    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    pub fn new(reassembly_buffers: &'p mut [ReassemblyBuffer<'b>]) -> Self {
        Self { reassembly_buffers }
    }

    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    pub fn multiplexer_access_point_packet_extraction_function_sync<Length, User, UserError>(&mut self, packet_length_field: &Length, multiplexer_access_point_channel: &MultiplexerAccessPointChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), MultiplexerAccessPointPacketExtractionFunctionError<UserError>>
    where
        Length: PacketLengthField,
        User: for<'x> SyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>,
    {
        let (blocking, packet_transfer) = match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { blocking, packet_transfer } => (blocking, packet_transfer),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => return Ok(()),
        };

        let index = match self.reassembly_buffer(frame_data_unit_indication) {
            Ok(Some(index)) => index,
            Ok(None) => return Ok(()),
            Err(multiplexer_access_point_packet_extraction_function_error) => return Err(multiplexer_access_point_packet_extraction_function_error),
        };

        if self.interrupted(index, frame_data_unit_indication) {
            if packet_transfer.incomplete_packets_required
                && let Some(multiplexer_access_point_packet_indication) = indication(packet_length_field, self.reassembly_buffers[index].reassembled(), false, frame_data_unit_indication, &packet_transfer)
                && let Err(user_error) = user.send(&multiplexer_access_point_packet_indication)
            {
                self.reassembly_buffers[index].reset();

                return Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error));
            }

            self.reassembly_buffers[index].reset();
        }

        let extraction = match self.extraction(index, frame_data_unit_indication, &packet_transfer) {
            Ok(extraction) => extraction,
            Err(multiplexer_access_point_packet_extraction_function_error) => return Err(multiplexer_access_point_packet_extraction_function_error),
        };

        match extraction {
            Extraction::Discard | Extraction::Reassembling => Ok(()),
            Extraction::Packets => {
                for (packet, complete) in Packets::new(frame_data_unit_indication.user_data, blocking, packet_length_field) {
                    if !complete && !packet_transfer.incomplete_packets_required {
                        continue;
                    }

                    if let Some(multiplexer_access_point_packet_indication) = indication(packet_length_field, packet, complete, frame_data_unit_indication, &packet_transfer)
                        && let Err(user_error) = user.send(&multiplexer_access_point_packet_indication)
                    {
                        return Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error));
                    }
                }

                Ok(())
            },
            Extraction::Reassembled => {
                let result = match indication(packet_length_field, self.reassembly_buffers[index].reassembled(), true, frame_data_unit_indication, &packet_transfer) {
                    Some(multiplexer_access_point_packet_indication) => user.send(&multiplexer_access_point_packet_indication),
                    None => Ok(()),
                };

                self.reassembly_buffers[index].reset();

                match result {
                    Ok(()) => Ok(()),
                    Err(user_error) => Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error)),
                }
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    pub async fn multiplexer_access_point_packet_extraction_function_async<Length, User, UserError>(&mut self, packet_length_field: &Length, multiplexer_access_point_channel: &MultiplexerAccessPointChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), MultiplexerAccessPointPacketExtractionFunctionError<UserError>>
    where
        Length: PacketLengthField,
        User: for<'x> AsyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>,
    {
        let (blocking, packet_transfer) = match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { blocking, packet_transfer } => (blocking, packet_transfer),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => return Ok(()),
        };

        let index = match self.reassembly_buffer(frame_data_unit_indication) {
            Ok(Some(index)) => index,
            Ok(None) => return Ok(()),
            Err(multiplexer_access_point_packet_extraction_function_error) => return Err(multiplexer_access_point_packet_extraction_function_error),
        };

        if self.interrupted(index, frame_data_unit_indication) {
            if packet_transfer.incomplete_packets_required
                && let Some(multiplexer_access_point_packet_indication) = indication(packet_length_field, self.reassembly_buffers[index].reassembled(), false, frame_data_unit_indication, &packet_transfer)
                && let Err(user_error) = user.send(&multiplexer_access_point_packet_indication).await
            {
                self.reassembly_buffers[index].reset();

                return Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error));
            }

            self.reassembly_buffers[index].reset();
        }

        let extraction = match self.extraction(index, frame_data_unit_indication, &packet_transfer) {
            Ok(extraction) => extraction,
            Err(multiplexer_access_point_packet_extraction_function_error) => return Err(multiplexer_access_point_packet_extraction_function_error),
        };

        match extraction {
            Extraction::Discard | Extraction::Reassembling => Ok(()),
            Extraction::Packets => {
                for (packet, complete) in Packets::new(frame_data_unit_indication.user_data, blocking, packet_length_field) {
                    if !complete && !packet_transfer.incomplete_packets_required {
                        continue;
                    }

                    if let Some(multiplexer_access_point_packet_indication) = indication(packet_length_field, packet, complete, frame_data_unit_indication, &packet_transfer)
                        && let Err(user_error) = user.send(&multiplexer_access_point_packet_indication).await
                    {
                        return Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error));
                    }
                }

                Ok(())
            },
            Extraction::Reassembled => {
                let result = match indication(packet_length_field, self.reassembly_buffers[index].reassembled(), true, frame_data_unit_indication, &packet_transfer) {
                    Some(multiplexer_access_point_packet_indication) => user.send(&multiplexer_access_point_packet_indication).await,
                    None => Ok(()),
                };

                self.reassembly_buffers[index].reset();

                match result {
                    Ok(()) => Ok(()),
                    Err(user_error) => Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(user_error)),
                }
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1.2 MAP Packet Extraction Function
    fn reassembly_buffer<UserError>(&self, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> Result<Option<usize>, MultiplexerAccessPointPacketExtractionFunctionError<UserError>> {
        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return Ok(None),
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        match self.reassembly_buffers.iter().position(|reassembly_buffer| reassembly_buffer.global_multiplexer_access_point_identifier == global_multiplexer_access_point_identifier) {
            Some(index) => Ok(Some(index)),
            None => Err(MultiplexerAccessPointPacketExtractionFunctionError::ReassemblyBufferUnavailable),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1.5 MAP Packet Extraction Function
    fn interrupted(&self, index: usize, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> bool {
        let starts_packet = matches!(frame_data_unit_indication.segment_header.map(|segment_header| segment_header.sequence_flags), Some(SequenceFlags::NoSegmentation | SequenceFlags::FirstPortion));

        starts_packet && self.reassembly_buffers[index].in_progress()
    }

    /// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
    fn extraction<UserError>(&mut self, index: usize, frame_data_unit_indication: &FrameDataUnitIndication<'_>, packet_transfer: &PacketTransferManagedParameters<'_>) -> Result<Extraction, MultiplexerAccessPointPacketExtractionFunctionError<UserError>> {
        let sequence_flags = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header.sequence_flags,
            None => return Ok(Extraction::Discard),
        };

        let reassembly_buffer = &mut self.reassembly_buffers[index];

        match sequence_flags {
            SequenceFlags::NoSegmentation => Ok(Extraction::Packets),
            SequenceFlags::ContinuingPortion | SequenceFlags::LastPortion if !reassembly_buffer.in_progress() => Ok(Extraction::Discard),
            _ => {
                if !reassembly_buffer.append(frame_data_unit_indication.user_data, packet_transfer.maximum_packet_length) {
                    return Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidPacketLength);
                }

                if sequence_flags == SequenceFlags::LastPortion { Ok(Extraction::Reassembled) } else { Ok(Extraction::Reassembling) }
            },
        }
    }
}

/// CCSDS 232.0-B-4 - 3.3.3.4 MAPP.indication
fn indication<'x, Length: PacketLengthField>(packet_length_field: &Length, packet: &'x [u8], complete: bool, frame_data_unit_indication: &FrameDataUnitIndication<'_>, packet_transfer: &PacketTransferManagedParameters<'_>) -> Option<MultiplexerAccessPointPacketIndication<'x>> {
    let segment_header = match frame_data_unit_indication.segment_header {
        Some(segment_header) => segment_header,
        None => return None,
    };

    let packet_version_number = match packet_length_field.packet_version_number(packet) {
        Some(packet_version_number) if packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) => packet_version_number,
        _ => return None,
    };

    let packet_quality_indicator = match (packet_transfer.incomplete_packets_required, complete) {
        (true, true) => Some(PacketQualityIndicator::Complete),
        (true, false) => Some(PacketQualityIndicator::Partial),
        (false, _) => None,
    };

    Some(MultiplexerAccessPointPacketIndication {
        packet: Packet::new(packet),
        global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
        multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier,
        packet_version_number,
        service_type: Some(frame_data_unit_indication.service_type),
        packet_quality_indicator,
        verification_status_code: None,
    })
}

#[cfg(test)]
mod test {
    use crate::function::ReassemblyBuffer;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::test::FailingUser;
    use crate::function::test::Indication;
    use crate::function::test::Recorder;
    use crate::function::test::SpacePacketLengthField;
    use crate::function::test::block_on;
    use crate::function::test::global_multiplexer_access_point_identifier;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::space_packet;
    use crate::function::test::versioned_space_packet;
    use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
    use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn frame_data_unit_indication(sequence_flags: SequenceFlags, multiplexer_access_point_identifier: u8, user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), segment_header: Some(SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier }), user_data, service_type: ServiceType::SequenceControlled }
    }

    #[test]
    fn extracts_and_reassembles_packets() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; 64];
        let mut reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 5), &mut buffer)];
        let mut multiplexer_access_point_packet_extraction = MultiplexerAccessPointPacketExtractionFunction::new(&mut reassembly_buffers);
        let mut recorder = Recorder::new();
        let first = space_packet::<8>(0x11);
        let second = space_packet::<7>(0x22);
        let invalid = versioned_space_packet::<7>(7, 0xF0);
        let segmented = space_packet::<20>(0x33);
        let mut blocked = [0u8; 22];
        let first_start = 0usize;
        let first_end = first.len();
        let second_start = first_end;
        let second_end = second_start + second.len();
        let invalid_start = second_end;
        let invalid_end = invalid_start + invalid.len();
        let first_portion_start = 0usize;
        let first_portion_end = 8usize;
        let last_portion_start = first_portion_end;
        let last_portion_end = segmented.len();

        blocked[first_start..first_end].copy_from_slice(&first);
        blocked[second_start..second_end].copy_from_slice(&second);
        blocked[invalid_start..invalid_end].copy_from_slice(&invalid);

        let frame_data_unit_indications = [
            frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &blocked),
            frame_data_unit_indication(SequenceFlags::ContinuingPortion, 5, &segmented[last_portion_start..last_portion_end]),
            frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &segmented[first_portion_start..first_portion_end]),
            frame_data_unit_indication(SequenceFlags::LastPortion, 5, &segmented[last_portion_start..last_portion_end]),
        ];

        for (index, frame_data_unit_indication) in frame_data_unit_indications.iter().enumerate() {
            let result = if index % 2 == 0 { multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], frame_data_unit_indication, &mut recorder) } else { block_on(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_async(&SpacePacketLengthField, &multiplexer_access_point_channels[0], frame_data_unit_indication, &mut recorder)) };

            assert_eq!(result, Ok(()));
        }

        let mut records = recorder.find(Indication::MultiplexerAccessPointPacket);

        for packet in [first.as_slice(), second.as_slice(), segmented.as_slice()] {
            match records.next() {
                Some(record) => {
                    assert_eq!(record.data(), packet);
                    assert_eq!(record.multiplexer_access_point_identifier, Some(5));
                    assert_eq!(record.packet_quality_indicator, None);
                },
                None => panic!("missing packet indication"),
            }
        }

        assert_eq!(records.next(), None);
    }

    #[test]
    fn delivers_incomplete_packets_when_required() {
        const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];

        let mut multiplexer_access_point_channels = multiplexer_access_point_channels();

        multiplexer_access_point_channels[0].data_field_content = MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: true } };

        let mut buffer = [0u8; 64];
        let mut reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 5), &mut buffer)];
        let mut multiplexer_access_point_packet_extraction = MultiplexerAccessPointPacketExtractionFunction::new(&mut reassembly_buffers);
        let mut recorder = Recorder::new();
        let packet = space_packet::<20>(0x11);
        let complete = space_packet::<7>(0x22);
        let portion_start = 0usize;
        let portion_end = 8usize;

        let frame_data_unit_indications = [frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &packet[portion_start..portion_end]), frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &complete), frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &packet[portion_start..portion_end])];

        for frame_data_unit_indication in frame_data_unit_indications.iter() {
            assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], frame_data_unit_indication, &mut recorder), Ok(()));
        }

        let quality: [(&[u8], PacketQualityIndicator); 3] = [(&packet[portion_start..portion_end], PacketQualityIndicator::Partial), (&complete, PacketQualityIndicator::Complete), (&packet[portion_start..portion_end], PacketQualityIndicator::Partial)];

        assert_eq!(recorder.count, quality.len());

        for (record, (data, packet_quality_indicator)) in recorder.find(Indication::MultiplexerAccessPointPacket).zip(quality) {
            assert_eq!(record.data(), data);
            assert_eq!(record.packet_quality_indicator, Some(packet_quality_indicator));
        }
    }

    #[test]
    fn rejects_unavailable_buffers_and_invalid_lengths() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; 64];
        let mut reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 5), &mut buffer)];
        let mut multiplexer_access_point_packet_extraction = MultiplexerAccessPointPacketExtractionFunction::new(&mut reassembly_buffers);
        let mut recorder = Recorder::new();
        let portion = [0x08u8; 40];
        let packet = space_packet::<7>(0x11);

        assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &packet), &mut recorder), Err(MultiplexerAccessPointPacketExtractionFunctionError::ReassemblyBufferUnavailable));
        assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], &frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &portion), &mut recorder), Ok(()));
        assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], &frame_data_unit_indication(SequenceFlags::LastPortion, 5, &portion), &mut recorder), Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidPacketLength));
        assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[0], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &packet), &mut FailingUser), Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(())));
        assert_eq!(block_on(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_async(&SpacePacketLengthField, &multiplexer_access_point_channels[0], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &packet), &mut FailingUser)), Err(MultiplexerAccessPointPacketExtractionFunctionError::UserError(())));
        assert_eq!(multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&SpacePacketLengthField, &multiplexer_access_point_channels[1], &frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &packet), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 0);
        assert_eq!(PACKET_TRANSFER.maximum_packet_length, 64);
    }
}
