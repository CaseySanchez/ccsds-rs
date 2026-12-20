pub use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;

use crate::function::MultiplexingFunctionOutput;
use crate::function::TransferFrameDataFieldRequest;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::linear_feedback_shift_register::LinearFeedbackShiftRegister;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 4.2.6 Master Channel Multiplexing Function
pub struct MasterChannelMultiplexingFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    only_idle_data_virtual_channel: Option<GlobalVirtualChannelIdentifier>,
    linear_feedback_shift_register: LinearFeedbackShiftRegister,
    buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.2.6 Master Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, only_idle_data_virtual_channel: Option<(MasterChannelManagedParameters<'c>, VirtualChannelManagedParameters<'c>)>, buffer: &'b mut [u8]) -> Result<Self, MasterChannelMultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let only_idle_data_virtual_channel = match only_idle_data_virtual_channel {
            Some((master_channel, virtual_channel)) => {
                for validated in [master_channel.validate(), virtual_channel.validate()] {
                    if let Err(managed_parameters_error) = validated {
                        return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
                    }
                }

                let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: master_channel.spacecraft_identifier };

                if !physical_channel.matches(&master_channel_identifier) || virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) || !matches!(virtual_channel.data_field_content, DataFieldContent::Packets(_)) {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel);
                }

                let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, Some(&virtual_channel)) {
                    Ok(transfer_frame_layout) => transfer_frame_layout,
                    Err(managed_parameters_error) => return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error)),
                };

                if buffer.len() != transfer_frame_layout.transfer_frame_data_field_length {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidBufferLength);
                }

                Some(GlobalVirtualChannelIdentifier { master_channel_identifier, virtual_channel_identifier: virtual_channel.virtual_channel_identifier })
            },
            None => None,
        };

        Ok(Self { physical_channel, only_idle_data_virtual_channel, linear_feedback_shift_register: LinearFeedbackShiftRegister::new(), buffer })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.physical_channel.matches(master_channel_identifier)
    }

    /// CCSDS 132.0-B-3 - 4.2.6.2 Master Channel Multiplexing Function
    pub fn multiplex<'a>(&'a mut self, transfer_frame: Option<&'a [u8]>) -> Result<Option<MultiplexingFunctionOutput<'a>>, MasterChannelMultiplexingFunctionError> {
        match transfer_frame {
            Some(transfer_frame) => {
                if transfer_frame.len() != self.physical_channel.transfer_frame_length {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength);
                }

                let transfer_frame_primary_header_start = 0usize;
                let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

                let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                    Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                    Err(transfer_frame_primary_header_error) => return Err(MasterChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                };

                if !self.physical_channel.matches(&MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header)) {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
                }

                Ok(Some(MultiplexingFunctionOutput::TransferFrame(transfer_frame)))
            },
            None => match self.only_idle_data_virtual_channel {
                Some(global_virtual_channel_identifier) => {
                    self.linear_feedback_shift_register.generate(self.buffer);

                    Ok(Some(MultiplexingFunctionOutput::OnlyIdleDataTransferFrameDataField(TransferFrameDataFieldRequest { global_virtual_channel_identifier, transfer_frame_data_field: self.buffer, first_header_pointer: FIRST_HEADER_POINTER_ONLY_IDLE_DATA })))
                },
                None => Ok(None),
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::MultiplexingFunctionOutput;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 8];

        assert!(MasterChannelMultiplexingFunction::new(physical_channel(16), Some((master_channel(None, false), virtual_channel(None, false, None))), &mut buffer).is_ok());
        assert!(MasterChannelMultiplexingFunction::new(physical_channel(16), None, &mut []).is_ok());
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(16), Some((master_channel(None, false), virtual_channel(None, false, None))), &mut buffer[..7]), Err(MasterChannelMultiplexingFunctionError::InvalidBufferLength)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(16), Some((MasterChannelManagedParameters { spacecraft_identifier: 2, ..master_channel(None, false) }, virtual_channel(None, false, None))), &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(16), Some((master_channel(None, false), VirtualChannelManagedParameters { data_field_content: DataFieldContent::VirtualChannelAccessServiceDataUnit, ..virtual_channel(None, false, None) })), &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(16), None, &mut []) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        let mut transfer_frame = [0u8; 16];

        transfer_frame[1] = 0x1E;

        assert!(master_channel_multiplexing_function.matches(&master_channel_identifier(1)));
        assert!(!master_channel_multiplexing_function.matches(&master_channel_identifier(2)));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(Some(MultiplexingFunctionOutput::TransferFrame(&transfer_frame))));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame[..15])), Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength));
        assert_eq!(master_channel_multiplexing_function.multiplex(None), Ok(None));

        transfer_frame[1] = 0x20;

        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn creates_only_idle_data_transfer_frame_data_fields() {
        let mut buffer = [0u8; 8];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(16), Some((master_channel(None, false), virtual_channel(None, false, None))), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        match master_channel_multiplexing_function.multiplex(None) {
            Ok(Some(MultiplexingFunctionOutput::OnlyIdleDataTransferFrameDataField(transfer_frame_data_field_request))) => {
                assert_eq!(transfer_frame_data_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
                assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0x7FE);
                assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61]);
            },
            _ => panic!("missing only idle data transfer frame data field"),
        }
    }
}
