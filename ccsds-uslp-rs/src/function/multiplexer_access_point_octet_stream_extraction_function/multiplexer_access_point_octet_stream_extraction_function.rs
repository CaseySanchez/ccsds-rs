pub use crate::function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunctionError;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::service::GlobalMultiplexerAccessPointIdentifier;

/// CCSDS 732.1-B-3 - 4.3.4 MAP Octet Stream Extraction Function
pub struct MultiplexerAccessPointOctetStreamExtractionFunction {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
}

impl MultiplexerAccessPointOctetStreamExtractionFunction {
    /// CCSDS 732.1-B-3 - 4.3.4 MAP Octet Stream Extraction Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'_>, multiplexer_access_point_identifier: u8) -> Result<Self, MultiplexerAccessPointOctetStreamExtractionFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        match virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) if multiplexer_access_point_channel.data_field_content == MultiplexerAccessPointDataFieldContent::OctetStreamData => Ok(Self { global_multiplexer_access_point_identifier }),
            _ => Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.3.4.2 MAP Octet Stream Extraction Function
    pub fn extract<'a>(&self, transfer_frame_data_field: &'a [u8]) -> Result<&'a [u8], MultiplexerAccessPointOctetStreamExtractionFunctionError> {
        let transfer_frame_data_field = match TransferFrameDataField::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error))),
        };

        let transfer_frame_data_field_header = match transfer_frame_data_field.transfer_frame_data_field_header() {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(transfer_frame_data_field_error) => return Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error))),
        };

        if transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules() != TransferFrameDataZoneConstructionRules::OctetStream {
            return Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules));
        }

        let transfer_frame_data_zone_start = transfer_frame_data_field_header.buffer().len();
        let transfer_frame_data_zone_end = transfer_frame_data_field.buffer().len();

        Ok(&transfer_frame_data_field.buffer()[transfer_frame_data_zone_start..transfer_frame_data_zone_end])
    }
}

#[cfg(test)]
mod test {
    use crate::function::TransferFrameDataFieldExtractionError;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunctionError;
    use crate::function::multiplexer_access_point_octet_stream_extraction_function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunction;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn extracts_octet_stream_data() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 64, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());

        assert!(matches!(MultiplexerAccessPointOctetStreamExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 1), Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel)));

        let multiplexer_access_point_octet_stream_extraction_function = match MultiplexerAccessPointOctetStreamExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 3) {
            Ok(multiplexer_access_point_octet_stream_extraction_function) => multiplexer_access_point_octet_stream_extraction_function,
            Err(multiplexer_access_point_octet_stream_extraction_function_error) => panic!("invalid multiplexer access point octet stream extraction function: {:?}", multiplexer_access_point_octet_stream_extraction_function_error),
        };

        assert!(multiplexer_access_point_octet_stream_extraction_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3)));
        assert_eq!(multiplexer_access_point_octet_stream_extraction_function.extract(&[0x66, 0x01, 0x02]), Ok(&[0x01, 0x02][..]));
        assert_eq!(multiplexer_access_point_octet_stream_extraction_function.extract(&[0xE6, 0x01, 0x02]), Err(MultiplexerAccessPointOctetStreamExtractionFunctionError::TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules)));
    }
}
