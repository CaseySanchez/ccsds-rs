pub use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
pub use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH;
use crate::service::MasterChannelIdentifier;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

/// CCSDS 132.0-B-3 - 4.2.5 Master Channel Generation Function
pub struct MasterChannelGenerationFunction<'c, 'b> {
    master_channel_identifier: MasterChannelIdentifier,
    master_channel: MasterChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    master_channel_frame_count: u8,
    frame_secondary_header_service_data_unit: [u8; TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH],
    frame_secondary_header_service_data_unit_supplied: bool,
    operational_control_field_service_data_unit: Option<[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>,
    buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelGenerationFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.2.5 Master Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, MasterChannelGenerationFunctionError> {
        for validated in [physical_channel.validate(), master_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(MasterChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: master_channel.spacecraft_identifier };

        if !physical_channel.matches(&master_channel_identifier) {
            return Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier);
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, None) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(MasterChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if buffer.len() != transfer_frame_layout.transfer_frame_length {
            return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self {
            master_channel_identifier,
            master_channel,
            transfer_frame_layout,
            master_channel_frame_count: 0,
            frame_secondary_header_service_data_unit: [0u8; TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH],
            frame_secondary_header_service_data_unit_supplied: false,
            operational_control_field_service_data_unit: None,
            buffer,
        })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.2.5.1 Master Channel Generation Function
    pub fn generate(&mut self, master_channel_generation_function_input: MasterChannelGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        match master_channel_generation_function_input {
            MasterChannelGenerationFunctionInput::TransferFrame(transfer_frame) => self.transfer_frame(transfer_frame),
            MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(frame_secondary_header_service_data_unit) => self.frame_secondary_header_service_data_unit(frame_secondary_header_service_data_unit),
            MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(operational_control_field_service_data_unit) => self.operational_control_field_service_data_unit(operational_control_field_service_data_unit),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.5.2 Master Channel Generation Function
    fn frame_secondary_header_service_data_unit(&mut self, buffer: &[u8]) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        if self.master_channel.master_channel_frame_secondary_header_length != Some(buffer.len()) {
            return Err(MasterChannelGenerationFunctionError::InvalidFrameSecondaryHeaderServiceDataUnit);
        }

        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(MasterChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        if let Err(frame_secondary_header_service_data_unit_error) = frame_secondary_header_service_data_unit.validate() {
            return Err(MasterChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error));
        }

        let frame_secondary_header_service_data_unit_start = 0usize;
        let frame_secondary_header_service_data_unit_end = frame_secondary_header_service_data_unit_start + buffer.len();

        self.frame_secondary_header_service_data_unit[frame_secondary_header_service_data_unit_start..frame_secondary_header_service_data_unit_end].copy_from_slice(buffer);
        self.frame_secondary_header_service_data_unit_supplied = true;

        Ok(None)
    }

    /// CCSDS 132.0-B-3 - 4.2.5.3 Master Channel Generation Function
    fn operational_control_field_service_data_unit(&mut self, buffer: &[u8]) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        if !self.master_channel.presence_of_master_channel_operational_control_field {
            return Err(MasterChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit);
        }

        match <[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>::try_from(buffer) {
            Ok(operational_control_field_service_data_unit) => self.operational_control_field_service_data_unit = Some(operational_control_field_service_data_unit),
            Err(_) => return Err(MasterChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit),
        }

        Ok(None)
    }

    /// CCSDS 132.0-B-3 - 4.2.5.1 Master Channel Generation Function
    fn transfer_frame(&mut self, transfer_frame: &[u8]) -> Result<Option<&[u8]>, MasterChannelGenerationFunctionError> {
        if transfer_frame.len() != self.transfer_frame_layout.transfer_frame_length {
            return Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength);
        }

        if self.master_channel.master_channel_frame_secondary_header_length.is_some() && !self.frame_secondary_header_service_data_unit_supplied {
            return Err(MasterChannelGenerationFunctionError::MissingFrameSecondaryHeaderServiceDataUnit);
        }

        if self.master_channel.presence_of_master_channel_operational_control_field && self.operational_control_field_service_data_unit.is_none() {
            return Err(MasterChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit);
        }

        self.buffer.copy_from_slice(transfer_frame);

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let master_channel_frame_count = self.master_channel_frame_count;

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(MasterChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let master_channel_identifier = transfer_frame_primary_header.master_channel_identifier();

        if master_channel_identifier.transfer_frame_version_number() != self.master_channel_identifier.transfer_frame_version_number || master_channel_identifier.spacecraft_identifier() != self.master_channel_identifier.spacecraft_identifier {
            return Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier);
        }

        transfer_frame_primary_header.set_master_channel_frame_count(master_channel_frame_count);

        if self.master_channel.master_channel_frame_secondary_header_length.is_some() {
            let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
            let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + self.transfer_frame_layout.transfer_frame_secondary_header_length;
            let frame_secondary_header_service_data_unit_start = 0usize;
            let frame_secondary_header_service_data_unit_end = frame_secondary_header_service_data_unit_start + self.transfer_frame_layout.transfer_frame_secondary_header_length;

            self.buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end].copy_from_slice(&self.frame_secondary_header_service_data_unit[frame_secondary_header_service_data_unit_start..frame_secondary_header_service_data_unit_end]);
        }

        if let Some(operational_control_field_service_data_unit) = &self.operational_control_field_service_data_unit {
            let operational_control_field_start = self.transfer_frame_layout.operational_control_field_start();
            let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;

            self.buffer[operational_control_field_start..operational_control_field_end].copy_from_slice(operational_control_field_service_data_unit);
        }

        self.master_channel_frame_count = self.master_channel_frame_count.wrapping_add(1);

        Ok(Some(self.buffer))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
    use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;
    use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 16];

        assert!(MasterChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), &mut buffer).is_ok());
        assert!(matches!(MasterChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), &mut buffer[..15]), Err(MasterChannelGenerationFunctionError::InvalidTransferFrameBufferLength)));
        assert!(matches!(MasterChannelGenerationFunction::new(physical_channel(16), MasterChannelManagedParameters { spacecraft_identifier: 2, ..master_channel(None, false) }, &mut buffer), Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier)));
        assert!(matches!(MasterChannelGenerationFunction::new(physical_channel(16), master_channel(Some(1), false), &mut buffer), Err(MasterChannelGenerationFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn generates_master_channel_frame_count() {
        let mut buffer = [0u8; 16];

        let mut master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), &mut buffer) {
            Ok(master_channel_generation_function) => master_channel_generation_function,
            Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
        };

        let mut transfer_frame = [0xA0u8; 16];

        transfer_frame[0] = 0x00;
        transfer_frame[1] = 0x12;

        assert!(master_channel_generation_function.matches(&master_channel_identifier(1)));
        assert!(!master_channel_generation_function.matches(&master_channel_identifier(2)));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&[0x00, 0x12, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0][..])));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&[0x00, 0x12, 0x01, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0][..])));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame[..15])), Err(MasterChannelGenerationFunctionError::InvalidTransferFrameLength));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 4])), Err(MasterChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x01, 0xAB])), Err(MasterChannelGenerationFunctionError::InvalidFrameSecondaryHeaderServiceDataUnit));

        transfer_frame[1] = 0x22;

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(MasterChannelGenerationFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn inserts_frame_secondary_header_and_operational_control_field() {
        let mut buffer = [0u8; 18];

        let mut master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel(18), master_channel(Some(2), true), &mut buffer) {
            Ok(master_channel_generation_function) => master_channel_generation_function,
            Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
        };

        let mut transfer_frame = [0u8; 18];

        transfer_frame[1] = 0x13;
        transfer_frame[4] = 0x98;
        transfer_frame[8..12].copy_from_slice(&[0xA0; 4]);

        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(MasterChannelGenerationFunctionError::MissingFrameSecondaryHeaderServiceDataUnit));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x41, 0xAB])), Err(MasterChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError::TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError::TransferFrameSecondaryHeaderIdentificationFieldError(TransferFrameSecondaryHeaderIdentificationFieldError::InvalidTransferFrameSecondaryHeaderVersionNumber)))));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x01, 0xAB])), Ok(None));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(MasterChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 3])), Err(MasterChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01, 0x02, 0x03, 0x04])), Ok(None));
        assert_eq!(master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&[0x00, 0x13, 0x00, 0x00, 0x98, 0x00, 0x01, 0xAB, 0xA0, 0xA0, 0xA0, 0xA0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00][..])));
    }
}
