use core::mem::take;

pub use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameType;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_primary_header;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;

/// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllFramesReceptionFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channels: &'c [MasterChannelManagedParameters<'c>],
    virtual_channels: &'c [VirtualChannelManagedParameters<'c>],
}

impl<'c> AllFramesReceptionFunction<'c> {
    /// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channels: &'c [MasterChannelManagedParameters<'c>], virtual_channels: &'c [VirtualChannelManagedParameters<'c>]) -> Result<Self, AllFramesReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for master_channel in master_channels {
            if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
                return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        for virtual_channel in virtual_channels {
            let master_channel = match master_channels.iter().find(|master_channel| master_channel.spacecraft_identifier == virtual_channel.spacecraft_identifier) {
                Some(master_channel) => master_channel,
                None => return Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier),
            };

            if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel, master_channel) {
                return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        Ok(Self { physical_channel, master_channels, virtual_channels })
    }

    /// CCSDS 732.1-B-3 - 5.2 Managed Parameters for a Physical Channel
    pub fn physical_channel(&self) -> PhysicalChannelManagedParameters<'c> {
        self.physical_channel
    }

    /// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
    pub fn receive<'a>(&self, data: &'a mut [u8]) -> ReceivedTransferFrames<'c, 'a> {
        ReceivedTransferFrames { all_frames_reception_function: *self, data }
    }

    /// CCSDS 732.1-B-3 - 4.3.11.1.4 General
    pub fn insert_service_data_unit<'a>(&self, transfer_frame: &'a [u8]) -> Option<&'a [u8]> {
        if self.physical_channel.physical_channel_transfer_frame_type != TransferFrameType::FixedLength {
            return None;
        }

        let insert_zone_length = match self.physical_channel.insert_zone_length() {
            Some(insert_zone_length) => insert_zone_length,
            None => return None,
        };

        let transfer_frame_insert_zone_start = match transfer_frame_primary_header(transfer_frame) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.buffer().len(),
            Err(_) => return None,
        };

        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + insert_zone_length;

        transfer_frame.get(transfer_frame_insert_zone_start..transfer_frame_insert_zone_end)
    }

    /// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
    fn virtual_channel(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Option<&'c VirtualChannelManagedParameters<'c>> {
        let virtual_channels = self.virtual_channels;

        virtual_channels.iter().find(|virtual_channel| virtual_channel.matches(global_virtual_channel_identifier))
    }

    /// CCSDS 732.1-B-3 - 4.3.11.2 Frame Delimiting and Fill Data Removal Procedure
    fn frame_delimiting_and_fill_data_removal_procedure(&self, data: &[u8]) -> Option<usize> {
        if self.physical_channel.physical_channel_transfer_frame_type == TransferFrameType::FixedLength {
            return if data.len() >= self.physical_channel.transfer_frame_length { Some(self.physical_channel.transfer_frame_length) } else { None };
        }

        let transfer_frame_address = match transfer_frame_address(data) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return None,
        };

        let transfer_frame_length = match transfer_frame_address.end_of_frame_primary_header_flag {
            EndOfFramePrimaryHeaderFlag::Truncated => match self.virtual_channel(&transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier) {
                Some(virtual_channel) => match virtual_channel.truncated_transfer_frame_length {
                    Some(truncated_transfer_frame_length) => truncated_transfer_frame_length,
                    None => return None,
                },
                None => return None,
            },
            EndOfFramePrimaryHeaderFlag::NotTruncated => match transfer_frame_primary_header(data) {
                Ok(transfer_frame_primary_header) => usize::from(transfer_frame_primary_header.frame_length()) + 1,
                Err(_) => return None,
            },
        };

        if transfer_frame_length > data.len() {
            return None;
        }

        Some(transfer_frame_length)
    }

    /// CCSDS 732.1-B-3 - 4.3.11.3 USLP Frame Validation Check Procedure
    fn uslp_frame_validation_check_procedure(&self, transfer_frame: &[u8]) -> Result<(), AllFramesReceptionFunctionError> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let truncated_transfer_frame_primary_header = match transfer_frame.get(truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end) {
            Some(truncated_transfer_frame_primary_header) => match TruncatedTransferFramePrimaryHeader::new(truncated_transfer_frame_primary_header) {
                Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
                Err(truncated_transfer_frame_primary_header_error) => return Err(AllFramesReceptionFunctionError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error)),
            },
            None => return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader),
        };

        if truncated_transfer_frame_primary_header.transfer_frame_version_number() != self.physical_channel.transfer_frame_version_number {
            return Err(AllFramesReceptionFunctionError::UnexpectedTransferFrameVersionNumber);
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier::from_truncated_transfer_frame_primary_header(&truncated_transfer_frame_primary_header);

        let master_channel = match self.master_channels.iter().find(|master_channel| master_channel.master_channel_identifier() == global_virtual_channel_identifier.master_channel_identifier) {
            Some(master_channel) => master_channel,
            None => return Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier),
        };

        if !master_channel.valid_virtual_channel_identifier(global_virtual_channel_identifier.virtual_channel_identifier) {
            return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader);
        }

        let virtual_channel = self.virtual_channel(&global_virtual_channel_identifier);

        if truncated_transfer_frame_primary_header.end_of_frame_primary_header_flag() == EndOfFramePrimaryHeaderFlag::Truncated {
            if let Err(truncated_transfer_frame_primary_header_error) = truncated_transfer_frame_primary_header.validate() {
                return Err(AllFramesReceptionFunctionError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error));
            }

            let truncated_transfer_frame_length = virtual_channel.and_then(|virtual_channel| virtual_channel.truncated_transfer_frame_length);

            if truncated_transfer_frame_length != Some(transfer_frame.len()) {
                return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader);
            }

            return Ok(());
        }

        let transfer_frame_primary_header = match transfer_frame_primary_header(transfer_frame) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.validate() {
            return Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        if usize::from(transfer_frame_primary_header.frame_length()) + 1 != transfer_frame.len() {
            return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader);
        }

        if let Some(virtual_channel) = virtual_channel
            && !consistent_transfer_frame_primary_header(master_channel, virtual_channel, &transfer_frame_primary_header)
        {
            return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader);
        }

        self.frame_error_control_field_check(transfer_frame)
    }

    /// CCSDS 732.1-B-3 - 4.3.11.1.2 General
    fn frame_error_control_field_check(&self, transfer_frame: &[u8]) -> Result<(), AllFramesReceptionFunctionError> {
        if !self.physical_channel.presence_of_frame_error_control {
            return Ok(());
        }

        let uslp_transfer_frame = match UslpTransferFrame::new(transfer_frame, self.physical_channel.insert_zone_length(), self.physical_channel.presence_of_frame_error_control) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(uslp_transfer_frame_error) => return Err(AllFramesReceptionFunctionError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        if uslp_transfer_frame.frame_error_control_field_decoding_procedure() != 0 {
            return Err(AllFramesReceptionFunctionError::FrameErrorControlFieldMismatch);
        }

        Ok(())
    }
}

