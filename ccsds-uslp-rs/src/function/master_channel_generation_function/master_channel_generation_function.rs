pub use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
pub use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameType;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::valid_transfer_frame_length;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

const VIRTUAL_CHANNEL_IDENTIFIER_COUNT: usize = VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM as usize + 1;

/// CCSDS 732.1-B-3 - 4.2.9 Master Channel Generation Function
pub struct MasterChannelGenerationFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel: MasterChannelManagedParameters<'c>,
    virtual_channels: &'c [VirtualChannelManagedParameters<'c>],
    fixed_length_operational_control_field_service_data_unit: Option<[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>,
    variable_length_operational_control_field_service_data_units: [Option<[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>; VIRTUAL_CHANNEL_IDENTIFIER_COUNT],
    buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelGenerationFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.9 Master Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channels: &'c [VirtualChannelManagedParameters<'c>], buffer: &'b mut [u8]) -> Result<Self, MasterChannelGenerationFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(MasterChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for virtual_channel in virtual_channels {
            if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel, &master_channel) {
                return Err(MasterChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if buffer.len() < physical_channel.transfer_frame_length {
            return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self { physical_channel, master_channel, virtual_channels, fixed_length_operational_control_field_service_data_unit: None, variable_length_operational_control_field_service_data_units: [None; VIRTUAL_CHANNEL_IDENTIFIER_COUNT], buffer })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel.master_channel_identifier() == *master_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.9.2 Master Channel Generation Function
    pub fn generate(&mut self, master_channel_generation_function_input: MasterChannelGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        match master_channel_generation_function_input {
            MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit, global_virtual_channel_identifier } => self.operational_control_field_service_data_unit(&operational_control_field_service_data_unit, &global_virtual_channel_identifier),
            MasterChannelGenerationFunctionInput::TransferFrame(transfer_frame) => self.transfer_frame(transfer_frame),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.9.2 Master Channel Generation Function
    fn operational_control_field_service_data_unit(&mut self, operational_control_field_service_data_unit: &OperationalControlFieldServiceDataUnit<'_>, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        if !self.matches(&global_virtual_channel_identifier.master_channel_identifier) {
            return Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier);
        }

        let operational_control_field = match <[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>::try_from(operational_control_field_service_data_unit.buffer()) {
            Ok(operational_control_field) => operational_control_field,
            Err(_) => return Err(MasterChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnitLength),
        };

        let virtual_channel = self.virtual_channels.iter().find(|virtual_channel| virtual_channel.matches(global_virtual_channel_identifier));

        match self.master_channel.master_channel_transfer_frame_type {
            TransferFrameType::FixedLength => {
                let allowed = match virtual_channel {
                    Some(virtual_channel) => self.master_channel.inclusion_of_operational_control_field_required || virtual_channel.inclusion_of_operational_control_field_required,
                    None if global_virtual_channel_identifier.virtual_channel_identifier == VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA => self.master_channel.inclusion_of_operational_control_field_required,
                    None => return Err(MasterChannelGenerationFunctionError::InvalidGlobalVirtualChannelIdentifier),
                };

                if !allowed {
                    return Err(MasterChannelGenerationFunctionError::OperationalControlFieldNotAllowed);
                }

                self.fixed_length_operational_control_field_service_data_unit = Some(operational_control_field);
            },
            TransferFrameType::VariableLength => {
                let virtual_channel = match virtual_channel {
                    Some(virtual_channel) => virtual_channel,
                    None => return Err(MasterChannelGenerationFunctionError::InvalidGlobalVirtualChannelIdentifier),
                };

                if !virtual_channel.inclusion_of_operational_control_field_allowed {
                    return Err(MasterChannelGenerationFunctionError::OperationalControlFieldNotAllowed);
                }

                let virtual_channel_identifier = usize::from(virtual_channel.virtual_channel_identifier);

                self.variable_length_operational_control_field_service_data_units[virtual_channel_identifier] = Some(operational_control_field);
            },
        }

        Ok(None)
    }

    /// CCSDS 732.1-B-3 - 4.2.9.2 Master Channel Generation Function
    fn transfer_frame(&mut self, transfer_frame: &[u8]) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength),
        };

        if !valid_transfer_frame_length(self.master_channel.master_channel_transfer_frame_type, self.physical_channel.transfer_frame_length, transfer_frame_address.end_of_frame_primary_header_flag, transfer_frame) {
            return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength);
        }

        let global_virtual_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        if !self.matches(&global_virtual_channel_identifier.master_channel_identifier) {
            return Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier);
        }

        let transfer_frame_start = 0usize;
        let mut transfer_frame_end = transfer_frame_start + transfer_frame.len();

        self.buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(transfer_frame);

        if transfer_frame_address.end_of_frame_primary_header_flag == EndOfFramePrimaryHeaderFlag::Truncated {
            return Ok(Some(&self.buffer[transfer_frame_start..transfer_frame_end]));
        }

        let transfer_frame_primary_header_start = transfer_frame_start;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
        let frame_error_control_field_length = self.physical_channel.frame_error_control_field_length();

        let (transfer_frame_primary_header, transfer_frame_remainder) = self.buffer.split_at_mut(transfer_frame_primary_header_end);

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame_primary_header[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(MasterChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        match self.master_channel.master_channel_transfer_frame_type {
            TransferFrameType::FixedLength => {
                if transfer_frame_primary_header.operational_control_field_flag() {
                    let operational_control_field = match self.fixed_length_operational_control_field_service_data_unit {
                        Some(operational_control_field) => operational_control_field,
                        None => return Err(MasterChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit),
                    };

                    let operational_control_field_end = transfer_frame_end - transfer_frame_primary_header_end - frame_error_control_field_length;
                    let operational_control_field_start = operational_control_field_end - OPERATIONAL_CONTROL_FIELD_LENGTH;

                    transfer_frame_remainder[operational_control_field_start..operational_control_field_end].copy_from_slice(&operational_control_field);
                }
            },
            TransferFrameType::VariableLength => {
                let virtual_channel_identifier = usize::from(global_virtual_channel_identifier.virtual_channel_identifier);

                if !transfer_frame_primary_header.operational_control_field_flag()
                    && let Some(operational_control_field) = self.variable_length_operational_control_field_service_data_units[virtual_channel_identifier]
                {
                    let operational_control_field_start = transfer_frame_end - transfer_frame_primary_header_end - frame_error_control_field_length;
                    let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;
                    let unmoved_frame_error_control_field_start = operational_control_field_start;
                    let unmoved_frame_error_control_field_end = unmoved_frame_error_control_field_start + frame_error_control_field_length;
                    let frame_error_control_field_start = operational_control_field_end;
                    let transfer_frame_length = transfer_frame_end + OPERATIONAL_CONTROL_FIELD_LENGTH;

                    if transfer_frame_length > self.physical_channel.transfer_frame_length {
                        return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength);
                    }

                    let frame_length = transfer_frame_length - 1;

                    let frame_length = match u16::try_from(frame_length) {
                        Ok(frame_length) => frame_length,
                        Err(_) => return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength),
                    };

                    transfer_frame_remainder.copy_within(unmoved_frame_error_control_field_start..unmoved_frame_error_control_field_end, frame_error_control_field_start);
                    transfer_frame_remainder[operational_control_field_start..operational_control_field_end].copy_from_slice(&operational_control_field);
                    transfer_frame_primary_header.set_operational_control_field_flag(true);
                    transfer_frame_primary_header.set_frame_length(frame_length);
                    self.variable_length_operational_control_field_service_data_units[virtual_channel_identifier] = None;
                    transfer_frame_end = transfer_frame_start + transfer_frame_length;
                }
            },
        }

        Ok(Some(&self.buffer[transfer_frame_start..transfer_frame_end]))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
    use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;
    use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    const OPERATIONAL_CONTROL_FIELD: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

    fn operational_control_field_service_data_unit(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> MasterChannelGenerationFunctionInput<'static> {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&OPERATIONAL_CONTROL_FIELD) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => panic!("invalid operational control field service data unit: {:?}", operational_control_field_service_data_unit_error),
        };

        MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(spacecraft_identifier, virtual_channel_identifier) }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 24];
        let virtual_channels = [virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets())];

        assert!(MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), master_channel(TransferFrameType::FixedLength, true), &[], &mut buffer).is_ok());
        assert!(matches!(MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), master_channel(TransferFrameType::FixedLength, true), &[], &mut buffer[..23]), Err(MasterChannelGenerationFunctionError::InvalidTransferFrameBufferLength)));
        assert!(matches!(MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), master_channel(TransferFrameType::FixedLength, true), &virtual_channels, &mut buffer), Err(MasterChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameType))));
    }

    #[test]
    fn inserts_operational_control_fields_into_fixed_length_transfer_frames() {
        let mut buffer = [0u8; 24];
        let virtual_channels = [virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets())];

        let mut master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), master_channel(TransferFrameType::FixedLength, true), &virtual_channels, &mut buffer) {
            Ok(master_channel_generation_function) => master_channel_generation_function,
            Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
        };

        let mut transfer_frame = [0xEEu8; 24];

        transfer_frame[..8].copy_from_slice(&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x17, 0x89, 0x00]);

        assert!(master_channel_generation_function.matches(&master_channel_identifier(SPACECRAFT_IDENTIFIER)));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(MasterChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(0x1235, 1)), Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 2)), Err(MasterChannelGenerationFunctionError::InvalidGlobalVirtualChannelIdentifier));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 63)), Ok(None));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 1)), Ok(None));

        let mut expected_transfer_frame = transfer_frame;

        expected_transfer_frame[18..22].copy_from_slice(&OPERATIONAL_CONTROL_FIELD);

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&expected_transfer_frame[..])));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&expected_transfer_frame[..])));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame[..23])), Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength));

        transfer_frame[6] = 0x81;

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&transfer_frame[..])));

        transfer_frame[1] = 0x24;

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn rejects_operational_control_fields_not_required() {
        let mut buffer = [0u8; 24];
        let virtual_channels = [virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets())];

        let mut master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 24, false), master_channel(TransferFrameType::FixedLength, false), &virtual_channels, &mut buffer) {
            Ok(master_channel_generation_function) => master_channel_generation_function,
            Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
        };

        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 1)), Err(MasterChannelGenerationFunctionError::OperationalControlFieldNotAllowed));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 63)), Err(MasterChannelGenerationFunctionError::OperationalControlFieldNotAllowed));
    }

    #[test]
    fn inserts_operational_control_fields_into_variable_length_transfer_frames() {
        let mut buffer = [0u8; 20];
        let mut allowed_virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets());

        allowed_virtual_channel.inclusion_of_operational_control_field_allowed = true;

        let virtual_channels = [allowed_virtual_channel, virtual_channel(TransferFrameType::VariableLength, 2, virtual_channel_packets())];

        let mut master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel(TransferFrameType::VariableLength, 20, false), master_channel(TransferFrameType::VariableLength, false), &virtual_channels, &mut buffer) {
            Ok(master_channel_generation_function) => master_channel_generation_function,
            Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
        };

        let transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0x81, 0x05, 0xE5, 0xAA, 0xF0, 0x0F];

        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 2)), Err(MasterChannelGenerationFunctionError::OperationalControlFieldNotAllowed));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 3)), Err(MasterChannelGenerationFunctionError::InvalidGlobalVirtualChannelIdentifier));
        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 1)), Ok(None));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0F, 0x89, 0x05, 0xE5, 0xAA, 0x01, 0x02, 0x03, 0x04, 0xF0, 0x0F][..])));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&transfer_frame[..])));

        let mut long_transfer_frame = [0u8; 18];

        long_transfer_frame[..7].copy_from_slice(&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x11, 0x80]);

        assert_eq!(master_channel_generation_function.generate(operational_control_field_service_data_unit(SPACECRAFT_IDENTIFIER, 1)), Ok(None));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&long_transfer_frame)), Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength));

        let truncated_transfer_frame = [0xC1, 0x23, 0x40, 0x21, 0xE5, 0x01];

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&truncated_transfer_frame)), Ok(Some(&truncated_transfer_frame[..])));
    }
}
