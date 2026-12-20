use core::ops::Range;

pub use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
pub use crate::function::master_channel_reception_function::MasterChannelReceptionOutput;

use crate::function::VirtualChannelFrameCounts;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_primary_header;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;

const VIRTUAL_CHANNEL_IDENTIFIER_COUNT: usize = VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM as usize + 1;

/// CCSDS 732.1-B-3 - 4.3.9 Master Channel Reception Function
pub struct MasterChannelReceptionFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel: MasterChannelManagedParameters<'c>,
    virtual_channel_frame_counts: [VirtualChannelFrameCounts; VIRTUAL_CHANNEL_IDENTIFIER_COUNT],
}

impl<'c> MasterChannelReceptionFunction<'c> {
    /// CCSDS 732.1-B-3 - 4.3.9 Master Channel Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>) -> Result<Self, MasterChannelReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(MasterChannelReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel, master_channel, virtual_channel_frame_counts: [VirtualChannelFrameCounts::new(); VIRTUAL_CHANNEL_IDENTIFIER_COUNT] })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel.master_channel_identifier() == *master_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.3.9.2 Master Channel Reception Function
    pub fn receive<'a>(&mut self, transfer_frame: &'a [u8]) -> Result<Option<MasterChannelReceptionOutput<'a>>, MasterChannelReceptionFunctionError> {
        match self.reception(transfer_frame) {
            Ok(Some(operational_control_field_reception)) => Ok(Some(MasterChannelReceptionOutput {
                global_virtual_channel_identifier: operational_control_field_reception.global_virtual_channel_identifier,
                operational_control_field_service_data_unit: &transfer_frame[operational_control_field_reception.operational_control_field],
                operational_control_field_service_data_unit_loss_flag: operational_control_field_reception.operational_control_field_service_data_unit_loss_flag,
            })),
            Ok(None) => Ok(None),
            Err(master_channel_reception_function_error) => Err(master_channel_reception_function_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.9.2 Master Channel Reception Function
    pub(crate) fn reception(&mut self, transfer_frame: &[u8]) -> Result<Option<OperationalControlFieldReception>, MasterChannelReceptionFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(MasterChannelReceptionFunctionError::InvalidTransferFrameLength),
        };

        let global_virtual_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        if !self.matches(&global_virtual_channel_identifier.master_channel_identifier) {
            return Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier);
        }

        if transfer_frame_address.end_of_frame_primary_header_flag == EndOfFramePrimaryHeaderFlag::Truncated {
            return Ok(None);
        }

        let transfer_frame_primary_header = match transfer_frame_primary_header(transfer_frame) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(MasterChannelReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let virtual_channel_identifier = usize::from(global_virtual_channel_identifier.virtual_channel_identifier);
        let service_type = ServiceType::from(transfer_frame_primary_header.bypass_sequence_control_flag());
        let operational_control_field_service_data_unit_loss_flag = self.virtual_channel_frame_counts[virtual_channel_identifier].receive(service_type, transfer_frame_primary_header.virtual_channel_frame_count(), transfer_frame_primary_header.virtual_channel_frame_count_length());

        if !transfer_frame_primary_header.operational_control_field_flag() {
            return Ok(None);
        }

        let trailer_length = OPERATIONAL_CONTROL_FIELD_LENGTH + self.physical_channel.frame_error_control_field_length();

        if transfer_frame.len() < transfer_frame_primary_header.buffer().len() + trailer_length {
            return Err(MasterChannelReceptionFunctionError::InvalidTransferFrameLength);
        }

        let operational_control_field_start = transfer_frame.len() - trailer_length;
        let operational_control_field_end = operational_control_field_start + OPERATIONAL_CONTROL_FIELD_LENGTH;

        Ok(Some(OperationalControlFieldReception { global_virtual_channel_identifier, operational_control_field: operational_control_field_start..operational_control_field_end, operational_control_field_service_data_unit_loss_flag }))
    }
}

/// CCSDS 732.1-B-3 - 4.3.9 Master Channel Reception Function
pub(crate) struct OperationalControlFieldReception {
    pub(crate) global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub(crate) operational_control_field: Range<usize>,
    pub(crate) operational_control_field_service_data_unit_loss_flag: bool,
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
    use crate::function::master_channel_reception_function::MasterChannelReceptionOutput;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn extracts_operational_control_fields() {
        let mut master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel(TransferFrameType::VariableLength, 32, false), master_channel(TransferFrameType::VariableLength, false)) {
            Ok(master_channel_reception_function) => master_channel_reception_function,
            Err(master_channel_reception_function_error) => panic!("invalid master channel reception function: {:?}", master_channel_reception_function_error),
        };

        let mut transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x0F, 0x89, 0x05, 0xE5, 0xAA, 0x01, 0x02, 0x03, 0x04, 0xF0, 0x0F];

        assert!(master_channel_reception_function.matches(&master_channel_identifier(SPACECRAFT_IDENTIFIER)));
        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Ok(Some(MasterChannelReceptionOutput { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], operational_control_field_service_data_unit_loss_flag: false })));

        transfer_frame[7] = 0x07;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Ok(Some(MasterChannelReceptionOutput { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], operational_control_field_service_data_unit_loss_flag: true })));

        transfer_frame[6] = 0x81;
        transfer_frame[7] = 0x08;

        assert_eq!(master_channel_reception_function.receive(&transfer_frame), Ok(None));
        assert_eq!(master_channel_reception_function.receive(&[0xC1, 0x23, 0x40, 0x21, 0xE5, 0x01]), Ok(None));
        assert_eq!(master_channel_reception_function.receive(&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x08, 0x88, 0x00, 0x00]), Err(MasterChannelReceptionFunctionError::InvalidTransferFrameLength));
        assert_eq!(master_channel_reception_function.receive(&[0xC1, 0x24, 0x40, 0x20, 0x00, 0x07, 0x80, 0x00]), Err(MasterChannelReceptionFunctionError::InvalidMasterChannelIdentifier));
    }
}
