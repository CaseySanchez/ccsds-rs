use crate::function::FrameAcceptanceAndReportingMechanism;
use crate::function::ProcessSecurity;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;

pub use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
pub use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;

type ReceptionError<Farm, Security> = VirtualChannelReceptionFunctionError<<Farm as FrameAcceptanceAndReportingMechanism>::Error, <Security as ProcessSecurity>::Error>;

/// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
pub struct VirtualChannelReceptionFunction<'c, Farm, Security> {
    pub physical_channel: PhysicalChannelManagedParameters<'c>,
    pub virtual_channels: &'c [VirtualChannelManagedParameters<'c>],
    pub multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
    pub frame_acceptance_and_reporting_mechanism: Farm,
    pub space_data_link_security: Security,
}

impl<'c, Farm, Security> VirtualChannelReceptionFunction<'c, Farm, Security>
where
    Farm: FrameAcceptanceAndReportingMechanism,
    Security: ProcessSecurity,
{
    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, virtual_channels: &'c [VirtualChannelManagedParameters<'c>], multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], frame_acceptance_and_reporting_mechanism: Farm, space_data_link_security: Security) -> Result<Self, ReceptionError<Farm, Security>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for virtual_channel in virtual_channels {
            if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel) {
                return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        for multiplexer_access_point_channel in multiplexer_access_point_channels {
            if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
                return Err(VirtualChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        Ok(Self { physical_channel, virtual_channels, multiplexer_access_point_channels, frame_acceptance_and_reporting_mechanism, space_data_link_security })
    }

    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    pub fn virtual_channel_reception<'a>(&mut self, transfer_frame: &'a mut [u8]) -> Result<Option<FrameDataUnitIndication<'a>>, ReceptionError<Farm, Security>> {
        let virtual_channels = self.virtual_channels;
        let multiplexer_access_point_channels = self.multiplexer_access_point_channels;
        let frame_error_control_field_length = if self.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        let (global_virtual_channel_identifier, transfer_frame_type, accepted, segment_header) = {
            let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_error_control) {
                Ok(tc_transfer_frame) => tc_transfer_frame,
                Err(tc_transfer_frame_error) => return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
            };

            if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
                return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error));
            }

            let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&tc_transfer_frame.transfer_frame_primary_header);

            let virtual_channel = match virtual_channels.iter().find(|virtual_channel| virtual_channel.matches(&global_virtual_channel_identifier)) {
                Some(virtual_channel) => virtual_channel,
                None => return Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel),
            };

            let accepted = match self.frame_acceptance_and_reporting_mechanism.frame_acceptance_and_reporting_mechanism(&tc_transfer_frame) {
                Ok(accepted) => accepted,
                Err(frame_acceptance_and_reporting_mechanism_error) => return Err(VirtualChannelReceptionFunctionError::FrameAcceptanceAndReportingMechanismError(frame_acceptance_and_reporting_mechanism_error)),
            };

            let transfer_frame_type = match tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type() {
                Ok(transfer_frame_type) => transfer_frame_type,
                Err(transfer_frame_primary_header_error) => return Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error))),
            };
            let presence_of_segment_header = matches!(virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Present { .. });

            let segment_header = if presence_of_segment_header && transfer_frame_type != TransferFrameType::TypeBC {
                match tc_transfer_frame.transfer_frame_data_field.frame_data_unit(true) {
                    Ok(frame_data_unit) => frame_data_unit.segment_header.map(|segment_header| SegmentHeaderParameters { sequence_flags: segment_header.sequence_flags(), multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier() }),
                    Err(transfer_frame_data_field_error) => return Err(VirtualChannelReceptionFunctionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
                }
            } else {
                None
            };

            (global_virtual_channel_identifier, transfer_frame_type, accepted, (virtual_channel, segment_header))
        };

        let (virtual_channel, segment_header) = segment_header;

        match transfer_frame_type {
            TransferFrameType::TypeBC => return Ok(None),
            TransferFrameType::TypeAD if !accepted => return Ok(None),
            _ => {},
        }

        let (global_multiplexer_access_point_identifier, space_data_link_security) = match (virtual_channel.presence_of_segment_header, segment_header) {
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

        Ok(Some(FrameDataUnitIndication { global_virtual_channel_identifier, segment_header, user_data, service_type }))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::test::Loopback;
    use crate::function::test::ToySecurityError;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channel_reception;
    use crate::function::test::virtual_channels;
    use crate::function::virtual_channel_generation_function::FrameDataUnitRequest;
    use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
    use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    const SEGMENT_HEADER: SegmentHeaderParameters = SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier: 6 };

    fn generate(loopback: &mut Loopback) {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let directive_request = DirectiveRequest::<TestParameters> { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 2), directive_identifier: 1, directive_type: 0, directive_qualifier: 0 };

        let requests = [
            FrameDataUnitRequest::<TestParameters> { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 2), segment_header: None, user_data: &[1, 2, 3], service_type: ServiceType::SequenceControlled, service_data_unit_identifier: None },
            FrameDataUnitRequest::<TestParameters> { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 3), segment_header: None, user_data: &[4, 5], service_type: ServiceType::Expedited, service_data_unit_identifier: None },
            FrameDataUnitRequest::<TestParameters> { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), segment_header: Some(SEGMENT_HEADER), user_data: &[6], service_type: ServiceType::SequenceControlled, service_data_unit_identifier: None },
        ];

        for request in requests {
            assert_eq!(virtual_channel_generation.frame_data_unit_sync(&request, loopback), Ok(()));
        }

        assert_eq!(virtual_channel_generation.directive_request_sync(&directive_request, loopback), Ok(()));
    }

    #[test]
    fn delivers_frame_data_units() {
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut virtual_channel_reception = virtual_channel_reception(&virtual_channels, &multiplexer_access_point_channels);
        let mut loopback = Loopback::new();

        generate(&mut loopback);

        let mut transfer_frames = transfer_frames(&mut loopback);

        let expected = [
            Some((2, None, [1u8, 2, 3].as_slice(), ServiceType::SequenceControlled)),
            Some((3, None, [4u8, 5].as_slice(), ServiceType::Expedited)),
            Some((1, Some(SEGMENT_HEADER), [6u8].as_slice(), ServiceType::SequenceControlled)),
            None,
        ];

        for expected in expected {
            let transfer_frame = match transfer_frames.next() {
                Some(transfer_frame) => transfer_frame,
                None => panic!("missing transfer frame"),
            };

            let frame_data_unit_indication = virtual_channel_reception.virtual_channel_reception(transfer_frame);

            assert_eq!(frame_data_unit_indication, Ok(expected.map(|(virtual_channel_identifier, segment_header, user_data, service_type)| FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), segment_header, user_data, service_type })));
        }

        assert_eq!(virtual_channel_reception.frame_acceptance_and_reporting_mechanism.control_commands, 1);
    }

    #[test]
    fn discards_rejected_and_unmanaged_frames() {
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let receiving_multiplexer_access_point_channels = [multiplexer_access_point_channels[0]];
        let mut virtual_channel_reception = virtual_channel_reception(&virtual_channels, &receiving_multiplexer_access_point_channels);
        let mut loopback = Loopback::new();

        generate(&mut loopback);
        virtual_channel_reception.frame_acceptance_and_reporting_mechanism.reject = true;

        let results = [Ok(None), Ok(Some(())), Ok(None), Ok(None)];

        for (transfer_frame, result) in transfer_frames(&mut loopback).zip(results) {
            assert_eq!(virtual_channel_reception.virtual_channel_reception(transfer_frame).map(|frame_data_unit_indication| frame_data_unit_indication.map(|_| ())), result);
        }
    }

    #[test]
    fn rejects_unmanaged_virtual_channels_and_security_failures() {
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let receiving_virtual_channels = [virtual_channels[0], virtual_channels[2]];
        let mut virtual_channel_reception = virtual_channel_reception(&receiving_virtual_channels, &multiplexer_access_point_channels);
        let mut loopback = Loopback::new();
        let security_header_start = 5usize;

        generate(&mut loopback);

        let mut transfer_frames = transfer_frames(&mut loopback);

        match transfer_frames.next() {
            Some(transfer_frame) => assert_eq!(virtual_channel_reception.virtual_channel_reception(transfer_frame), Err(VirtualChannelReceptionFunctionError::UnmanagedVirtualChannel)),
            None => panic!("missing transfer frame"),
        }

        match transfer_frames.next() {
            Some(transfer_frame) => {
                transfer_frame[security_header_start] ^= 0xFF;

                assert_eq!(virtual_channel_reception.virtual_channel_reception(transfer_frame), Err(VirtualChannelReceptionFunctionError::ProcessSecurityError(ToySecurityError::InvalidSecurityHeader)));
            },
            None => panic!("missing secured transfer frame"),
        }

        assert!(matches!(virtual_channel_reception.virtual_channel_reception(&mut [0x00, 0x2A]), Err(VirtualChannelReceptionFunctionError::TcTransferFrameError(_))));
    }
}
