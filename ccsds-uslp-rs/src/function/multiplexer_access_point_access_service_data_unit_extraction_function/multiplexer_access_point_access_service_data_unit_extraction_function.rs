use crate::function::ReassembledServiceDataUnit;
pub use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError;

use crate::function::AccessServiceDataUnitExtraction;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalMultiplexerAccessPointIdentifier;

/// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
pub struct MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b> {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    access_service_data_unit_extraction: AccessServiceDataUnitExtraction<'b>,
}

impl<'b> MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b> {
    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'_>, multiplexer_access_point_identifier: u8, buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        if !matches!(virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier), Some(multiplexer_access_point_channel) if matches!(multiplexer_access_point_channel.data_field_content, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointAccessServiceDataUnit { .. })) {
            return Err(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel);
        }

        match AccessServiceDataUnitExtraction::new(buffer) {
            Ok(access_service_data_unit_extraction) => Ok(Self { global_multiplexer_access_point_identifier, access_service_data_unit_extraction }),
            Err(transfer_frame_data_field_extraction_error) => Err(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub fn extract<'a>(&'a mut self, transfer_frame_data_field: &'a [u8], loss_flag: bool) -> Result<Option<&'a [u8]>, MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError> {
        match self.reassemble(transfer_frame_data_field, loss_flag) {
            Ok(Some(reassembled_service_data_unit)) => Ok(Some(self.service_data_unit(reassembled_service_data_unit))),
            Ok(None) => Ok(None),
            Err(multiplexer_access_point_access_service_data_unit_extraction_function_error) => Err(multiplexer_access_point_access_service_data_unit_extraction_function_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub(crate) fn reassemble<'a>(&mut self, transfer_frame_data_field: &'a [u8], loss_flag: bool) -> Result<Option<ReassembledServiceDataUnit<'a>>, MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError> {
        match self.access_service_data_unit_extraction.reassemble(transfer_frame_data_field, loss_flag) {
            Ok(reassembled_service_data_unit) => Ok(reassembled_service_data_unit),
            Err(transfer_frame_data_field_extraction_error) => Err(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub(crate) fn service_data_unit<'a>(&'a self, reassembled_service_data_unit: ReassembledServiceDataUnit<'a>) -> &'a [u8] {
        self.access_service_data_unit_extraction.service_data_unit(reassembled_service_data_unit)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError;
    use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn extracts_access_service_data_units() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 64, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());
        let mut buffer = [0u8; 16];

        assert!(matches!(MultiplexerAccessPointAccessServiceDataUnitExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 1, &mut buffer), Err(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel)));

        let mut multiplexer_access_point_access_service_data_unit_extraction_function = match MultiplexerAccessPointAccessServiceDataUnitExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 2, &mut buffer) {
            Ok(multiplexer_access_point_access_service_data_unit_extraction_function) => multiplexer_access_point_access_service_data_unit_extraction_function,
            Err(multiplexer_access_point_access_service_data_unit_extraction_function_error) => panic!("invalid multiplexer access point access service data unit extraction function: {:?}", multiplexer_access_point_access_service_data_unit_extraction_function_error),
        };

        assert!(multiplexer_access_point_access_service_data_unit_extraction_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2)));
        assert_eq!(multiplexer_access_point_access_service_data_unit_extraction_function.extract(&[0xE5, 0x01, 0x02, 0x03], false), Ok(Some(&[0x01, 0x02, 0x03][..])));
        assert_eq!(multiplexer_access_point_access_service_data_unit_extraction_function.extract(&[0x85, 0x01, 0x02], false), Ok(None));
        assert_eq!(multiplexer_access_point_access_service_data_unit_extraction_function.extract(&[0xC5, 0x03], false), Ok(Some(&[0x01, 0x02, 0x03][..])));
    }
}
