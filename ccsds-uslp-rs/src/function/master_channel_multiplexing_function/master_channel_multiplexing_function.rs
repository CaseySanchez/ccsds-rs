pub use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;

use crate::function::TransferFramePrimaryHeaderParameters;
use crate::function::managed_parameters::ManagedParametersError;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::TransferFrameType;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_data_field_header;
use crate::function::valid_transfer_frame_length;
use crate::function::write_transfer_frame_primary_header;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::linear_feedback_shift_register::LinearFeedbackShiftRegister;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.1-B-3 - 4.1.4.1.8 General
const MULTIPLEXER_ACCESS_POINT_IDENTIFIER_ONLY_IDLE_DATA: u8 = 0;

/// CCSDS 732.1-B-3 - 4.1.4.1.5 General
struct OnlyIdleDataTransferFrameGeneration {
    transfer_frame_primary_header_parameters: TransferFramePrimaryHeaderParameters,
    transfer_frame_layout: TransferFrameLayout,
    unified_space_data_link_protocol_identifier: u8,
    last_valid_octet_pointer: u16,
    linear_feedback_shift_register: LinearFeedbackShiftRegister,
}

/// CCSDS 732.1-B-3 - 4.2.10 Master Channel Multiplexing Function
pub struct MasterChannelMultiplexingFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channels: &'c [MasterChannelManagedParameters<'c>],
    only_idle_data_transfer_frame_generation: Option<OnlyIdleDataTransferFrameGeneration>,
    buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.10 Master Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channels: &'c [MasterChannelManagedParameters<'c>], only_idle_data_master_channel_identifier: Option<MasterChannelIdentifier>, buffer: &'b mut [u8]) -> Result<Self, MasterChannelMultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for master_channel in master_channels {
            if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
                return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let only_idle_data_transfer_frame_generation = match (physical_channel.physical_channel_transfer_frame_type, only_idle_data_master_channel_identifier) {
            (TransferFrameType::FixedLength, Some(only_idle_data_master_channel_identifier)) => {
                let only_idle_data_master_channel = match master_channels.iter().find(|master_channel| master_channel.master_channel_identifier() == only_idle_data_master_channel_identifier) {
                    Some(only_idle_data_master_channel) => only_idle_data_master_channel,
                    None => return Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataMasterChannel),
                };

                if buffer.len() != physical_channel.transfer_frame_length {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameBufferLength);
                }

                let transfer_frame_layout = match TransferFrameLayout::only_idle_data(&physical_channel, only_idle_data_master_channel) {
                    Ok(transfer_frame_layout) => transfer_frame_layout,
                    Err(managed_parameters_error) => return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error)),
                };

                let transfer_frame_data_field_header_length = TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit.transfer_frame_data_field_header_length();
                let last_valid_octet_pointer = transfer_frame_layout.transfer_frame_data_field_length - transfer_frame_data_field_header_length - 1;

                let last_valid_octet_pointer = match u16::try_from(last_valid_octet_pointer) {
                    Ok(last_valid_octet_pointer) => last_valid_octet_pointer,
                    Err(_) => return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameLength)),
                };

                let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier { master_channel_identifier: only_idle_data_master_channel_identifier, virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA };

                let transfer_frame_primary_header_parameters = TransferFramePrimaryHeaderParameters {
                    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier: MULTIPLEXER_ACCESS_POINT_IDENTIFIER_ONLY_IDLE_DATA },
                    source_or_destination_identifier: only_idle_data_master_channel.source_or_destination_identifier,
                    transfer_frame_length: physical_channel.transfer_frame_length,
                    bypass_sequence_control_flag: BypassSequenceControlFlag::Expedited,
                    protocol_control_command_flag: ProtocolControlCommandFlag::UserData,
                    operational_control_field_flag: transfer_frame_layout.operational_control_field_length != 0,
                    virtual_channel_frame_count_length: 0,
                    virtual_channel_frame_count: 0,
                };

                Some(OnlyIdleDataTransferFrameGeneration { transfer_frame_primary_header_parameters, transfer_frame_layout, unified_space_data_link_protocol_identifier: physical_channel.only_idle_data_unified_space_data_link_protocol_identifier, last_valid_octet_pointer, linear_feedback_shift_register: LinearFeedbackShiftRegister::new() })
            },
            (TransferFrameType::VariableLength, None) => None,
            _ => return Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataMasterChannel),
        };

        Ok(Self { physical_channel, master_channels, only_idle_data_transfer_frame_generation, buffer })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channels.iter().any(|master_channel| master_channel.master_channel_identifier() == *master_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 4.2.10.2 Master Channel Multiplexing Function
    pub fn multiplex<'a>(&'a mut self, transfer_frame: Option<&'a [u8]>) -> Result<Option<&'a [u8]>, MasterChannelMultiplexingFunctionError> {
        match transfer_frame {
            Some(transfer_frame) => {
                let transfer_frame_address = match transfer_frame_address(transfer_frame) {
                    Some(transfer_frame_address) => transfer_frame_address,
                    None => return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength),
                };

                let master_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier;

                let master_channel = match self.master_channels.iter().find(|master_channel| master_channel.master_channel_identifier() == master_channel_identifier) {
                    Some(master_channel) => master_channel,
                    None => return Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier),
                };

                if !valid_transfer_frame_length(master_channel.master_channel_transfer_frame_type, self.physical_channel.transfer_frame_length, transfer_frame_address.end_of_frame_primary_header_flag, transfer_frame) {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength);
                }

                Ok(Some(transfer_frame))
            },
            None => match &mut self.only_idle_data_transfer_frame_generation {
                Some(only_idle_data_transfer_frame_generation) => match only_idle_data_transfer_frame_generation.generate(self.buffer) {
                    Ok(transfer_frame) => Ok(Some(transfer_frame)),
                    Err(transfer_frame_primary_header_error) => Err(MasterChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                },
                None => Ok(None),
            },
        }
    }
}

