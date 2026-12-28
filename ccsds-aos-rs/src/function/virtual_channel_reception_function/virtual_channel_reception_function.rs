pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;

use crate::function::ProcessSecurity;
use crate::function::VirtualChannelFrameCount;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;

type ReceptionError<Security> = VirtualChannelReceptionFunctionError<<Security as ProcessSecurity>::Error>;

/// CCSDS 732.0-B-5 - 4.3.4 Virtual Channel Reception Function
pub struct VirtualChannelReceptionFunction<'c, Security> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    space_data_link_security: Security,
    virtual_channel_frame_count: Option<VirtualChannelFrameCount>,
}

impl<'c, Security: ProcessSecurity> VirtualChannelReceptionFunction<'c, Security> {
    /// CCSDS 732.0-B-5 - 4.3.4 Virtual Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, space_data_link_security: Security) -> Result<Self, ReceptionError<Security>> {
        for validated in [physical_channel.validate(), master_channel.validate(), virtual_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier);
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, Some(&virtual_channel)) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        Ok(Self { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), virtual_channel, transfer_frame_layout, space_data_link_security, virtual_channel_frame_count: None })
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

    /// CCSDS 732.0-B-5 - 4.3.4.2 Virtual Channel Reception Function
    pub fn receive<'a>(&mut self, transfer_frame: &'a mut [u8]) -> Result<VirtualChannelReceptionOutput<'a>, ReceptionError<Security>> {
        if transfer_frame.len() != self.transfer_frame_layout.transfer_frame_length {
            return Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength);
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        if GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header) != self.global_virtual_channel_identifier {
            return Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier);
        }

        let virtual_channel_frame_count = VirtualChannelFrameCount::from_transfer_frame_primary_header(&transfer_frame_primary_header);
        let transfer_frame_layout = self.transfer_frame_layout;
        let global_virtual_channel_identifier = self.global_virtual_channel_identifier;

        let secured_start = 0usize;
        let secured_end = transfer_frame_layout.operational_control_field_start();

        if self.virtual_channel.space_data_link_security.is_some()
            && let Err(process_security_error) = self.space_data_link_security.process_security(&mut transfer_frame[secured_start..secured_end], transfer_frame_layout.security_header_start(), &global_virtual_channel_identifier)
        {
            return Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(process_security_error));
        }

        let loss_flag = match &self.virtual_channel_frame_count {
            Some(previous_virtual_channel_frame_count) => !virtual_channel_frame_count.follows(previous_virtual_channel_frame_count),
            None => false,
        };

        self.virtual_channel_frame_count = Some(virtual_channel_frame_count);

        let transfer_frame: &'a [u8] = transfer_frame;
        let transfer_frame_data_field_start = transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_layout.transfer_frame_data_field_end();
        let operational_control_field_start = transfer_frame_layout.operational_control_field_start();
        let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;
        let transfer_frame_data_field = &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end];

        let operational_control_field_service_data_unit = if self.virtual_channel.presence_of_virtual_channel_operational_control_field { Some(&transfer_frame[operational_control_field_start..operational_control_field_end]) } else { None };

        let data_unit = match self.virtual_channel.data_field_content {
            DataFieldContent::MultiplexingProtocolDataUnit { .. } => VirtualChannelReceptionDataUnit::MultiplexingProtocolDataUnit(transfer_frame_data_field),
            DataFieldContent::BitstreamProtocolDataUnit { .. } => VirtualChannelReceptionDataUnit::BitstreamProtocolDataUnit(transfer_frame_data_field),
            DataFieldContent::VirtualChannelAccessServiceDataUnit => VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit(transfer_frame_data_field),
            DataFieldContent::IdleData { .. } => VirtualChannelReceptionDataUnit::IdleData,
        };

        Ok(VirtualChannelReceptionOutput { global_virtual_channel_identifier, data_unit, operational_control_field_service_data_unit, loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::ProcessSecurity;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::test::IDLE_PATTERN;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexing_protocol_data_unit;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::test::global_virtual_channel_identifier;

    /// Accepts a payload of `payload_length` octets.
    struct PayloadSecurity {
        payload_length: usize,
    }

    impl ProcessSecurity for PayloadSecurity {
        type Error = usize;

        fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], _security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
            match transfer_frame.len() == self.payload_length {
                true => Ok(transfer_frame),
                false => Err(transfer_frame.len()),
            }
        }
    }

    struct TestSecurity {
        verified: bool,
    }

    impl ProcessSecurity for TestSecurity {
        type Error = ();

        fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
            if !self.verified {
                return Err(());
            }

            transfer_frame[security_header_start + 2] ^= 0xFF;

            Ok(transfer_frame)
        }
    }

    fn virtual_channel_reception_function<Security: ProcessSecurity>(transfer_frame_length: usize, data_field_content: DataFieldContent<'static>, presence_of_virtual_channel_operational_control_field: bool, space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>, security: Security) -> VirtualChannelReceptionFunction<'static, Security> {
        match VirtualChannelReceptionFunction::new(physical_channel(transfer_frame_length), master_channel(1), virtual_channel(1, data_field_content, presence_of_virtual_channel_operational_control_field, space_data_link_security), security) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(_) => panic!("invalid virtual channel reception function"),
        }
    }

    fn transfer_frame(virtual_channel_frame_count: u8, signaling_field: u8) -> [u8; 16] {
        [0x40, 0x41, 0x00, 0x00, virtual_channel_frame_count, signaling_field, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0x00, 0x00]
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(1), virtual_channel(1, multiplexing_protocol_data_unit(), false, None), NoSpaceDataLinkSecurity).is_ok());
        assert!(matches!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(1), virtual_channel(4, multiplexing_protocol_data_unit(), false, None), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(2), virtual_channel(1, multiplexing_protocol_data_unit(), false, None), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelReceptionFunction::new(physical_channel(10), master_channel(1), virtual_channel(1, multiplexing_protocol_data_unit(), false, None), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn receives_multiplexing_protocol_data_units() {
        let mut virtual_channel_reception_function = virtual_channel_reception_function(16, multiplexing_protocol_data_unit(), false, None, NoSpaceDataLinkSecurity);

        assert!(virtual_channel_reception_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel_reception_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert_eq!(virtual_channel_reception_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 1));
        assert!(matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::MultiplexingProtocolDataUnit { .. }));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame(0, 0x00)), Ok(VirtualChannelReceptionOutput { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), data_unit: VirtualChannelReceptionDataUnit::MultiplexingProtocolDataUnit(&[0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7]), operational_control_field_service_data_unit: None, loss_flag: false }));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame(1, 0x00)).map(|output| output.loss_flag), Ok(false));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame(3, 0x00)).map(|output| output.loss_flag), Ok(true));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame(4, 0x40)).map(|output| output.loss_flag), Ok(false));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame(5, 0x41)).map(|output| output.loss_flag), Ok(true));
    }

    #[test]
    fn rejects_invalid_transfer_frames() {
        let mut virtual_channel_reception_function = virtual_channel_reception_function(16, multiplexing_protocol_data_unit(), false, None, NoSpaceDataLinkSecurity);
        let mut invalid_virtual_channel_identifier = transfer_frame(0, 0x00);

        invalid_virtual_channel_identifier[1] = 0x42;

        assert!(matches!(virtual_channel_reception_function.receive(&mut invalid_virtual_channel_identifier), Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(virtual_channel_reception_function.receive(&mut transfer_frame(0, 0x00)[..15]), Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength)));
    }

    #[test]
    fn receives_other_data_field_contents() {
        let mut bitstream = virtual_channel_reception_function(16, DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &IDLE_PATTERN }, false, None, NoSpaceDataLinkSecurity);
        let mut virtual_channel_access = virtual_channel_reception_function(16, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None, NoSpaceDataLinkSecurity);
        let mut idle_data = virtual_channel_reception_function(16, DataFieldContent::IdleData { idle_pattern: &IDLE_PATTERN }, false, None, NoSpaceDataLinkSecurity);

        assert_eq!(bitstream.receive(&mut transfer_frame(0, 0x00)).map(|output| output.data_unit), Ok(VirtualChannelReceptionDataUnit::BitstreamProtocolDataUnit(&[0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7])));
        assert_eq!(virtual_channel_access.receive(&mut transfer_frame(0, 0x00)).map(|output| output.data_unit), Ok(VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit(&[0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7])));
        assert_eq!(idle_data.receive(&mut transfer_frame(0, 0x00)).map(|output| output.data_unit), Ok(VirtualChannelReceptionDataUnit::IdleData));
    }

    #[test]
    fn extracts_operational_control_field_service_data_units() {
        let mut virtual_channel_reception_function = virtual_channel_reception_function(16, multiplexing_protocol_data_unit(), true, None, NoSpaceDataLinkSecurity);
        let mut transfer_frame = [0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0xA0, 0xA1, 0xA2, 0xA3, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00];

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame), Ok(VirtualChannelReceptionOutput { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), data_unit: VirtualChannelReceptionDataUnit::MultiplexingProtocolDataUnit(&[0xA0, 0xA1, 0xA2, 0xA3]), operational_control_field_service_data_unit: Some(&[0x01, 0x02, 0x03, 0x04]), loss_flag: false }));
    }

    #[test]
    fn processes_security() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };
        let mut verified = virtual_channel_reception_function(22, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, Some(space_data_link_security), TestSecurity { verified: true });
        let mut rejected = virtual_channel_reception_function(22, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, Some(space_data_link_security), TestSecurity { verified: false });
        let mut transfer_frame_1 = [0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0xEE, 0x00, 0x5F, 0xA0, 0xA0, 0xA0, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut transfer_frame_2 = transfer_frame_1;

        assert_eq!(verified.receive(&mut transfer_frame_1).map(|output| output.data_unit), Ok(VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit(&[0xA0, 0xA0, 0xA0, 0xA0])));
        assert!(matches!(rejected.receive(&mut transfer_frame_2), Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(()))));
    }

    #[test]
    fn ends_the_process_security_payload_with_the_security_trailer() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };

        let mut virtual_channel_reception_function = virtual_channel_reception_function(26, DataFieldContent::VirtualChannelAccessServiceDataUnit, true, Some(space_data_link_security), PayloadSecurity { payload_length: 20 });
        let mut transfer_frame = [0u8; 26];

        transfer_frame[..2].copy_from_slice(&[0x40, 0x41]);

        // The Operational Control Field and the Frame Error Control Field follow the payload.
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|output| output.operational_control_field_service_data_unit), Ok(Some(&[0u8; 4][..])));
    }
}
