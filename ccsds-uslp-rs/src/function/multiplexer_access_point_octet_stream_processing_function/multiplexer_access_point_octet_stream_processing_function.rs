use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::TransferFrameType;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header_mut::TransferFrameDataFieldHeaderMut;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::ServiceType;

pub use crate::function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunctionError;

/// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
pub struct MultiplexerAccessPointOctetStreamProcessingFunction<'b> {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    buffer: &'b mut [u8],
    length: usize,
    released: bool,
    service_type: Option<ServiceType>,
}

impl<'b> MultiplexerAccessPointOctetStreamProcessingFunction<'b> {
    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'_>, multiplexer_access_point_identifier: u8, buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointOctetStreamProcessingFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        let unified_space_data_link_protocol_identifier = match virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) if multiplexer_access_point_channel.data_field_content == MultiplexerAccessPointDataFieldContent::OctetStreamData => multiplexer_access_point_channel.unified_space_data_link_protocol_identifier,
            _ => return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel),
        };

        let transfer_frame_layout = match TransferFrameLayout::new(physical_channel, master_channel, virtual_channel, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if transfer_frame_layout.transfer_frame_type != TransferFrameType::VariableLength {
            return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel);
        }

        let buffer = match buffer.get_mut(..transfer_frame_layout.transfer_frame_data_field_length) {
            Some(buffer) => buffer,
            None => return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength)),
        };

        let transfer_frame_data_field_header_start = 0usize;
        let transfer_frame_data_field_header_end = TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;

        let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut buffer[transfer_frame_data_field_header_start..transfer_frame_data_field_header_end]) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(_) => return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength)),
        };

        transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::OctetStream);

        if transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(unified_space_data_link_protocol_identifier).is_err() {
            return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError::InvalidUnifiedSpaceDataLinkProtocolIdentifier));
        }

        Ok(Self { global_multiplexer_access_point_identifier, buffer, length: 0, released: false, service_type: None })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_multiplexer_access_point_identifier(&self) -> GlobalMultiplexerAccessPointIdentifier {
        self.global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    pub fn is_empty(&self) -> bool {
        self.released || self.length == 0
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    pub fn service_type(&self) -> Option<ServiceType> {
        self.service_type
    }

    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    pub fn process<'f, 'o>(&'f mut self, octet_stream_data: &'o [u8], service_type: ServiceType) -> Result<OctetStreamProcessing<'f, 'b, 'o>, MultiplexerAccessPointOctetStreamProcessingFunctionError> {
        if octet_stream_data.is_empty() {
            return Err(MultiplexerAccessPointOctetStreamProcessingFunctionError::InvalidOctetStreamDataLength);
        }

        self.service_type = Some(service_type);

        Ok(OctetStreamProcessing { multiplexer_access_point_octet_stream_processing_function: self, octet_stream_data, octet_stream_data_offset: 0 })
    }

    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    pub fn release(&mut self) -> Option<&[u8]> {
        if self.is_empty() {
            return None;
        }

        Some(self.finish())
    }

    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    fn restart(&mut self) {
        if self.released {
            self.length = 0;
            self.released = false;
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
    fn finish(&mut self) -> &[u8] {
        let transfer_frame_data_field_start = 0usize;
        let transfer_frame_data_field_end = TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM + self.length;

        self.released = true;

        &self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]
    }
}

/// CCSDS 732.1-B-3 - 4.2.4 MAP Octet Stream Processing Function
pub struct OctetStreamProcessing<'f, 'b, 'o> {
    multiplexer_access_point_octet_stream_processing_function: &'f mut MultiplexerAccessPointOctetStreamProcessingFunction<'b>,
    octet_stream_data: &'o [u8],
    octet_stream_data_offset: usize,
}