/// CCSDS 732.1-B-3 - 4.3.11.3.4 USLP Frame Validation Check Procedure
fn consistent_transfer_frame_primary_header(master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'_>, transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> bool {
    if virtual_channel.truncated_transfer_frame_length.is_some() {
        return false;
    }

    let service_type = ServiceType::from(transfer_frame_primary_header.bypass_sequence_control_flag());

    if transfer_frame_primary_header.virtual_channel_frame_count_length() != virtual_channel.virtual_channel_count_length(service_type) {
        return false;
    }

    let operational_control_field_flag = transfer_frame_primary_header.operational_control_field_flag();

    let valid_operational_control_field_flag = match virtual_channel.virtual_channel_transfer_frame_type {
        TransferFrameType::FixedLength => operational_control_field_flag == (master_channel.inclusion_of_operational_control_field_required || virtual_channel.inclusion_of_operational_control_field_required),
        TransferFrameType::VariableLength => !operational_control_field_flag || virtual_channel.inclusion_of_operational_control_field_allowed,
    };

    if !valid_operational_control_field_flag {
        return false;
    }

    let multiplexer_access_point_identifier = transfer_frame_primary_header.multiplexer_access_point_identifier();

    if transfer_frame_primary_header.protocol_control_command_flag() == ProtocolControlCommandFlag::ProtocolControlInformation {
        return multiplexer_access_point_identifier == 0;
    }

    match virtual_channel.data_field_content {
        VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { multiplexer_access_point_channels } => multiplexer_access_point_channels.iter().any(|multiplexer_access_point_channel| multiplexer_access_point_channel.multiplexer_access_point_identifier == multiplexer_access_point_identifier),
        VirtualChannelDataFieldContent::Packets { .. } | VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit { .. } => multiplexer_access_point_identifier == 0,
    }
}

/// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
pub struct ReceivedTransferFrames<'c, 'a> {
    all_frames_reception_function: AllFramesReceptionFunction<'c>,
    data: &'a mut [u8],
}

impl<'a> Iterator for ReceivedTransferFrames<'_, 'a> {
    type Item = Result<&'a mut [u8], AllFramesReceptionFunctionError>;

    /// CCSDS 732.1-B-3 - 4.3.11 All Frames Reception Function
    fn next(&mut self) -> Option<Self::Item> {
        let data = take(&mut self.data);

        let transfer_frame_length = match self.all_frames_reception_function.frame_delimiting_and_fill_data_removal_procedure(data) {
            Some(transfer_frame_length) => transfer_frame_length,
            None => return None,
        };

        let (transfer_frame, remainder) = data.split_at_mut(transfer_frame_length);

        self.data = remainder;

        let checked = match self.all_frames_reception_function.physical_channel.physical_channel_transfer_frame_type {
            TransferFrameType::FixedLength => self.all_frames_reception_function.frame_error_control_field_check(transfer_frame),
            TransferFrameType::VariableLength => self.all_frames_reception_function.uslp_frame_validation_check_procedure(transfer_frame),
        };

        match checked {
            Ok(()) => Some(Ok(transfer_frame)),
            Err(all_frames_reception_function_error) => Some(Err(all_frames_reception_function_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::test::encode_frame_error_control_field;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

    fn transfer_frame(header: [u8; 8]) -> [u8; 13] {
        let mut transfer_frame = [0u8; 13];

        transfer_frame[..8].copy_from_slice(&header);
        transfer_frame[8..11].copy_from_slice(&[0xE0, 0x01, 0x02]);
        encode_frame_error_control_field(&mut transfer_frame);

        transfer_frame
    }

    fn virtual_channels() -> [VirtualChannelManagedParameters<'static>; 2] {
        let mut truncated_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 2, virtual_channel_packets());

        truncated_virtual_channel.truncated_transfer_frame_length = Some(6);

        [virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets()), truncated_virtual_channel]
    }

    fn receive(all_frames_reception_function: &AllFramesReceptionFunction<'_>, data: &mut [u8]) -> Result<usize, AllFramesReceptionFunctionError> {
        match all_frames_reception_function.receive(data).next() {
            Some(Ok(transfer_frame)) => Ok(transfer_frame.len()),
            Some(Err(all_frames_reception_function_error)) => Err(all_frames_reception_function_error),
            None => Ok(0),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];

        assert_eq!(AllFramesReceptionFunction::new(physical_channel(TransferFrameType::VariableLength, 8, false), &master_channels, &[]), Err(AllFramesReceptionFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameLength)));
        assert_eq!(AllFramesReceptionFunction::new(physical_channel(TransferFrameType::FixedLength, 32, false), &master_channels, &[]), Err(AllFramesReceptionFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameType)));
    }

    #[test]
    fn delimits_and_validates_variable_length_transfer_frames() {
        let master_channels: [MasterChannelManagedParameters<'static>; 1] = [master_channel(TransferFrameType::VariableLength, false)];
        let virtual_channels = virtual_channels();

        let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel(TransferFrameType::VariableLength, 32, false), &master_channels, &virtual_channels) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        };

        let first = transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x00]);
        let mut corrupted = transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x01]);
        let truncated = [0xC1, 0x23, 0x40, 0x41, 0xE0, 0x01];
        let mut data = [0x55u8; 40];

        corrupted[9] ^= 0xFF;

        let first_start = 0usize;
        let first_end = first_start + first.len();
        let corrupted_start = first_end;
        let corrupted_end = corrupted_start + corrupted.len();
        let truncated_start = corrupted_end;
        let truncated_end = truncated_start + truncated.len();
        let fill_end = truncated_end + 3;

        data[first_start..first_end].copy_from_slice(&first);
        data[corrupted_start..corrupted_end].copy_from_slice(&corrupted);
        data[truncated_start..truncated_end].copy_from_slice(&truncated);

        let mut transfer_frames = all_frames_reception_function.receive(&mut data[..fill_end]);

        match transfer_frames.next() {
            Some(Ok(transfer_frame)) => assert_eq!(transfer_frame, &first[..]),
            other => panic!("{:?}", other.map(|result| result.map(|_| ()))),
        }

        assert_eq!(transfer_frames.next().map(|result| result.map(|_| ())), Some(Err(AllFramesReceptionFunctionError::FrameErrorControlFieldMismatch)));

        match transfer_frames.next() {
            Some(Ok(transfer_frame)) => assert_eq!(transfer_frame, &truncated[..]),
            other => panic!("{:?}", other.map(|result| result.map(|_| ()))),
        }

        assert!(transfer_frames.next().is_none());
        assert_eq!(all_frames_reception_function.insert_service_data_unit(&first), None);
    }

    #[test]
    fn rejects_inconsistent_transfer_frames() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];
        let virtual_channels = virtual_channels();

        let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel(TransferFrameType::VariableLength, 32, false), &master_channels, &virtual_channels) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        };

        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xD1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x00])), Err(AllFramesReceptionFunctionError::UnexpectedTransferFrameVersionNumber));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x24, 0x40, 0x20, 0x00, 0x0C, 0x81, 0x00])), Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x80, 0x00, 0x0C, 0x81, 0x00])), Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x22, 0x00, 0x0C, 0x81, 0x00])), Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x89, 0x00])), Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0x80, 0x00])), Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0C, 0xA1, 0x00])), Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::InvalidReserveSpares)));
        assert_eq!(receive(&all_frames_reception_function, &mut transfer_frame([0xC1, 0x23, 0x40, 0x20, 0x00, 0x0D, 0x81, 0x00])), Ok(0));
        assert_eq!(receive(&all_frames_reception_function, &mut [0xC1, 0x23, 0x40, 0x61, 0xE0, 0x01]), Ok(0));
    }

    #[test]
    fn receives_fixed_length_transfer_frames() {
        let master_channels = [master_channel(TransferFrameType::FixedLength, false)];

        let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel(TransferFrameType::FixedLength, 16, true), &master_channels, &[]) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        };

        let transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x0F, 0x81, 0x05, 0xAB, 0xCD, 0xE5, 0x01, 0x02, 0x03, 0x09, 0x4A];
        let mut data = [0u8; 20];

        data[..16].copy_from_slice(&transfer_frame);

        let mut transfer_frames = all_frames_reception_function.receive(&mut data);

        match transfer_frames.next() {
            Some(Ok(received_transfer_frame)) => assert_eq!(received_transfer_frame, &transfer_frame[..]),
            other => panic!("{:?}", other.map(|result| result.map(|_| ()))),
        }

        assert!(transfer_frames.next().is_none());
        assert_eq!(all_frames_reception_function.insert_service_data_unit(&transfer_frame), Some(&[0xAB, 0xCD][..]));
        assert_eq!(all_frames_reception_function.physical_channel(), physical_channel(TransferFrameType::FixedLength, 16, true));
    }
}
