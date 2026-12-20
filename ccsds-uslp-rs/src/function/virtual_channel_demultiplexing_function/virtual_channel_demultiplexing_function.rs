pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_primary_header;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;

/// CCSDS 732.1-B-3 - 4.3.8 Virtual Channel Demultiplexing Function
pub struct VirtualChannelDemultiplexingFunction<'c, 'b> {
    master_channel: MasterChannelManagedParameters<'c>,
    virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint],
}

impl<'c, 'b> VirtualChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.3.8 Virtual Channel Demultiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint]) -> Result<Self, VirtualChannelDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(VirtualChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for virtual_channel_frame_service_access_point in virtual_channel_frame_service_access_points.iter() {
            let global_virtual_channel_identifier = virtual_channel_frame_service_access_point.global_virtual_channel_identifier;

            if global_virtual_channel_identifier.master_channel_identifier != master_channel.master_channel_identifier() || !master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier) {
                return Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier);
            }
        }

        Ok(Self { master_channel, virtual_channel_frame_service_access_points })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel.master_channel_identifier() == *master_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 3.9 Virtual Channel Frame Service
    pub fn virtual_channel_frame_service_access_points(&self) -> &[VirtualChannelFrameServiceAccessPoint] {
        self.virtual_channel_frame_service_access_points
    }

    /// CCSDS 732.1-B-3 - 4.3.8.2 Virtual Channel Demultiplexing Function
    pub fn demultiplex(&mut self, transfer_frame: &[u8]) -> Result<Option<VirtualChannelDemultiplexingRoute>, VirtualChannelDemultiplexingFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(VirtualChannelDemultiplexingFunctionError::InvalidTransferFrameLength),
        };

        let global_virtual_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        if !self.matches(&global_virtual_channel_identifier.master_channel_identifier) {
            return Err(VirtualChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        if !self.master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier) {
            return Ok(None);
        }

        let virtual_channel_frame_service_access_point = match self.virtual_channel_frame_service_access_points.iter_mut().find(|virtual_channel_frame_service_access_point| virtual_channel_frame_service_access_point.global_virtual_channel_identifier == global_virtual_channel_identifier) {
            Some(virtual_channel_frame_service_access_point) => virtual_channel_frame_service_access_point,
            None => return Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier))),
        };

        let frame_loss_flag = match transfer_frame_address.end_of_frame_primary_header_flag {
            EndOfFramePrimaryHeaderFlag::Truncated => false,
            EndOfFramePrimaryHeaderFlag::NotTruncated => match transfer_frame_primary_header(transfer_frame) {
                Ok(transfer_frame_primary_header) => virtual_channel_frame_service_access_point.virtual_channel_frame_counts.receive(ServiceType::from(transfer_frame_primary_header.bypass_sequence_control_flag()), transfer_frame_primary_header.virtual_channel_frame_count(), transfer_frame_primary_header.virtual_channel_frame_count_length()),
                Err(transfer_frame_primary_header_error) => return Err(VirtualChannelDemultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
        };

        Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag }))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    fn transfer_frame(virtual_channel_identifier: u8, virtual_channel_frame_count: u8) -> [u8; 9] {
        [0xC1, 0x23, 0x40 | (virtual_channel_identifier >> 3), (virtual_channel_identifier & 0b111) << 5, 0x00, 0x08, 0x81, virtual_channel_frame_count, 0x00]
    }

    #[test]
    fn rejects_unmanaged_access_points() {
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4))];

        assert!(matches!(VirtualChannelDemultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 16, false), master_channel(TransferFrameType::VariableLength, false), &mut virtual_channel_frame_service_access_points), Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier)));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2))];

        let mut virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 16, false), master_channel(TransferFrameType::VariableLength, false), &mut virtual_channel_frame_service_access_points) {
            Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
            Err(virtual_channel_demultiplexing_function_error) => panic!("invalid virtual channel demultiplexing function: {:?}", virtual_channel_demultiplexing_function_error),
        };

        assert!(virtual_channel_demultiplexing_function.matches(&master_channel_identifier(SPACECRAFT_IDENTIFIER)));
        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().len(), 1);
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 0)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)))));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(63, 0)), Ok(None));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(4, 0)), Ok(None));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 0)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 1)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 3)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), frame_loss_flag: true })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&[0xC1, 0x23, 0x40, 0x41, 0xE5, 0x01]), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&[0xC1, 0x24, 0x40, 0x40, 0xE5, 0x01]), Err(VirtualChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&[0xC1, 0x23, 0x40]), Err(VirtualChannelDemultiplexingFunctionError::InvalidTransferFrameLength));
    }
}