impl OctetStreamProcessing<'_, '_, '_> {
    /// CCSDS 732.1-B-3 - 4.2.4.4 MAP Octet Stream Processing Function
    pub fn next_transfer_frame_data_field(&mut self) -> Option<&[u8]> {
        let multiplexer_access_point_octet_stream_processing_function = &mut *self.multiplexer_access_point_octet_stream_processing_function;

        multiplexer_access_point_octet_stream_processing_function.restart();

        let transfer_frame_data_zone_length = multiplexer_access_point_octet_stream_processing_function.buffer.len() - TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
        let copied_length = (transfer_frame_data_zone_length - multiplexer_access_point_octet_stream_processing_function.length).min(self.octet_stream_data.len() - self.octet_stream_data_offset);
        let buffer_start = TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM + multiplexer_access_point_octet_stream_processing_function.length;
        let buffer_end = buffer_start + copied_length;
        let octet_stream_data_start = self.octet_stream_data_offset;
        let octet_stream_data_end = octet_stream_data_start + copied_length;

        multiplexer_access_point_octet_stream_processing_function.buffer[buffer_start..buffer_end].copy_from_slice(&self.octet_stream_data[octet_stream_data_start..octet_stream_data_end]);
        multiplexer_access_point_octet_stream_processing_function.length += copied_length;
        self.octet_stream_data_offset = octet_stream_data_end;

        if multiplexer_access_point_octet_stream_processing_function.length < transfer_frame_data_zone_length {
            return None;
        }

        Some(multiplexer_access_point_octet_stream_processing_function.finish())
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
    use crate::function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunctionError;
    use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction;
    use crate::service::ServiceType;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn processes_octet_stream_data() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 17, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());
        let mut buffer = [0u8; 16];

        let mut multiplexer_access_point_octet_stream_processing_function = match MultiplexerAccessPointOctetStreamProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel, 3, &mut buffer) {
            Ok(multiplexer_access_point_octet_stream_processing_function) => multiplexer_access_point_octet_stream_processing_function,
            Err(multiplexer_access_point_octet_stream_processing_function_error) => panic!("{multiplexer_access_point_octet_stream_processing_function_error:?}"),
        };

        assert!(multiplexer_access_point_octet_stream_processing_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3)));
        assert_eq!(multiplexer_access_point_octet_stream_processing_function.global_multiplexer_access_point_identifier(), global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3));
        assert_eq!(multiplexer_access_point_octet_stream_processing_function.release(), None);

        match multiplexer_access_point_octet_stream_processing_function.process(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], ServiceType::Expedited) {
            Ok(mut octet_stream_processing) => {
                assert_eq!(octet_stream_processing.next_transfer_frame_data_field(), Some(&[0x66, 1, 2, 3, 4, 5, 6][..]));
                assert_eq!(octet_stream_processing.next_transfer_frame_data_field(), None);
            },
            Err(multiplexer_access_point_octet_stream_processing_function_error) => panic!("{multiplexer_access_point_octet_stream_processing_function_error:?}"),
        }

        assert!(!multiplexer_access_point_octet_stream_processing_function.is_empty());
        assert_eq!(multiplexer_access_point_octet_stream_processing_function.service_type(), Some(ServiceType::Expedited));
        assert_eq!(multiplexer_access_point_octet_stream_processing_function.release(), Some(&[0x66, 7, 8, 9, 10][..]));
        assert!(multiplexer_access_point_octet_stream_processing_function.is_empty());
        assert_eq!(multiplexer_access_point_octet_stream_processing_function.process(&[], ServiceType::Expedited).err(), Some(MultiplexerAccessPointOctetStreamProcessingFunctionError::InvalidOctetStreamDataLength));
    }

    #[test]
    fn rejects_unmanaged_multiplexer_access_point_channels() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 17, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());
        let mut buffer = [0u8; 16];

        assert_eq!(MultiplexerAccessPointOctetStreamProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel, 2, &mut buffer).err(), Some(MultiplexerAccessPointOctetStreamProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel));
    }
}
