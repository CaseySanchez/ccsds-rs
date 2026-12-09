use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::PacketLengthField;
use crate::function::Packets;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
use crate::service::PacketQualityIndicator;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::packet::packet::Packet;

pub use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
pub fn virtual_channel_packet_extraction_function_sync<Length, User, UserError>(packet_length_field: &Length, virtual_channel: &VirtualChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), VirtualChannelPacketExtractionFunctionError<UserError>>
where
    Length: PacketLengthField,
    User: for<'x> SyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>,
{
    let (blocking, packet_transfer) = match virtual_channel.presence_of_segment_header {
        PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking, packet_transfer }, .. } => (blocking, packet_transfer),
        _ => return Ok(()),
    };

    for (packet, complete) in Packets::new(frame_data_unit_indication.user_data, blocking, packet_length_field) {
        if !complete && !packet_transfer.incomplete_packets_required {
            continue;
        }

        if let Some(virtual_channel_packet_indication) = indication(packet_length_field, packet, complete, frame_data_unit_indication, &packet_transfer)
            && let Err(user_error) = user.send(&virtual_channel_packet_indication)
        {
            return Err(VirtualChannelPacketExtractionFunctionError::UserError(user_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
pub async fn virtual_channel_packet_extraction_function_async<Length, User, UserError>(packet_length_field: &Length, virtual_channel: &VirtualChannelManagedParameters<'_>, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), VirtualChannelPacketExtractionFunctionError<UserError>>
where
    Length: PacketLengthField,
    User: for<'x> AsyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>,
{
    let (blocking, packet_transfer) = match virtual_channel.presence_of_segment_header {
        PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking, packet_transfer }, .. } => (blocking, packet_transfer),
        _ => return Ok(()),
    };

    for (packet, complete) in Packets::new(frame_data_unit_indication.user_data, blocking, packet_length_field) {
        if !complete && !packet_transfer.incomplete_packets_required {
            continue;
        }

        if let Some(virtual_channel_packet_indication) = indication(packet_length_field, packet, complete, frame_data_unit_indication, &packet_transfer)
            && let Err(user_error) = user.send(&virtual_channel_packet_indication).await
        {
            return Err(VirtualChannelPacketExtractionFunctionError::UserError(user_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 3.4.3.4 VCP.indication
fn indication<'x, Length: PacketLengthField>(packet_length_field: &Length, packet: &'x [u8], complete: bool, frame_data_unit_indication: &FrameDataUnitIndication<'_>, packet_transfer: &PacketTransferManagedParameters<'_>) -> Option<VirtualChannelPacketIndication<'x>> {
    let packet_version_number = match packet_length_field.packet_version_number(packet) {
        Some(packet_version_number) if packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) => packet_version_number,
        _ => return None,
    };

    let packet_quality_indicator = match (packet_transfer.incomplete_packets_required, complete) {
        (true, true) => Some(PacketQualityIndicator::Complete),
        (true, false) => Some(PacketQualityIndicator::Partial),
        (false, _) => None,
    };

    Some(VirtualChannelPacketIndication {
        packet: Packet::new(packet),
        global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
        packet_version_number,
        service_type: Some(frame_data_unit_indication.service_type),
        packet_quality_indicator,
        verification_status_code: None,
    })
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::test::FailingUser;
    use crate::function::test::Indication;
    use crate::function::test::Recorder;
    use crate::function::test::SpacePacketLengthField;
    use crate::function::test::block_on;
    use crate::function::test::space_packet;
    use crate::function::test::versioned_space_packet;
    use crate::function::test::virtual_channels;
    use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function_async;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function_sync;
    use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];

    fn frame_data_unit_indication(user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 2), segment_header: None, user_data, service_type: ServiceType::Expedited }
    }

    #[test]
    fn extracts_packets() {
        let mut virtual_channels = virtual_channels();
        let first = space_packet::<8>(0x11);
        let invalid = versioned_space_packet::<7>(7, 0xF0);
        let mut user_data = [0u8; 18];
        let first_start = 0usize;
        let first_end = first.len();
        let invalid_start = first_end;
        let invalid_end = invalid_start + invalid.len();
        let partial_start = invalid_end;
        let partial_end = user_data.len();
        let mut recorder = Recorder::new();

        user_data[first_start..first_end].copy_from_slice(&first);
        user_data[invalid_start..invalid_end].copy_from_slice(&invalid);

        assert_eq!(virtual_channel_packet_extraction_function_sync(&SpacePacketLengthField, &virtual_channels[1], &frame_data_unit_indication(&user_data), &mut recorder), Ok(()));
        assert_eq!(block_on(virtual_channel_packet_extraction_function_async(&SpacePacketLengthField, &virtual_channels[2], &frame_data_unit_indication(&user_data), &mut recorder)), Ok(()));

        virtual_channels[1].presence_of_segment_header = PresenceOfSegmentHeader::Absent {
            data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: true } },
            space_data_link_security: None,
        };

        assert_eq!(block_on(virtual_channel_packet_extraction_function_async(&SpacePacketLengthField, &virtual_channels[1], &frame_data_unit_indication(&user_data), &mut recorder)), Ok(()));

        let expected: [(&[u8], Option<PacketQualityIndicator>); 3] = [(&first, None), (&first, Some(PacketQualityIndicator::Complete)), (&user_data[partial_start..partial_end], Some(PacketQualityIndicator::Partial))];

        assert_eq!(recorder.count, expected.len());

        for (record, (data, packet_quality_indicator)) in recorder.find(Indication::VirtualChannelPacket).zip(expected) {
            assert_eq!(record.data(), data);
            assert_eq!(record.virtual_channel_identifier, Some(2));
            assert_eq!(record.service_type, Some(ServiceType::Expedited));
            assert_eq!(record.packet_quality_indicator, packet_quality_indicator);
        }
    }

    #[test]
    fn returns_user_errors() {
        let virtual_channels = virtual_channels();
        let packet = space_packet::<7>(0x11);

        assert_eq!(virtual_channel_packet_extraction_function_sync(&SpacePacketLengthField, &virtual_channels[1], &frame_data_unit_indication(&packet), &mut FailingUser), Err(VirtualChannelPacketExtractionFunctionError::UserError(())));
        assert_eq!(block_on(virtual_channel_packet_extraction_function_async(&SpacePacketLengthField, &virtual_channels[1], &frame_data_unit_indication(&packet), &mut FailingUser)), Err(VirtualChannelPacketExtractionFunctionError::UserError(())));
    }
}