impl OnlyIdleDataTransferFrameGeneration {
    /// CCSDS 732.1-B-3 - 4.1.4.1.5 General
    fn generate<'b>(&mut self, buffer: &'b mut [u8]) -> Result<&'b [u8], TransferFramePrimaryHeaderError> {
        buffer.fill(0);

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_layout.transfer_frame_primary_header_length;
        let transfer_frame_data_field_start = self.transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_data_field_start + self.transfer_frame_layout.transfer_frame_data_field_length;

        if let Err(transfer_frame_primary_header_error) = write_transfer_frame_primary_header(&mut buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end], &self.transfer_frame_primary_header_parameters) {
            return Err(transfer_frame_primary_header_error);
        }

        let transfer_frame_data_field = &mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end];
        let transfer_frame_data_zone_start = transfer_frame_data_field_header(transfer_frame_data_field, TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit, self.unified_space_data_link_protocol_identifier, self.last_valid_octet_pointer);
        let transfer_frame_data_zone_end = transfer_frame_data_field.len();

        self.linear_feedback_shift_register.generate(&mut transfer_frame_data_field[transfer_frame_data_zone_start..transfer_frame_data_zone_end]);

        Ok(buffer)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 24];
        let master_channels = [master_channel(TransferFrameType::FixedLength, false)];
        let variable_length_master_channels = [master_channel(TransferFrameType::VariableLength, false)];

        assert!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer).is_ok());
        assert!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 24, false), &variable_length_master_channels, None, &mut []).is_ok());
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, None, &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataMasterChannel)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(0x1235)), &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataMasterChannel)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 24, false), &variable_length_master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataMasterChannel)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer[..23]), Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameBufferLength)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let mut buffer = [0u8; 24];
        let master_channels = [master_channel(TransferFrameType::FixedLength, false)];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        let mut transfer_frame = [0u8; 24];

        transfer_frame[..4].copy_from_slice(&[0xC1, 0x23, 0x40, 0x20]);

        assert!(master_channel_multiplexing_function.matches(&master_channel_identifier(SPACECRAFT_IDENTIFIER)));
        assert!(!master_channel_multiplexing_function.matches(&master_channel_identifier(0x1235)));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(Some(&transfer_frame[..])));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame[..23])), Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0x24;

        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn creates_only_idle_data_transfer_frames() {
        let mut buffer = [0u8; 24];
        let master_channels = [master_channel(TransferFrameType::FixedLength, false)];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        assert_eq!(master_channel_multiplexing_function.multiplex(None), Ok(Some(&[0xC1, 0x23, 0x47, 0xE0, 0x00, 0x17, 0x80, 0x3F, 0x00, 0x0B, 0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61, 0x45, 0x1F, 0x11, 0xF1, 0x00, 0x00][..])));
    }

    #[test]
    fn creates_only_idle_data_transfer_frames_with_operational_control_fields() {
        let mut buffer = [0u8; 24];
        let master_channels = [master_channel(TransferFrameType::FixedLength, true)];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), &master_channels, Some(master_channel_identifier(SPACECRAFT_IDENTIFIER)), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        assert_eq!(master_channel_multiplexing_function.multiplex(None), Ok(Some(&[0xC1, 0x23, 0x47, 0xE0, 0x00, 0x17, 0x88, 0x3F, 0x00, 0x07, 0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..])));
    }

    #[test]
    fn creates_nothing_on_variable_length_physical_channels() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 24, false), &master_channels, None, &mut []) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        let transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x09, 0x80, 0xE5, 0x01, 0x00];

        assert_eq!(master_channel_multiplexing_function.multiplex(None), Ok(None));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(Some(&transfer_frame[..])));
    }
}
