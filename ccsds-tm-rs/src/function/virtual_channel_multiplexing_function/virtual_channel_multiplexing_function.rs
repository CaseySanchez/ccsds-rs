pub use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;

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

/// CCSDS 132.0-B-3 - 4.2.4 Virtual Channel Multiplexing Function
pub struct VirtualChannelMultiplexingFunction<'c, 'b> {
    master_channel_identifier: MasterChannelIdentifier,
    transfer_frame_length: usize,
    valid_virtual_channel_identifiers: &'c [u8],
    only_idle_data_virtual_channel: Option<GlobalVirtualChannelIdentifier>,
    linear_feedback_shift_register: LinearFeedbackShiftRegister,
    buffer: &'b mut [u8],
}

impl<'c, 'b> VirtualChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.2.4 Virtual Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, only_idle_data_virtual_channel: Option<VirtualChannelManagedParameters<'c>>, buffer: &'b mut [u8]) -> Result<Self, VirtualChannelMultiplexingFunctionError> {
        for validated in [physical_channel.validate(), master_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: master_channel.spacecraft_identifier };

        if !physical_channel.matches(&master_channel_identifier) {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        let only_idle_data_virtual_channel = match only_idle_data_virtual_channel {
            Some(virtual_channel) => {
                if let Err(managed_parameters_error) = virtual_channel.validate() {
                    return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
                }

                if virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) || !matches!(virtual_channel.data_field_content, DataFieldContent::Packets(_)) {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel);
                }

                let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, Some(&virtual_channel)) {
                    Ok(transfer_frame_layout) => transfer_frame_layout,
                    Err(managed_parameters_error) => return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error)),
                };

                if buffer.len() != transfer_frame_layout.transfer_frame_data_field_length {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidBufferLength);
                }

                Some(GlobalVirtualChannelIdentifier { master_channel_identifier, virtual_channel_identifier: virtual_channel.virtual_channel_identifier })
            },
            None => None,
        };

        Ok(Self {
            master_channel_identifier,
            transfer_frame_length: physical_channel.transfer_frame_length,
            valid_virtual_channel_identifiers: master_channel.valid_virtual_channel_identifiers,
            only_idle_data_virtual_channel,
            linear_feedback_shift_register: LinearFeedbackShiftRegister::new(),
            buffer,
        })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.2.4.2 Virtual Channel Multiplexing Function
    pub fn multiplex<'a>(&'a mut self, transfer_frame: Option<&'a [u8]>) -> Result<Option<MultiplexingFunctionOutput<'a>>, VirtualChannelMultiplexingFunctionError> {
        match transfer_frame {
            Some(transfer_frame) => {
                if transfer_frame.len() != self.transfer_frame_length {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength);
                }

                let transfer_frame_primary_header_start = 0usize;
                let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

                let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                    Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                    Err(transfer_frame_primary_header_error) => return Err(VirtualChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                };

                if MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header) != self.master_channel_identifier {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
                }

                if !self.valid_virtual_channel_identifiers.contains(&transfer_frame_primary_header.virtual_channel_identifier()) {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier);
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
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 8];

        assert!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(virtual_channel(None, false, None)), &mut buffer).is_ok());
        assert!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), None, &mut []).is_ok());
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(virtual_channel(None, false, None)), &mut buffer[..7]), Err(VirtualChannelMultiplexingFunctionError::InvalidBufferLength)));
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), MasterChannelManagedParameters { spacecraft_identifier: 2, ..master_channel(None, false) }, None, &mut buffer), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier)));
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(VirtualChannelManagedParameters { data_field_content: DataFieldContent::VirtualChannelAccessServiceDataUnit, ..virtual_channel(None, false, None) }), &mut buffer), Err(VirtualChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel)));
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(VirtualChannelManagedParameters { virtual_channel_identifier: 2, ..virtual_channel(None, false, None) }), &mut buffer), Err(VirtualChannelMultiplexingFunctionError::InvalidOnlyIdleDataVirtualChannel)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let mut buffer = [0u8; 8];

        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(virtual_channel(None, false, None)), &mut buffer) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        let mut transfer_frame = [0u8; 16];

        transfer_frame[1] = 0x10;

        assert!(virtual_channel_multiplexing_function.matches(&master_channel_identifier(1)));
        assert!(!virtual_channel_multiplexing_function.matches(&master_channel_identifier(2)));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(Some(MultiplexingFunctionOutput::TransferFrame(&transfer_frame))));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame[..15])), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0x14;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier));

        transfer_frame[1] = 0x20;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn creates_only_idle_data_transfer_frame_data_fields() {
        let mut buffer = [0u8; 8];

        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), Some(virtual_channel(None, false, None)), &mut buffer) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        match virtual_channel_multiplexing_function.multiplex(None) {
            Ok(Some(MultiplexingFunctionOutput::OnlyIdleDataTransferFrameDataField(transfer_frame_data_field_request))) => {
                assert_eq!(transfer_frame_data_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
                assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0x7FE);
                assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61]);
            },
            _ => panic!("missing only idle data transfer frame data field"),
        }

        match virtual_channel_multiplexing_function.multiplex(None) {
            Ok(Some(MultiplexingFunctionOutput::OnlyIdleDataTransferFrameDataField(transfer_frame_data_field_request))) => assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0x45, 0x1F, 0x11, 0xF1, 0x97, 0x16, 0x72, 0x3C]),
            _ => panic!("missing only idle data transfer frame data field"),
        }
    }

    #[test]
    fn creates_nothing_without_only_idle_data_virtual_channel() {
        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(None, false), None, &mut []) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        assert_eq!(virtual_channel_multiplexing_function.multiplex(None), Ok(None));
    }
}
