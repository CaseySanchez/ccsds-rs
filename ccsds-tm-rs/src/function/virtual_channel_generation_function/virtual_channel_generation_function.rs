pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;

use crate::function::ApplySecurity;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::VirtualChannelAccessStatusFields;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;

type GenerationError<Security> = VirtualChannelGenerationFunctionError<<Security as ApplySecurity>::Error>;

/// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
pub struct VirtualChannelGenerationFunction<'c, 'b, Security> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    space_data_link_security: Security,
    virtual_channel_frame_count: u8,
    frame_secondary_header_service_data_unit: [u8; TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH],
    frame_secondary_header_service_data_unit_supplied: bool,
    operational_control_field_service_data_unit: Option<[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>,
    buffer: &'b mut [u8],
}

impl<'c, 'b, Security: ApplySecurity> VirtualChannelGenerationFunction<'c, 'b, Security> {
    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, space_data_link_security: Security, buffer: &'b mut [u8]) -> Result<Self, GenerationError<Security>> {
        for validated in [physical_channel.validate(), master_channel.validate(), virtual_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelIdentifier);
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, Some(&virtual_channel)) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if buffer.len() != transfer_frame_layout.transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier {
            master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: virtual_channel.spacecraft_identifier },
            virtual_channel_identifier: virtual_channel.virtual_channel_identifier,
        };

        Ok(Self {
            global_virtual_channel_identifier,
            virtual_channel,
            transfer_frame_layout,
            space_data_link_security,
            virtual_channel_frame_count: 0,
            frame_secondary_header_service_data_unit: [0u8; TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH],
            frame_secondary_header_service_data_unit_supplied: false,
            operational_control_field_service_data_unit: None,
            buffer,
        })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.2.3.1 Virtual Channel Generation Function
    pub fn generate(&mut self, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, GenerationError<Security>> {
        match virtual_channel_generation_function_input {
            VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(frame_secondary_header_service_data_unit) => self.frame_secondary_header_service_data_unit(frame_secondary_header_service_data_unit),
            VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(operational_control_field_service_data_unit) => self.operational_control_field_service_data_unit(operational_control_field_service_data_unit),
            VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field, first_header_pointer } => {
                if !matches!(self.virtual_channel.data_field_content, DataFieldContent::Packets(_)) {
                    return Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent);
                }

                if transfer_frame_data_field.len() != self.transfer_frame_layout.transfer_frame_data_field_length {
                    return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength);
                }

                let virtual_channel_access_status_fields = VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS, first_header_pointer };

                self.transfer_frame(transfer_frame_data_field, SynchronizationFlag::PacketsOrIdleData, virtual_channel_access_status_fields)
            },
            VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields } => {
                if self.virtual_channel.data_field_content != DataFieldContent::VirtualChannelAccessServiceDataUnit {
                    return Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent);
                }

                if virtual_channel_access_service_data_unit.len() != self.transfer_frame_layout.transfer_frame_data_field_length {
                    return Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelAccessServiceDataUnitLength);
                }

                self.transfer_frame(virtual_channel_access_service_data_unit, SynchronizationFlag::VirtualChannelAccessServiceDataUnit, virtual_channel_access_status_fields)
            },
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.3.3 Virtual Channel Generation Function
    fn frame_secondary_header_service_data_unit(&mut self, buffer: &[u8]) -> Result<Option<&[u8]>, GenerationError<Security>> {
        if self.virtual_channel.virtual_channel_frame_secondary_header_length != Some(buffer.len()) {
            return Err(VirtualChannelGenerationFunctionError::InvalidFrameSecondaryHeaderServiceDataUnit);
        }

        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(buffer) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(VirtualChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        if let Err(frame_secondary_header_service_data_unit_error) = frame_secondary_header_service_data_unit.validate() {
            return Err(VirtualChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error));
        }

        let frame_secondary_header_service_data_unit_start = 0usize;
        let frame_secondary_header_service_data_unit_end = frame_secondary_header_service_data_unit_start + buffer.len();

        self.frame_secondary_header_service_data_unit[frame_secondary_header_service_data_unit_start..frame_secondary_header_service_data_unit_end].copy_from_slice(buffer);
        self.frame_secondary_header_service_data_unit_supplied = true;

        Ok(None)
    }

    /// CCSDS 132.0-B-3 - 4.2.3.3 Virtual Channel Generation Function
    fn operational_control_field_service_data_unit(&mut self, buffer: &[u8]) -> Result<Option<&[u8]>, GenerationError<Security>> {
        if !self.virtual_channel.presence_of_virtual_channel_operational_control_field {
            return Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit);
        }

        match <[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>::try_from(buffer) {
            Ok(operational_control_field_service_data_unit) => self.operational_control_field_service_data_unit = Some(operational_control_field_service_data_unit),
            Err(_) => return Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit),
        }

        Ok(None)
    }

    /// CCSDS 132.0-B-3 - 4.2.3.1 Virtual Channel Generation Function
    fn transfer_frame(&mut self, transfer_frame_data_field: &[u8], synchronization_flag: SynchronizationFlag, virtual_channel_access_status_fields: VirtualChannelAccessStatusFields) -> Result<Option<&[u8]>, GenerationError<Security>> {
        if self.virtual_channel.virtual_channel_frame_secondary_header_length.is_some() && !self.frame_secondary_header_service_data_unit_supplied {
            return Err(VirtualChannelGenerationFunctionError::MissingFrameSecondaryHeaderServiceDataUnit);
        }

        if self.virtual_channel.presence_of_virtual_channel_operational_control_field && self.operational_control_field_service_data_unit.is_none() {
            return Err(VirtualChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit);
        }

        self.buffer.fill(0);

        if let Err(virtual_channel_generation_function_error) = self.transfer_frame_primary_header(synchronization_flag, virtual_channel_access_status_fields) {
            return Err(virtual_channel_generation_function_error);
        }

        let transfer_frame_layout = self.transfer_frame_layout;
        let transfer_frame_secondary_header_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_layout.transfer_frame_secondary_header_length;

        if self.virtual_channel.virtual_channel_frame_secondary_header_length.is_some() {
            let frame_secondary_header_service_data_unit_start = 0usize;
            let frame_secondary_header_service_data_unit_end = frame_secondary_header_service_data_unit_start + transfer_frame_layout.transfer_frame_secondary_header_length;

            self.buffer[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end].copy_from_slice(&self.frame_secondary_header_service_data_unit[frame_secondary_header_service_data_unit_start..frame_secondary_header_service_data_unit_end]);
        }

        let transfer_frame_data_field_start = transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_layout.transfer_frame_data_field_end();

        self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(transfer_frame_data_field);

        if let Some(operational_control_field_service_data_unit) = &self.operational_control_field_service_data_unit {
            let operational_control_field_start = transfer_frame_layout.operational_control_field_start();
            let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;

            self.buffer[operational_control_field_start..operational_control_field_end].copy_from_slice(operational_control_field_service_data_unit);
        }

        if self.virtual_channel.space_data_link_security.is_some()
            && let Err(apply_security_error) = self.space_data_link_security.apply_security(self.buffer, transfer_frame_layout.security_header_start(), transfer_frame_data_field_end, &self.global_virtual_channel_identifier)
        {
            return Err(VirtualChannelGenerationFunctionError::ApplySecurityError(apply_security_error));
        }

        self.virtual_channel_frame_count = self.virtual_channel_frame_count.wrapping_add(1);

        Ok(Some(self.buffer))
    }

    /// CCSDS 132.0-B-3 - 4.2.3.1 Virtual Channel Generation Function
    fn transfer_frame_primary_header(&mut self, synchronization_flag: SynchronizationFlag, virtual_channel_access_status_fields: VirtualChannelAccessStatusFields) -> Result<(), GenerationError<Security>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_secondary_header_length = self.transfer_frame_layout.transfer_frame_secondary_header_length;
        let operational_control_field_length = self.transfer_frame_layout.operational_control_field_length;
        let virtual_channel_frame_count = self.virtual_channel_frame_count;

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        if let Err(master_channel_identifier_error) = transfer_frame_primary_header.master_channel_identifier_mut().set_spacecraft_identifier(self.virtual_channel.spacecraft_identifier) {
            return Err(VirtualChannelGenerationFunctionError::MasterChannelIdentifierError(master_channel_identifier_error));
        }

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_virtual_channel_identifier(self.virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        transfer_frame_primary_header.set_operational_control_field_flag(if operational_control_field_length > 0 { OperationalControlFieldFlag::Present } else { OperationalControlFieldFlag::Absent });
        transfer_frame_primary_header.set_virtual_channel_frame_count(virtual_channel_frame_count);

        let mut transfer_frame_data_field_status = transfer_frame_primary_header.transfer_frame_data_field_status_mut();

        transfer_frame_data_field_status.set_transfer_frame_secondary_header_flag(if transfer_frame_secondary_header_length > 0 { TransferFrameSecondaryHeaderFlag::Present } else { TransferFrameSecondaryHeaderFlag::Absent });
        transfer_frame_data_field_status.set_synchronization_flag(synchronization_flag);

        for set in [transfer_frame_data_field_status.set_packet_order_flag(virtual_channel_access_status_fields.packet_order_flag), transfer_frame_data_field_status.set_segment_length_identifier(virtual_channel_access_status_fields.segment_length_identifier), transfer_frame_data_field_status.set_first_header_pointer(virtual_channel_access_status_fields.first_header_pointer)] {
            if let Err(transfer_frame_data_field_status_error) = set {
                return Err(VirtualChannelGenerationFunctionError::TransferFrameDataFieldStatusError(transfer_frame_data_field_status_error));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::ApplySecurity;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::test::global_virtual_channel_identifier;

    struct TestSecurity;

    impl ApplySecurity for TestSecurity {
        type Error = ();

        fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
            transfer_frame[security_header_start] = 0xEE;
            transfer_frame[transfer_frame_data_field_end] = 0xFF;

            Ok(transfer_frame)
        }
    }

    fn generate<'b, Security: ApplySecurity>(virtual_channel_generation_function: &'b mut VirtualChannelGenerationFunction<'static, '_, Security>, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> &'b [u8] {
        match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => panic!("missing transfer frame"),
            Err(_) => panic!("generate failed"),
        }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 16];

        assert!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(None, false, None), NoSpaceDataLinkSecurity, &mut buffer).is_ok());
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(Some(1), false, None), NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidFrameSecondaryHeaderLength))));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), VirtualChannelManagedParameters { virtual_channel_identifier: 2, ..virtual_channel(None, false, None) }, NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(Some(2), false), virtual_channel(Some(2), false, None), NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::SimultaneousFrameSecondaryHeaderServices))));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(None, false, None), NoSpaceDataLinkSecurity, &mut buffer[..15]), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameBufferLength)));
    }

    #[test]
    fn generates_transfer_frames_from_transfer_frame_data_fields() {
        let mut buffer = [0u8; 16];

        let mut virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(None, false, None), NoSpaceDataLinkSecurity, &mut buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
        };

        assert!(virtual_channel_generation_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel_generation_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert_eq!(virtual_channel_generation_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 1));
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xA0; 8], first_header_pointer: 0x102 }), &[0x00, 0x12, 0x00, 0x00, 0x19, 0x02, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0x00, 0x00]);
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xB0; 8], first_header_pointer: 0x7FF }), &[0x00, 0x12, 0x00, 0x01, 0x1F, 0xFF, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0x00, 0x00]);
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xB0; 7], first_header_pointer: 0 }), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &[0xB0; 8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 0, first_header_pointer: 0 } }), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));
    }

    #[test]
    fn generates_transfer_frames_from_virtual_channel_access_service_data_units() {
        let mut buffer = [0u8; 16];
        let virtual_channel = VirtualChannelManagedParameters { data_field_content: DataFieldContent::VirtualChannelAccessServiceDataUnit, ..virtual_channel(None, false, None) };

        let mut virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel, NoSpaceDataLinkSecurity, &mut buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
        };

        let virtual_channel_access_status_fields = VirtualChannelAccessStatusFields { packet_order_flag: 1, segment_length_identifier: 2, first_header_pointer: 0x345 };

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &[0xC0; 8], virtual_channel_access_status_fields }), &[0x00, 0x12, 0x00, 0x00, 0x73, 0x45, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0x00, 0x00]);
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &[0xC0; 9], virtual_channel_access_status_fields }), Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelAccessServiceDataUnitLength)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xC0; 8], first_header_pointer: 0 }), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));
    }

    #[test]
    fn inserts_frame_secondary_header_and_operational_control_field() {
        let mut buffer = [0u8; 18];

        let mut virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel(18), master_channel(None, false), virtual_channel(Some(2), true, None), NoSpaceDataLinkSecurity, &mut buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
        };

        let transfer_frame_data_field = VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xA0; 4], first_header_pointer: 0 };

        assert!(matches!(virtual_channel_generation_function.generate(transfer_frame_data_field), Err(VirtualChannelGenerationFunctionError::MissingFrameSecondaryHeaderServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x01, 0xAB, 0xCD])), Err(VirtualChannelGenerationFunctionError::InvalidFrameSecondaryHeaderServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x41, 0xAB])), Err(VirtualChannelGenerationFunctionError::FrameSecondaryHeaderServiceDataUnitError(_))));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x01, 0xAB])), Ok(None)));
        assert!(matches!(virtual_channel_generation_function.generate(transfer_frame_data_field), Err(VirtualChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 3])), Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01, 0x02, 0x03, 0x04])), Ok(None)));
        assert_eq!(generate(&mut virtual_channel_generation_function, transfer_frame_data_field), &[0x00, 0x13, 0x00, 0x00, 0x98, 0x00, 0x01, 0xAB, 0xA0, 0xA0, 0xA0, 0xA0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00]);
    }

    #[test]
    fn rejects_operational_control_field_without_virtual_channel_operational_control_field() {
        let mut buffer = [0u8; 16];

        let mut virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(None, false, None), NoSpaceDataLinkSecurity, &mut buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
        };

        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 4])), Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(&[0x01, 0xAB])), Err(VirtualChannelGenerationFunctionError::InvalidFrameSecondaryHeaderServiceDataUnit)));
    }

    #[test]
    fn applies_security() {
        let mut buffer = [0u8; 22];
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };

        let mut virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel(22), master_channel(None, false), virtual_channel(None, false, Some(space_data_link_security)), TestSecurity, &mut buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
        };

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: &[0xA0; 4], first_header_pointer: 0 }), &[0x00, 0x12, 0x00, 0x00, 0x18, 0x00, 0xEE, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    }
}
