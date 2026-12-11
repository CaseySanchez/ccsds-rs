pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;

use crate::function::ApplySecurity;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_2;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalVirtualChannelIdentifier;

type GenerationError<Security> = VirtualChannelGenerationFunctionError<<Security as ApplySecurity>::Error>;

/// CCSDS 732.0-B-5 - 4.2.4 Virtual Channel Generation Function
pub struct VirtualChannelGenerationFunction<'c, 'b, Security> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    replay_flag: ReplayFlag,
    virtual_channel_frame_count_cycle_use_flag: VirtualChannelFrameCountCycleUseFlag,
    space_data_link_security: Security,
    virtual_channel_frame_count: u32,
    virtual_channel_frame_count_cycle: u8,
    operational_control_field_service_data_unit: Option<[u8; OPERATIONAL_CONTROL_FIELD_LENGTH]>,
    buffer: &'b mut [u8],
}

impl<'c, 'b, Security: ApplySecurity> VirtualChannelGenerationFunction<'c, 'b, Security> {
    /// CCSDS 732.0-B-5 - 4.2.4 Virtual Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, replay_flag: ReplayFlag, virtual_channel_frame_count_cycle_use_flag: VirtualChannelFrameCountCycleUseFlag, space_data_link_security: Security, buffer: &'b mut [u8]) -> Result<Self, GenerationError<Security>> {
        for validated in [physical_channel.validate(), master_channel.validate(), virtual_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelIdentifier);
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, Some(&virtual_channel)) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if buffer.len() != transfer_frame_layout.transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self {
            global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(),
            virtual_channel,
            transfer_frame_layout,
            replay_flag,
            virtual_channel_frame_count_cycle_use_flag,
            space_data_link_security,
            virtual_channel_frame_count: 0,
            virtual_channel_frame_count_cycle: 0,
            operational_control_field_service_data_unit: None,
            buffer,
        })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 5.4 Managed Parameters for a Virtual Channel
    pub fn data_field_content(&self) -> DataFieldContent<'c> {
        self.virtual_channel.data_field_content
    }

    /// CCSDS 732.0-B-5 - 4.2.4.1 Virtual Channel Generation Function
    pub fn generate(&mut self, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, GenerationError<Security>> {
        let data_field_content = self.virtual_channel.data_field_content;

        match (virtual_channel_generation_function_input, data_field_content) {
            (VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(operational_control_field_service_data_unit), _) => self.operational_control_field_service_data_unit(operational_control_field_service_data_unit),
            (VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(transfer_frame_data_field), DataFieldContent::MultiplexingProtocolDataUnit { .. })
            | (VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(transfer_frame_data_field), DataFieldContent::BitstreamProtocolDataUnit { .. })
            | (VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(transfer_frame_data_field), DataFieldContent::VirtualChannelAccessServiceDataUnit) => {
                if transfer_frame_data_field.len() != self.transfer_frame_layout.transfer_frame_data_field_length {
                    return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength);
                }

                self.transfer_frame(transfer_frame_data_field, &[])
            },
            (VirtualChannelGenerationFunctionInput::IdleData, DataFieldContent::IdleData { idle_pattern }) => self.transfer_frame(&[], idle_pattern),
            _ => Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent),
        }
    }

    /// CCSDS 732.0-B-5 - 4.2.4.2 Virtual Channel Generation Function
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

    /// CCSDS 732.0-B-5 - 4.2.4.1 Virtual Channel Generation Function
    fn transfer_frame(&mut self, transfer_frame_data_field: &[u8], idle_pattern: &[u8]) -> Result<Option<&[u8]>, GenerationError<Security>> {
        if self.virtual_channel.presence_of_virtual_channel_operational_control_field && self.operational_control_field_service_data_unit.is_none() {
            return Err(VirtualChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit);
        }

        self.buffer.fill(0);

        if let Err(virtual_channel_generation_function_error) = self.transfer_frame_primary_header() {
            return Err(virtual_channel_generation_function_error);
        }

        let transfer_frame_layout = self.transfer_frame_layout;
        let transfer_frame_data_field_start = transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_layout.transfer_frame_data_field_end();

        if idle_pattern.is_empty() {
            self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(transfer_frame_data_field);
        } else {
            for (index, octet) in self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end].iter_mut().enumerate() {
                *octet = idle_pattern[index % idle_pattern.len()];
            }
        }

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

        self.virtual_channel_frame_count = (self.virtual_channel_frame_count + 1) & VIRTUAL_CHANNEL_FRAME_COUNT_MAXIMUM;

        if self.virtual_channel_frame_count == 0 && self.virtual_channel_frame_count_cycle_use_flag == VirtualChannelFrameCountCycleUseFlag::Used {
            self.virtual_channel_frame_count_cycle = (self.virtual_channel_frame_count_cycle + 1) & VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_MAXIMUM;
        }

        Ok(Some(self.buffer))
    }

    /// CCSDS 732.0-B-5 - 4.2.4.1 Virtual Channel Generation Function
    fn transfer_frame_primary_header(&mut self) -> Result<(), GenerationError<Security>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_layout.transfer_frame_primary_header_length;
        let virtual_channel_frame_count = self.virtual_channel_frame_count;
        let virtual_channel_frame_count_cycle = self.virtual_channel_frame_count_cycle;

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        transfer_frame_primary_header.set_replay_flag(self.replay_flag);
        transfer_frame_primary_header.set_virtual_channel_frame_count_cycle_use_flag(self.virtual_channel_frame_count_cycle_use_flag);

        for set in [
            transfer_frame_primary_header.set_transfer_frame_version_number(TRANSFER_FRAME_VERSION_NUMBER_VERSION_2),
            transfer_frame_primary_header.set_spacecraft_identifier(self.virtual_channel.spacecraft_identifier),
            transfer_frame_primary_header.set_virtual_channel_identifier(self.virtual_channel.virtual_channel_identifier),
            transfer_frame_primary_header.set_virtual_channel_frame_count(virtual_channel_frame_count),
            transfer_frame_primary_header.set_virtual_channel_frame_count_cycle(virtual_channel_frame_count_cycle),
        ] {
            if let Err(transfer_frame_primary_header_error) = set {
                return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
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
    use crate::function::managed_parameters::test::IDLE_PATTERN;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexing_protocol_data_unit;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
    use crate::service::GlobalVirtualChannelIdentifier;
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

    fn virtual_channel_generation_function<'b, Security: ApplySecurity>(transfer_frame_length: usize, virtual_channel: VirtualChannelManagedParameters<'static>, replay_flag: ReplayFlag, virtual_channel_frame_count_cycle_use_flag: VirtualChannelFrameCountCycleUseFlag, space_data_link_security: Security, buffer: &'b mut [u8]) -> VirtualChannelGenerationFunction<'static, 'b, Security> {
        match VirtualChannelGenerationFunction::new(physical_channel(transfer_frame_length), master_channel(virtual_channel.spacecraft_identifier), virtual_channel, replay_flag, virtual_channel_frame_count_cycle_use_flag, space_data_link_security, buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(_) => panic!("invalid virtual channel generation function"),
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
        let virtual_channel_1 = virtual_channel(1, multiplexing_protocol_data_unit(), false, None);

        assert!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(1), virtual_channel_1, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer).is_ok());
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(1), virtual_channel(63, multiplexing_protocol_data_unit(), false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidVirtualChannelIdentifier))));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(1), virtual_channel(4, multiplexing_protocol_data_unit(), false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(2), virtual_channel_1, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(10), master_channel(1), virtual_channel_1, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer[..10]), Err(VirtualChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameLength))));
        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(16), master_channel(1), virtual_channel_1, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer[..15]), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameBufferLength)));
    }

    #[test]
    fn generates_transfer_frames_from_multiplexing_protocol_data_units() {
        let mut buffer = [0u8; 16];
        let mut virtual_channel_generation_function = virtual_channel_generation_function(16, virtual_channel(1, multiplexing_protocol_data_unit(), false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer);

        assert!(virtual_channel_generation_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel_generation_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert_eq!(virtual_channel_generation_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 1));
        assert!(matches!(virtual_channel_generation_function.data_field_content(), DataFieldContent::MultiplexingProtocolDataUnit { .. }));
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8])), &[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0x00, 0x00]);
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xB0; 8])), &[0x40, 0x41, 0x00, 0x00, 0x01, 0x00, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0, 0x00, 0x00]);
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xB0; 7])), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(&[0xB0; 8])), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(&[0xB0; 8])), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::IdleData), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));
    }

    #[test]
    fn generates_transfer_frames_from_bitstream_protocol_data_units_and_virtual_channel_access_service_data_units() {
        let mut buffer_1 = [0u8; 16];
        let mut virtual_channel_generation_function_1 = virtual_channel_generation_function(16, virtual_channel(2, DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &IDLE_PATTERN }, false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer_1);

        assert_eq!(generate(&mut virtual_channel_generation_function_1, VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(&[0xC0; 8])), &[0x40, 0x42, 0x00, 0x00, 0x00, 0x00, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0x00, 0x00]);
        assert!(matches!(virtual_channel_generation_function_1.generate(VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xC0; 8])), Err(VirtualChannelGenerationFunctionError::InvalidDataFieldContent)));

        let mut buffer_2 = [0u8; 16];
        let mut virtual_channel_generation_function_2 = virtual_channel_generation_function(16, virtual_channel(3, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer_2);

        assert_eq!(generate(&mut virtual_channel_generation_function_2, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(&[0xD0; 8])), &[0x40, 0x43, 0x00, 0x00, 0x00, 0x00, 0xD0, 0xD0, 0xD0, 0xD0, 0xD0, 0xD0, 0xD0, 0xD0, 0x00, 0x00]);
        assert!(matches!(virtual_channel_generation_function_2.generate(VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(&[0xD0; 9])), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength)));
    }

    #[test]
    fn generates_transfer_frames_containing_idle_data() {
        let mut buffer = [0u8; 13];
        let mut virtual_channel_generation_function = virtual_channel_generation_function(13, virtual_channel(0, DataFieldContent::IdleData { idle_pattern: &IDLE_PATTERN }, false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer);

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::IdleData), &[0x40, 0x40, 0x00, 0x00, 0x00, 0x00, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0x00, 0x00]);
    }

    #[test]
    fn sets_signaling_field_and_spacecraft_identifier() {
        let mut buffer = [0u8; 16];
        let virtual_channel = VirtualChannelManagedParameters { spacecraft_identifier: 0x2AA, ..virtual_channel(1, multiplexing_protocol_data_unit(), false, None) };
        let mut virtual_channel_generation_function = virtual_channel_generation_function(16, virtual_channel, ReplayFlag::ReplayTransferFrame, VirtualChannelFrameCountCycleUseFlag::Used, NoSpaceDataLinkSecurity, &mut buffer);

        virtual_channel_generation_function.virtual_channel_frame_count = 0xFF_FFFF;

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x6A, 0x81, 0xFF, 0xFF, 0xFF, 0xE0]);
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x6A, 0x81, 0x00, 0x00, 0x00, 0xE1]);

        virtual_channel_generation_function.virtual_channel_frame_count = 0xFF_FFFF;
        virtual_channel_generation_function.virtual_channel_frame_count_cycle = 0xF;

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x6A, 0x81, 0xFF, 0xFF, 0xFF, 0xEF]);
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x6A, 0x81, 0x00, 0x00, 0x00, 0xE0]);
    }

    #[test]
    fn does_not_increment_unused_virtual_channel_frame_count_cycle() {
        let mut buffer = [0u8; 16];
        let mut virtual_channel_generation_function = virtual_channel_generation_function(16, virtual_channel(1, multiplexing_protocol_data_unit(), false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer);

        virtual_channel_generation_function.virtual_channel_frame_count = 0xFF_FFFF;

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x40, 0x41, 0xFF, 0xFF, 0xFF, 0x00]);
        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]))[..6], [0x40, 0x41, 0x00, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn inserts_operational_control_field() {
        let mut buffer = [0u8; 20];
        let mut virtual_channel_generation_function = virtual_channel_generation_function(20, virtual_channel(1, multiplexing_protocol_data_unit(), true, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer);
        let multiplexing_protocol_data_unit = VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(&[0xA0; 8]);

        assert!(matches!(virtual_channel_generation_function.generate(multiplexing_protocol_data_unit), Err(VirtualChannelGenerationFunctionError::MissingOperationalControlFieldServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 3])), Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit)));
        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01, 0x02, 0x03, 0x04])), Ok(None)));
        assert_eq!(generate(&mut virtual_channel_generation_function, multiplexing_protocol_data_unit), &[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00]);
    }

    #[test]
    fn rejects_operational_control_field_without_virtual_channel_operational_control_field() {
        let mut buffer = [0u8; 16];
        let mut virtual_channel_generation_function = virtual_channel_generation_function(16, virtual_channel(1, multiplexing_protocol_data_unit(), false, None), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut buffer);

        assert!(matches!(virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(&[0x01; 4])), Err(VirtualChannelGenerationFunctionError::InvalidOperationalControlFieldServiceDataUnit)));
    }

    #[test]
    fn applies_security() {
        let mut buffer = [0u8; 22];
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };
        let mut virtual_channel_generation_function = virtual_channel_generation_function(22, virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, Some(space_data_link_security)), ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, TestSecurity, &mut buffer);

        assert_eq!(generate(&mut virtual_channel_generation_function, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(&[0xA0; 4])), &[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0xEE, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    }
}
