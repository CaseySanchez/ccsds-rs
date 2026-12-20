use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
use ccsds_cop1_rs::service::BypassFlag;
use ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters;
use ccsds_cop1_rs::service::ControlCommandFlag;
use ccsds_cop1_rs::service::TransferFrameDataField;
use ccsds_cop1_rs::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

use crate::function::FrameDataUnitIndication;
use crate::function::ProcessSecurity;
use crate::function::SegmentHeaderParameters;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1;
use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word_mut::CommunicationsLinkControlWordMut;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;

pub use crate::function::virtual_channel_reception_function::ServiceAccessPoint;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;

type ReceptionError<Security> = VirtualChannelReceptionFunctionError<<Security as ProcessSecurity>::Error>;

/// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
pub struct VirtualChannelReceptionFunction<'c, FarmParameters, Security>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
{
    physical_channel: PhysicalChannelManagedParameters<'c>,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_acceptance_and_reporting_mechanism: FrameAcceptanceAndReportingMechanism<FarmParameters>,
    space_data_link_security: Security,
}

impl<'c, FarmParameters, Security> VirtualChannelReceptionFunction<'c, FarmParameters, Security>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
    Security: ProcessSecurity,
{
    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], frame_acceptance_and_reporting_mechanism: FrameAcceptanceAndReportingMechanism<FarmParameters>, space_data_link_security: Security) -> Result<Self, ReceptionError<Security>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel) {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for multiplexer_access_point_channel in multiplexer_access_point_channels {
            if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
                return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }

            if multiplexer_access_point_channel.spacecraft_identifier != virtual_channel.spacecraft_identifier || multiplexer_access_point_channel.virtual_channel_identifier != virtual_channel.virtual_channel_identifier {
                return Err(VirtualChannelReceptionFunctionError::UnmanagedMultiplexerAccessPointChannel);
            }
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier {
            master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: physical_channel.transfer_frame_version_number, spacecraft_identifier: virtual_channel.spacecraft_identifier },
            virtual_channel_identifier: virtual_channel.virtual_channel_identifier,
        };

        if frame_acceptance_and_reporting_mechanism.global_virtual_channel_identifier != global_virtual_channel_identifier {
            return Err(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism);
        }

        Ok(Self { physical_channel, virtual_channel, multiplexer_access_point_channels, global_virtual_channel_identifier, frame_acceptance_and_reporting_mechanism, space_data_link_security })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    pub fn receive<'a>(&mut self, transfer_frame: &'a mut [u8]) -> Result<Option<(ServiceAccessPoint, FrameDataUnitIndication<'a>)>, ReceptionError<Security>> {
        let multiplexer_access_point_channels = self.multiplexer_access_point_channels;
        let frame_error_control_field_length = if self.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };
        let global_virtual_channel_identifier = self.global_virtual_channel_identifier;

        let (transfer_frame_type, accepted, segment_header) = {
            let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_error_control) {
                Ok(tc_transfer_frame) => tc_transfer_frame,
                Err(tc_transfer_frame_error) => return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
            };

            if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
                return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error));
            }

            if GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&tc_transfer_frame.transfer_frame_primary_header()) != global_virtual_channel_identifier {
                return Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel);
            }

            let transfer_frame_type = match tc_transfer_frame.transfer_frame_primary_header().transfer_frame_type() {
                Ok(transfer_frame_type) => transfer_frame_type,
                Err(transfer_frame_primary_header_error) => return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error))),
            };

            let (bypass_flag, control_command_flag, transfer_frame_data_field) = match transfer_frame_type {
                TransferFrameType::TypeAD => (BypassFlag::TypeA, ControlCommandFlag::TypeD, TransferFrameDataField::FrameDataUnit(tc_transfer_frame.transfer_frame_data_field().buffer())),
                TransferFrameType::TypeBD => (BypassFlag::TypeB, ControlCommandFlag::TypeD, TransferFrameDataField::FrameDataUnit(tc_transfer_frame.transfer_frame_data_field().buffer())),
                TransferFrameType::TypeBC => match tc_transfer_frame.transfer_frame_data_field().control_command() {
                    Ok(control_command) => (BypassFlag::TypeB, ControlCommandFlag::TypeC, TransferFrameDataField::ControlCommand(ccsds_cop1_rs::service::ControlCommand::from(control_command))),
                    Err(_) => return Ok(None),
                },
            };

            let valid_frame_arrived_indication = ValidFrameArrivedIndication::new(global_virtual_channel_identifier, bypass_flag, control_command_flag, tc_transfer_frame.transfer_frame_primary_header().frame_sequence_number(), transfer_frame_data_field);
            let accepted = self.frame_acceptance_and_reporting_mechanism.accept(&valid_frame_arrived_indication, true).is_some();
            let presence_of_segment_header = matches!(self.virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Present { .. });

            let segment_header = if accepted && presence_of_segment_header && transfer_frame_type != TransferFrameType::TypeBC {
                match tc_transfer_frame.transfer_frame_data_field().frame_data_unit(true) {
                    Ok(frame_data_unit) => frame_data_unit.segment_header().map(|segment_header| SegmentHeaderParameters { sequence_flags: segment_header.sequence_flags(), multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier() }),
                    Err(transfer_frame_data_field_error) => return Err(VirtualChannelReceptionFunctionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
                }
            } else {
                None
            };

            (transfer_frame_type, accepted, segment_header)
        };

        if !accepted || transfer_frame_type == TransferFrameType::TypeBC {
            return Ok(None);
        }

        let (global_multiplexer_access_point_identifier, space_data_link_security) = match (self.virtual_channel.presence_of_segment_header, segment_header) {
            (PresenceOfSegmentHeader::Present { .. }, Some(segment_header)) => {
                let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

                match multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_channel) => (Some(global_multiplexer_access_point_identifier), multiplexer_access_point_channel.space_data_link_security),
                    None => return Ok(None),
                }
            },
            (PresenceOfSegmentHeader::Absent { space_data_link_security, .. }, None) => (None, space_data_link_security),
            _ => return Ok(None),
        };

        let segment_header_length = if segment_header.is_some() { SEGMENT_HEADER_LENGTH } else { 0 };
        let transfer_frame_data_field_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + segment_header_length;
        let transfer_frame_data_field_end = transfer_frame.len() - frame_error_control_field_length;
        let service_type = ServiceType::from(transfer_frame_type.bypass_flag());

        let user_data: &'a [u8] = if space_data_link_security.is_some() {
            let secured_start = 0usize;
            let secured_end = transfer_frame_data_field_end;

            match self.space_data_link_security.process_security(&mut transfer_frame[secured_start..secured_end], transfer_frame_data_field_start, &global_virtual_channel_identifier, global_multiplexer_access_point_identifier.as_ref()) {
                Ok(user_data) => user_data,
                Err(process_security_error) => return Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(process_security_error)),
            }
        } else {
            &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end]
        };

        let service_access_point = match self.virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Present { .. } => ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction,
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { .. }, .. } => ServiceAccessPoint::VirtualChannelPacketExtractionFunction,
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, .. } => ServiceAccessPoint::VirtualChannelAccessServiceUser,
        };

        Ok(Some((service_access_point, FrameDataUnitIndication { global_virtual_channel_identifier, segment_header, user_data, service_type })))
    }

    /// CCSDS 232.0-B-4 - 4.4.5.4 FARM-1 Procedure
    pub fn buffer_release_signal(&mut self) {
        self.frame_acceptance_and_reporting_mechanism.buffer_release_signal();
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn communications_link_control_word(&self, status_field: u8, no_radio_frequency_available_flag: bool, no_bit_lock_flag: bool, communications_link_control_word: &mut [u8]) -> Result<(), ReceptionError<Security>> {
        let communications_link_control_word_report = self.frame_acceptance_and_reporting_mechanism.report();

        let mut communications_link_control_word = match CommunicationsLinkControlWordMut::new(communications_link_control_word) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(communications_link_control_word_error) => return Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error)),
        };

        let communications_link_control_word_start = 0usize;
        let communications_link_control_word_end = COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;

        communications_link_control_word.buffer_mut()[communications_link_control_word_start..communications_link_control_word_end].fill(0);

        if let Err(communications_link_control_word_error) = communications_link_control_word.set_status_field(status_field) {
            return Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error));
        }

        if let Err(communications_link_control_word_error) = communications_link_control_word.set_communications_operation_procedure_in_effect(COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1) {
            return Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error));
        }

        if let Err(communications_link_control_word_error) = communications_link_control_word.set_virtual_channel_identification(self.global_virtual_channel_identifier.virtual_channel_identifier) {
            return Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error));
        }

        communications_link_control_word.set_no_radio_frequency_available_flag(no_radio_frequency_available_flag);
        communications_link_control_word.set_no_bit_lock_flag(no_bit_lock_flag);
        communications_link_control_word.set_lockout_flag(communications_link_control_word_report.lockout_flag);
        communications_link_control_word.set_wait_flag(communications_link_control_word_report.wait_flag);
        communications_link_control_word.set_retransmit_flag(communications_link_control_word_report.retransmit_flag);

        if let Err(communications_link_control_word_error) = communications_link_control_word.set_farm_b_counter(communications_link_control_word_report.farm_b_counter) {
            return Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error));
        }

        communications_link_control_word.set_report_value(communications_link_control_word_report.report_value);

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitIndication;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::test::SPACE_DATA_LINK_SECURITY;
    use crate::function::test::TOY_KEY;
    use crate::function::test::TOY_SECURITY_HEADER;
    use crate::function::test::TestCommunicationsOperationProcedureParameters;
    use crate::function::test::ToySecurity;
    use crate::function::test::encoded_transfer_frame;
    use crate::function::test::frame_acceptance_and_reporting_mechanism;
    use crate::function::virtual_channel_reception_function::ServiceAccessPoint;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWord;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    type TestVirtualChannelReceptionFunction<'c> = VirtualChannelReceptionFunction<'c, TestCommunicationsOperationProcedureParameters, ToySecurity>;

    fn virtual_channel_access() -> PresenceOfSegmentHeader<'static> {
        PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None }
    }

    fn multiplexer_access_point_channels() -> [MultiplexerAccessPointChannelManagedParameters<'static>; 2] {
        [
            multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None),
            multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, Some(SPACE_DATA_LINK_SECURITY)),
        ]
    }

    fn virtual_channel_reception<'c>(virtual_channel: VirtualChannelManagedParameters<'c>, multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>]) -> TestVirtualChannelReceptionFunction<'c> {
        let virtual_channel_identifier = virtual_channel.virtual_channel_identifier;

        match VirtualChannelReceptionFunction::new(physical_channel(true), virtual_channel, multiplexer_access_point_channels, frame_acceptance_and_reporting_mechanism(virtual_channel_identifier), ToySecurity) {
            Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
            Err(virtual_channel_reception_function_error) => panic!("{virtual_channel_reception_function_error:?}"),
        }
    }

    fn frame_data_unit_indication(virtual_channel_identifier: u8, segment_header: Option<SegmentHeaderParameters>, user_data: &[u8], service_type: ServiceType) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), segment_header, user_data, service_type }
    }

    #[test]
    fn validates_managed_parameters() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();

        assert_eq!(VirtualChannelReceptionFunction::new(physical_channel(true), virtual_channel(1, virtual_channel_access()), &[], frame_acceptance_and_reporting_mechanism(2), ToySecurity).err(), Some(VirtualChannelReceptionFunctionError::InvalidFrameAcceptanceAndReportingMechanism));
        assert_eq!(VirtualChannelReceptionFunction::new(physical_channel(true), virtual_channel(2, virtual_channel_access()), &multiplexer_access_point_channels, frame_acceptance_and_reporting_mechanism(2), ToySecurity).err(), Some(VirtualChannelReceptionFunctionError::UnmanagedMultiplexerAccessPointChannel));

        let virtual_channel_reception_function = virtual_channel_reception(virtual_channel(4, virtual_channel_access()), &[]);

        assert!(virtual_channel_reception_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4)));
        assert!(!virtual_channel_reception_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)));
    }

    #[test]
    fn receives_type_d_transfer_frames() {
        let mut virtual_channel_reception_function = virtual_channel_reception(virtual_channel(4, virtual_channel_access()), &[]);
        let (mut expedited, expedited_length) = encoded_transfer_frame(4, TransferFrameType::TypeBD, 0, &[1, 2]);
        let (mut sequence_controlled, sequence_controlled_length) = encoded_transfer_frame(4, TransferFrameType::TypeAD, 0, &[3, 4]);
        let (mut duplicate, duplicate_length) = encoded_transfer_frame(4, TransferFrameType::TypeAD, 0, &[3, 4]);
        let transfer_frame_start = 0usize;

        assert_eq!(virtual_channel_reception_function.receive(&mut expedited[transfer_frame_start..expedited_length]), Ok(Some((ServiceAccessPoint::VirtualChannelAccessServiceUser, frame_data_unit_indication(4, None, &[1, 2], ServiceType::Expedited)))));
        assert_eq!(virtual_channel_reception_function.receive(&mut sequence_controlled[transfer_frame_start..sequence_controlled_length]), Ok(Some((ServiceAccessPoint::VirtualChannelAccessServiceUser, frame_data_unit_indication(4, None, &[3, 4], ServiceType::SequenceControlled)))));
        assert_eq!(virtual_channel_reception_function.receive(&mut duplicate[transfer_frame_start..duplicate_length]), Ok(None));
        assert_eq!(virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism.report().report_value, 1);
    }

    #[test]
    fn receives_type_bc_transfer_frames() {
        let mut virtual_channel_reception_function = virtual_channel_reception(virtual_channel(4, virtual_channel_access()), &[]);
        let (mut unlock, unlock_length) = encoded_transfer_frame(4, TransferFrameType::TypeBC, 0, &[0x00]);
        let (mut invalid, invalid_length) = encoded_transfer_frame(4, TransferFrameType::TypeBC, 0, &[0x01]);
        let transfer_frame_start = 0usize;

        assert_eq!(virtual_channel_reception_function.receive(&mut unlock[transfer_frame_start..unlock_length]), Ok(None));
        assert_eq!(virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism.report().farm_b_counter, 1);
        assert_eq!(virtual_channel_reception_function.receive(&mut invalid[transfer_frame_start..invalid_length]), Ok(None));
        assert_eq!(virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism.report().farm_b_counter, 1);
    }

    #[test]
    fn delivers_to_service_access_points() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let packets = PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER }, space_data_link_security: None };
        let mut segmented = virtual_channel_reception(virtual_channel(1, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS }), &multiplexer_access_point_channels);
        let mut packet = virtual_channel_reception(virtual_channel(2, packets), &[]);
        let (mut unsecured, unsecured_length) = encoded_transfer_frame(1, TransferFrameType::TypeBD, 0, &[0b1100_0101, 1, 2]);
        let (mut secured, secured_length) = encoded_transfer_frame(1, TransferFrameType::TypeBD, 0, &[0b1100_0110, TOY_SECURITY_HEADER[0], TOY_SECURITY_HEADER[1], 1 ^ TOY_KEY, 2 ^ TOY_KEY]);
        let (mut unmanaged, unmanaged_length) = encoded_transfer_frame(1, TransferFrameType::TypeBD, 0, &[0b1100_0111, 1, 2]);
        let (mut packet_frame, packet_frame_length) = encoded_transfer_frame(2, TransferFrameType::TypeBD, 0, &[7, 8]);
        let transfer_frame_start = 0usize;

        assert_eq!(segmented.receive(&mut unsecured[transfer_frame_start..unsecured_length]), Ok(Some((ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction, frame_data_unit_indication(1, Some(SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier: 5 }), &[1, 2], ServiceType::Expedited)))));
        assert_eq!(segmented.receive(&mut secured[transfer_frame_start..secured_length]), Ok(Some((ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction, frame_data_unit_indication(1, Some(SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier: 6 }), &[1, 2], ServiceType::Expedited)))));
        assert_eq!(segmented.receive(&mut unmanaged[transfer_frame_start..unmanaged_length]), Ok(None));
        assert_eq!(packet.receive(&mut packet_frame[transfer_frame_start..packet_frame_length]), Ok(Some((ServiceAccessPoint::VirtualChannelPacketExtractionFunction, frame_data_unit_indication(2, None, &[7, 8], ServiceType::Expedited)))));
    }

    #[test]
    fn rejects_invalid_transfer_frames() {
        let mut virtual_channel_reception_function = virtual_channel_reception(virtual_channel(4, virtual_channel_access()), &[]);
        let (mut other_virtual_channel, other_virtual_channel_length) = encoded_transfer_frame(3, TransferFrameType::TypeBD, 0, &[1, 2]);
        let (mut corrupted, corrupted_length) = encoded_transfer_frame(4, TransferFrameType::TypeBD, 0, &[1, 2]);
        let transfer_frame_start = 0usize;
        let transfer_frame_version_number_index = 0usize;

        corrupted[transfer_frame_version_number_index] |= 0b0100_0000;

        assert_eq!(virtual_channel_reception_function.receive(&mut other_virtual_channel[transfer_frame_start..other_virtual_channel_length]), Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel));
        assert!(matches!(virtual_channel_reception_function.receive(&mut corrupted[transfer_frame_start..corrupted_length]), Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(_))));
    }

    #[test]
    fn reports_communications_link_control_word() {
        let mut virtual_channel_reception_function = virtual_channel_reception(virtual_channel(4, virtual_channel_access()), &[]);
        let (mut sequence_controlled, sequence_controlled_length) = encoded_transfer_frame(4, TransferFrameType::TypeAD, 0, &[3, 4]);
        let mut buffer = [0xFFu8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];
        let mut short_buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH - 1];
        let transfer_frame_start = 0usize;

        assert!(matches!(virtual_channel_reception_function.receive(&mut sequence_controlled[transfer_frame_start..sequence_controlled_length]), Ok(Some(_))));

        virtual_channel_reception_function.buffer_release_signal();

        assert_eq!(virtual_channel_reception_function.communications_link_control_word(0, true, false, &mut buffer), Ok(()));
        assert!(matches!(virtual_channel_reception_function.communications_link_control_word(0, false, false, &mut short_buffer), Err(VirtualChannelReceptionFunctionError::CommunicationsLinkControlWordError(_))));

        let communications_link_control_word = match CommunicationsLinkControlWord::new(&buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(communications_link_control_word_error) => panic!("{communications_link_control_word_error:?}"),
        };

        assert_eq!(communications_link_control_word.validate(), Ok(()));
        assert_eq!(communications_link_control_word.communications_operation_procedure_in_effect(), COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1);
        assert_eq!(communications_link_control_word.virtual_channel_identification(), 4);
        assert!(communications_link_control_word.no_radio_frequency_available_flag());
        assert!(!communications_link_control_word.no_bit_lock_flag());
        assert!(!communications_link_control_word.lockout_flag());
        assert_eq!(communications_link_control_word.report_value(), 1);
    }
}
