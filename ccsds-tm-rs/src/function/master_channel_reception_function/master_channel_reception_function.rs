pub use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
pub use crate::function::master_channel_reception_function::MasterChannelReceptionOutput;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 4.3.5 Master Channel Reception Function
pub struct MasterChannelReceptionFunction<'c> {
    master_channel_identifier: MasterChannelIdentifier,
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel: MasterChannelManagedParameters<'c>,
    master_channel_frame_count: Option<u8>,
}

impl<'c> MasterChannelReceptionFunction<'c> {
    /// CCSDS 132.0-B-3 - 4.3.5 Master Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>) -> Result<Self, MasterChannelReceptionFunctionError> {
        for validated in [physical_channel.validate(), master_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(MasterChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: master_channel.spacecraft_identifier };

        if !physical_channel.matches(&master_channel_identifier) {
            return Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, physical_channel, master_channel, master_channel_frame_count: None })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.3.5.2 Master Channel Reception Function
    pub fn receive<'a>(&mut self, transfer_frame: &'a [u8]) -> Result<MasterChannelReceptionOutput<'a>, MasterChannelReceptionFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(MasterChannelReceptionFunctionError::InvalidTransferFrameLength);
        }

        let tm_transfer_frame = match TmTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_error_control) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => return Err(MasterChannelReceptionFunctionError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        if MasterChannelIdentifier::from_transfer_frame_primary_header(&tm_transfer_frame.transfer_frame_primary_header()) != self.master_channel_identifier {
            return Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier);
        }

        let frame_secondary_header_service_data_unit = match self.master_channel.master_channel_frame_secondary_header_length {
            Some(master_channel_frame_secondary_header_length) => match tm_transfer_frame.transfer_frame_secondary_header() {
                Some(transfer_frame_secondary_header) if transfer_frame_secondary_header.buffer().len() == master_channel_frame_secondary_header_length => Some(transfer_frame_secondary_header.buffer()),
                _ => return Err(MasterChannelReceptionFunctionError::InvalidTransferFrameSecondaryHeader),
            },
            None => None,
        };

        let operational_control_field_service_data_unit = if self.master_channel.presence_of_master_channel_operational_control_field {
            match tm_transfer_frame.operational_control_field() {
                Some(operational_control_field) => Some(operational_control_field.buffer()),
                None => return Err(MasterChannelReceptionFunctionError::InvalidOperationalControlField),
            }
        } else {
            None
        };

        let master_channel_frame_count = tm_transfer_frame.transfer_frame_primary_header().master_channel_frame_count();

        let loss_flag = match self.master_channel_frame_count {
            Some(previous_master_channel_frame_count) => master_channel_frame_count != previous_master_channel_frame_count.wrapping_add(1),
            None => false,
        };

        self.master_channel_frame_count = Some(master_channel_frame_count);

        Ok(MasterChannelReceptionOutput { master_channel_identifier: self.master_channel_identifier, frame_secondary_header_service_data_unit, operational_control_field_service_data_unit, loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
    use crate::function::master_channel_reception_function::MasterChannelReceptionOutput;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(MasterChannelReceptionFunction::new(physical_channel(16), master_channel(None, false)).is_ok());
        assert!(matches!(MasterChannelReceptionFunction::new(physical_channel(16), MasterChannelManagedParameters { spacecraft_identifier: 2, ..master_channel(None, false) }), Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier)));
        assert!(matches!(MasterChannelReceptionFunction::new(physical_channel(16), master_channel(Some(1), false)), Err(MasterChannelReceptionFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn extracts_frame_secondary_header_and_operational_control_field() {
        let mut master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel(18), master_channel(Some(2), true)) {
            Ok(master_channel_reception_function) => master_channel_reception_function,
            Err(master_channel_reception_function_error) => panic!("invalid master channel reception function: {:?}", master_channel_reception_function_error),
        };

        let mut transfer_frame = [0x00, 0x13, 0x05, 0x00, 0x98, 0x00, 0x01, 0xAB, 0xA0, 0xA0, 0xA0, 0xA0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00];

        assert!(master_channel_reception_function.matches(&master_channel_identifier(1)));
        assert!(!master_channel_reception_function.matches(&master_channel_identifier(2)));
        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Ok(MasterChannelReceptionOutput { master_channel_identifier: master_channel_identifier(1), frame_secondary_header_service_data_unit: Some(&[0x01, 0xAB]), operational_control_field_service_data_unit: Some(&[0x01, 0x02, 0x03, 0x04]), loss_flag: false }));

        transfer_frame[2] = 0x07;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame).map(|master_channel_reception_output| master_channel_reception_output.loss_flag), Ok(true));

        transfer_frame[2] = 0x08;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame).map(|master_channel_reception_output| master_channel_reception_output.loss_flag), Ok(false));
        assert_eq!(master_channel_reception_function.receive(&transfer_frame[..17]), Err(MasterChannelReceptionFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0x12;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Err(MasterChannelReceptionFunctionError::InvalidOperationalControlField));

        transfer_frame[1] = 0x13;
        transfer_frame[6] = 0x02;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Err(MasterChannelReceptionFunctionError::InvalidTransferFrameSecondaryHeader));

        transfer_frame[1] = 0x23;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn omits_unused_services() {
        let mut master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel(16), master_channel(None, false)) {
            Ok(master_channel_reception_function) => master_channel_reception_function,
            Err(master_channel_reception_function_error) => panic!("invalid master channel reception function: {:?}", master_channel_reception_function_error),
        };

        let transfer_frame = [0x00, 0x12, 0x00, 0x00, 0x18, 0x00, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0xA0, 0x00, 0x00];

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Ok(MasterChannelReceptionOutput { master_channel_identifier: master_channel_identifier(1), frame_secondary_header_service_data_unit: None, operational_control_field_service_data_unit: None, loss_flag: false }));
    }
}
