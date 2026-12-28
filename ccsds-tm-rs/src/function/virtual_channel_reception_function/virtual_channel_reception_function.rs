pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionOutput;

use crate::function::ProcessSecurity;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::VirtualChannelAccessStatusFields;

type ReceptionError<Security> = VirtualChannelReceptionFunctionError<<Security as ProcessSecurity>::Error>;

/// CCSDS 132.0-B-3 - 4.3.3 Virtual Channel Reception Function
pub struct VirtualChannelReceptionFunction<'c, Security> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    space_data_link_security: Security,
    virtual_channel_frame_count: Option<u8>,
}

impl<'c, Security: ProcessSecurity> VirtualChannelReceptionFunction<'c, Security> {
    /// CCSDS 132.0-B-3 - 4.3.3 Virtual Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, space_data_link_security: Security) -> Result<Self, ReceptionError<Security>> {
        for validated in [physical_channel.validate(), master_channel.validate(), virtual_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if virtual_channel.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier);
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, Some(&virtual_channel)) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier {
            master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: virtual_channel.spacecraft_identifier },
            virtual_channel_identifier: virtual_channel.virtual_channel_identifier,
        };

        Ok(Self { global_virtual_channel_identifier, virtual_channel, transfer_frame_layout, space_data_link_security, virtual_channel_frame_count: None })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 5.3 Managed Parameters for a Virtual Channel
    pub fn data_field_content(&self) -> DataFieldContent<'c> {
        self.virtual_channel.data_field_content
    }

    /// CCSDS 132.0-B-3 - 4.3.3.2 Virtual Channel Reception Function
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

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier { master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header), virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier() };

        if global_virtual_channel_identifier != self.global_virtual_channel_identifier {
            return Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier);
        }

        let transfer_frame_data_field_status = transfer_frame_primary_header.transfer_frame_data_field_status();
        let transfer_frame_secondary_header_flag = if self.transfer_frame_layout.transfer_frame_secondary_header_length > 0 { TransferFrameSecondaryHeaderFlag::Present } else { TransferFrameSecondaryHeaderFlag::Absent };
        let operational_control_field_flag = if self.transfer_frame_layout.operational_control_field_length > 0 { OperationalControlFieldFlag::Present } else { OperationalControlFieldFlag::Absent };

        if transfer_frame_data_field_status.transfer_frame_secondary_header_flag() != transfer_frame_secondary_header_flag {
            return Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameSecondaryHeaderFlag);
        }

        if transfer_frame_primary_header.operational_control_field_flag() != operational_control_field_flag {
            return Err(VirtualChannelReceptionFunctionError::InvalidOperationalControlFieldFlag);
        }

        let synchronization_flag = transfer_frame_data_field_status.synchronization_flag();
        let virtual_channel_access_status_fields = VirtualChannelAccessStatusFields { packet_order_flag: transfer_frame_data_field_status.packet_order_flag(), segment_length_identifier: transfer_frame_data_field_status.segment_length_identifier(), first_header_pointer: transfer_frame_data_field_status.first_header_pointer() };
        let virtual_channel_frame_count = transfer_frame_primary_header.virtual_channel_frame_count();

        if !matches!((self.virtual_channel.data_field_content, synchronization_flag), (DataFieldContent::Packets(_), SynchronizationFlag::PacketsOrIdleData) | (DataFieldContent::VirtualChannelAccessServiceDataUnit, SynchronizationFlag::VirtualChannelAccessServiceDataUnit)) {
            return Err(VirtualChannelReceptionFunctionError::InvalidSynchronizationFlag);
        }

        let transfer_frame_layout = self.transfer_frame_layout;

        let secured_start = 0usize;
        let secured_end = transfer_frame_layout.operational_control_field_start();

        if self.virtual_channel.space_data_link_security.is_some()
            && let Err(process_security_error) = self.space_data_link_security.process_security(&mut transfer_frame[secured_start..secured_end], transfer_frame_layout.security_header_start(), &global_virtual_channel_identifier)
        {
            return Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(process_security_error));
        }

        let loss_flag = match self.virtual_channel_frame_count {
            Some(previous_virtual_channel_frame_count) => virtual_channel_frame_count != previous_virtual_channel_frame_count.wrapping_add(1),
            None => false,
        };

        self.virtual_channel_frame_count = Some(virtual_channel_frame_count);

        let transfer_frame: &'a [u8] = transfer_frame;
        let transfer_frame_secondary_header_start = transfer_frame_primary_header_end;
        let transfer_frame_secondary_header_end = transfer_frame_secondary_header_start + transfer_frame_layout.transfer_frame_secondary_header_length;
        let transfer_frame_data_field_start = transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_layout.transfer_frame_data_field_end();
        let operational_control_field_start = transfer_frame_layout.operational_control_field_start();
        let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;

        let frame_secondary_header_service_data_unit = if self.virtual_channel.virtual_channel_frame_secondary_header_length.is_some() { Some(&transfer_frame[transfer_frame_secondary_header_start..transfer_frame_secondary_header_end]) } else { None };
        let operational_control_field_service_data_unit = if self.virtual_channel.presence_of_virtual_channel_operational_control_field { Some(&transfer_frame[operational_control_field_start..operational_control_field_end]) } else { None };
        let transfer_frame_data_field = &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end];

        let data_unit = match synchronization_flag {
            SynchronizationFlag::PacketsOrIdleData => VirtualChannelReceptionDataUnit::TransferFrameDataField(TransferFrameDataFieldIndication { global_virtual_channel_identifier, transfer_frame_data_field, first_header_pointer: virtual_channel_access_status_fields.first_header_pointer, loss_flag }),
            SynchronizationFlag::VirtualChannelAccessServiceDataUnit => VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: transfer_frame_data_field, virtual_channel_access_status_fields },
        };

        Ok(VirtualChannelReceptionOutput { global_virtual_channel_identifier, data_unit, frame_secondary_header_service_data_unit, operational_control_field_service_data_unit, loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::ProcessSecurity;
    use crate::function::TransferFrameDataFieldIndication;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::VirtualChannelAccessStatusFields;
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

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(None, false), virtual_channel(None, false, None), NoSpaceDataLinkSecurity).is_ok());
        assert!(matches!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(None, false), VirtualChannelManagedParameters { virtual_channel_identifier: 2, ..virtual_channel(None, false, None) }, NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(None, true), virtual_channel(None, true, None), NoSpaceDataLinkSecurity), Err(VirtualChannelReceptionFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn receives_transfer_frame_data_fields() {
        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel(18), master_channel(None, false), virtual_channel(Some(2), true, None), NoSpaceDataLinkSecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut transfer_frame = [0x00, 0x13, 0x00, 0x00, 0x98, 0x02, 0x01, 0xAB, 0xA0, 0xA0, 0xA0, 0xA0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00];

        assert!(virtual_channel_reception_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel_reception_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert!(matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::Packets(_)));

        match virtual_channel_reception_function.receive(&mut transfer_frame) {
            Ok(virtual_channel_reception_output) => {
                assert_eq!(virtual_channel_reception_output.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
                assert_eq!(virtual_channel_reception_output.data_unit, VirtualChannelReceptionDataUnit::TransferFrameDataField(TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), transfer_frame_data_field: &[0xA0; 4], first_header_pointer: 2, loss_flag: false }));
                assert_eq!(virtual_channel_reception_output.frame_secondary_header_service_data_unit, Some(&[0x01, 0xAB][..]));
                assert_eq!(virtual_channel_reception_output.operational_control_field_service_data_unit, Some(&[0x01, 0x02, 0x03, 0x04][..]));
                assert!(!virtual_channel_reception_output.loss_flag);
            },
            Err(virtual_channel_reception_function_error) => panic!("receive failed: {:?}", virtual_channel_reception_function_error),
        }

        transfer_frame[3] = 0x02;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Ok(true));
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame[..17]).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameLength));

        transfer_frame[4] = 0xD8;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidSynchronizationFlag));

        transfer_frame[4] = 0x18;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidTransferFrameSecondaryHeaderFlag));

        transfer_frame[4] = 0x98;
        transfer_frame[1] = 0x12;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidOperationalControlFieldFlag));

        transfer_frame[1] = 0x11;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidVirtualChannelIdentifier));
    }

    #[test]
    fn receives_virtual_channel_access_service_data_units() {
        let virtual_channel = VirtualChannelManagedParameters { data_field_content: DataFieldContent::VirtualChannelAccessServiceDataUnit, ..virtual_channel(None, false, None) };

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel(16), master_channel(None, false), virtual_channel, NoSpaceDataLinkSecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut transfer_frame = [0x00, 0x12, 0x00, 0x00, 0x73, 0x45, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0x00, 0x00];

        match virtual_channel_reception_function.receive(&mut transfer_frame) {
            Ok(virtual_channel_reception_output) => {
                assert_eq!(virtual_channel_reception_output.data_unit, VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &[0xC0; 8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 1, segment_length_identifier: 2, first_header_pointer: 0x345 } });
                assert_eq!(virtual_channel_reception_output.frame_secondary_header_service_data_unit, None);
                assert_eq!(virtual_channel_reception_output.operational_control_field_service_data_unit, None);
            },
            Err(virtual_channel_reception_function_error) => panic!("receive failed: {:?}", virtual_channel_reception_function_error),
        }

        transfer_frame[4] = 0x18;

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::InvalidSynchronizationFlag));
    }

    #[test]
    fn processes_security() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel(22), master_channel(None, false), virtual_channel(None, false, Some(space_data_link_security)), TestSecurity { verified: true }) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut transfer_frame = [0u8; 22];

        transfer_frame[..6].copy_from_slice(&[0x00, 0x12, 0x00, 0x00, 0x18, 0x00]);
        transfer_frame[8..12].copy_from_slice(&[0x5F; 4]);

        match virtual_channel_reception_function.receive(&mut transfer_frame) {
            Ok(virtual_channel_reception_output) => assert_eq!(virtual_channel_reception_output.data_unit, VirtualChannelReceptionDataUnit::TransferFrameDataField(TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), transfer_frame_data_field: &[0xA0, 0x5F, 0x5F, 0x5F], first_header_pointer: 0, loss_flag: false })),
            Err(virtual_channel_reception_function_error) => panic!("receive failed: {:?}", virtual_channel_reception_function_error),
        }

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel(22), master_channel(None, false), virtual_channel(None, false, Some(space_data_link_security)), TestSecurity { verified: false }) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|virtual_channel_reception_output| virtual_channel_reception_output.loss_flag), Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(())));
    }

    #[test]
    fn ends_the_process_security_payload_with_the_security_trailer() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(8) };

        let mut virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel(26), master_channel(None, false), virtual_channel(None, true, Some(space_data_link_security)), PayloadSecurity { payload_length: 20 }) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
        };

        let mut transfer_frame = [0u8; 26];

        transfer_frame[..6].copy_from_slice(&[0x00, 0x13, 0x00, 0x00, 0x18, 0x00]);

        // The Operational Control Field and the Frame Error Control Field follow the payload.
        assert_eq!(virtual_channel_reception_function.receive(&mut transfer_frame).map(|output| output.operational_control_field_service_data_unit), Ok(Some(&[0u8; 4][..])));
    }
}
