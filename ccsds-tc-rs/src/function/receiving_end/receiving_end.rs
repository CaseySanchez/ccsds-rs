use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::FrameAcceptanceAndReportingMechanism;
use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
use crate::function::receiving_end::AsyncUser;
use crate::function::receiving_end::SyncUser;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function_async;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function_sync;
use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

pub use crate::function::receiving_end::ReceivingEndError;

type ReceptionError<Farm, Security, UserError, ReceiverError> = ReceivingEndError<<Farm as FrameAcceptanceAndReportingMechanism>::Error, <Security as ProcessSecurity>::Error, UserError, ReceiverError>;

/// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
enum FrameDelivery<'c> {
    Discard,
    MultiplexerAccessPointPacketExtraction(&'c MultiplexerAccessPointChannelManagedParameters<'c>),
    MultiplexerAccessPointReception(&'c MultiplexerAccessPointChannelManagedParameters<'c>),
    VirtualChannelPacketExtraction(&'c VirtualChannelManagedParameters<'c>),
    VirtualChannelAccess,
}

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'c, 'p, 'b, Farm, Security, Length> {
    pub all_frames_reception: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing: MasterChannelDemultiplexingFunction<'c>,
    pub virtual_channel_demultiplexing: VirtualChannelDemultiplexingFunction<'c>,
    pub virtual_channel_reception: VirtualChannelReceptionFunction<'c, Farm, Security>,
    pub multiplexer_access_point_demultiplexing: MultiplexerAccessPointDemultiplexingFunction<'c>,
    pub multiplexer_access_point_packet_extraction: MultiplexerAccessPointPacketExtractionFunction<'p, 'b>,
    pub multiplexer_access_point_reception: MultiplexerAccessPointReceptionFunction<'p, 'b>,
    pub packet_length_field: Length,
}

impl<'c, 'p, 'b, Farm, Security, Length> ReceivingEnd<'c, 'p, 'b, Farm, Security, Length>
where
    Farm: FrameAcceptanceAndReportingMechanism,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 232.0-B-4 - 4.4.9.2.3 Frame Delimiting and Fill Removal Procedure
    pub fn receive_sync<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, core::convert::Infallible>>
    where
        User: SyncUser<UserError>,
    {
        let all_frames_reception = self.all_frames_reception;

        for transfer_frame in all_frames_reception.frame_delimiting_and_fill_removal_procedure(data) {
            let routed = {
                let tc_transfer_frame = match all_frames_reception.frame_validation_check_procedure(transfer_frame) {
                    Ok(tc_transfer_frame) => tc_transfer_frame,
                    Err(_) => continue,
                };

                match self.master_channel_demultiplexing.master_channel_demultiplexing(&tc_transfer_frame) {
                    MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier) => Some(SyncSender::send(user, &MasterChannelFrameIndication { frame: tc_transfer_frame, master_channel_identifier })),
                    MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_) => match self.virtual_channel_demultiplexing.virtual_channel_demultiplexing(&tc_transfer_frame) {
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier)) => Some(SyncSender::send(user, &VirtualChannelFrameIndication { frame: tc_transfer_frame, global_virtual_channel_identifier })),
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_)) => None,
                        None => continue,
                    },
                }
            };

            match routed {
                Some(Ok(())) => continue,
                Some(Err(user_error)) => return Err(ReceivingEndError::UserError(user_error)),
                None => {},
            }

            let frame_data_unit_indication = match self.virtual_channel_reception.virtual_channel_reception(transfer_frame) {
                Ok(Some(frame_data_unit_indication)) => frame_data_unit_indication,
                Ok(None) => continue,
                Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
            };

            if let Err(receiving_end_error) = self.frame_delivery_sync(&frame_data_unit_indication, user) {
                return Err(receiving_end_error);
            }
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.4.9.2.3 Frame Delimiting and Fill Removal Procedure
    pub async fn receive_async<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, core::convert::Infallible>>
    where
        User: AsyncUser<UserError>,
    {
        let all_frames_reception = self.all_frames_reception;

        for transfer_frame in all_frames_reception.frame_delimiting_and_fill_removal_procedure(data) {
            let routed = {
                let tc_transfer_frame = match all_frames_reception.frame_validation_check_procedure(transfer_frame) {
                    Ok(tc_transfer_frame) => tc_transfer_frame,
                    Err(_) => continue,
                };

                match self.master_channel_demultiplexing.master_channel_demultiplexing(&tc_transfer_frame) {
                    MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier) => Some(AsyncSender::send(user, &MasterChannelFrameIndication { frame: tc_transfer_frame, master_channel_identifier }).await),
                    MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_) => match self.virtual_channel_demultiplexing.virtual_channel_demultiplexing(&tc_transfer_frame) {
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier)) => Some(AsyncSender::send(user, &VirtualChannelFrameIndication { frame: tc_transfer_frame, global_virtual_channel_identifier }).await),
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_)) => None,
                        None => continue,
                    },
                }
            };

            match routed {
                Some(Ok(())) => continue,
                Some(Err(user_error)) => return Err(ReceivingEndError::UserError(user_error)),
                None => {},
            }

            let frame_data_unit_indication = match self.virtual_channel_reception.virtual_channel_reception(transfer_frame) {
                Ok(Some(frame_data_unit_indication)) => frame_data_unit_indication,
                Ok(None) => continue,
                Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
            };

            if let Err(receiving_end_error) = self.frame_delivery_async(&frame_data_unit_indication, user).await {
                return Err(receiving_end_error);
            }
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.4.9.2.3 Frame Delimiting and Fill Removal Procedure
    pub fn receive_from_sync<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, Receiver::Error>>
    where
        Receiver: SyncReceiver,
        User: SyncUser<UserError>,
    {
        let data_length = match receiver.receive(buffer) {
            Ok(data_length) => data_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        if data_length > buffer.len() {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        let data_start = 0usize;
        let data_end = data_length;

        match self.receive_sync(&mut buffer[data_start..data_end], user) {
            Ok(()) => Ok(()),
            Err(receiving_end_error) => Err(with_receiver_error(receiving_end_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.9.2.3 Frame Delimiting and Fill Removal Procedure
    pub async fn receive_from_async<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, Receiver::Error>>
    where
        Receiver: AsyncReceiver,
        User: AsyncUser<UserError>,
    {
        let data_length = match receiver.receive(buffer).await {
            Ok(data_length) => data_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        if data_length > buffer.len() {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        let data_start = 0usize;
        let data_end = data_length;

        match self.receive_async(&mut buffer[data_start..data_end], user).await {
            Ok(()) => Ok(()),
            Err(receiving_end_error) => Err(with_receiver_error(receiving_end_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
    fn frame_delivery(&self, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> FrameDelivery<'c> {
        let virtual_channels = self.virtual_channel_reception.virtual_channels;

        let virtual_channel = match virtual_channels.iter().find(|virtual_channel| virtual_channel.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
            Some(virtual_channel) => virtual_channel,
            None => return FrameDelivery::Discard,
        };

        match virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Present { .. } => match self.multiplexer_access_point_demultiplexing.multiplexer_access_point_demultiplexing(frame_data_unit_indication) {
                Some(multiplexer_access_point_channel) => match multiplexer_access_point_channel.data_field_content {
                    MultiplexerAccessPointDataFieldContent::Packets { .. } => FrameDelivery::MultiplexerAccessPointPacketExtraction(multiplexer_access_point_channel),
                    MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => FrameDelivery::MultiplexerAccessPointReception(multiplexer_access_point_channel),
                },
                None => FrameDelivery::Discard,
            },
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { .. }, .. } => FrameDelivery::VirtualChannelPacketExtraction(virtual_channel),
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, .. } => FrameDelivery::VirtualChannelAccess,
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
    fn frame_delivery_sync<User, UserError>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, core::convert::Infallible>>
    where
        User: SyncUser<UserError>,
    {
        match self.frame_delivery(frame_data_unit_indication) {
            FrameDelivery::Discard => Ok(()),
            FrameDelivery::MultiplexerAccessPointPacketExtraction(multiplexer_access_point_channel) => match self.multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_sync(&self.packet_length_field, multiplexer_access_point_channel, frame_data_unit_indication, user) {
                Ok(()) => Ok(()),
                Err(multiplexer_access_point_packet_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
            },
            FrameDelivery::MultiplexerAccessPointReception(multiplexer_access_point_channel) => match self.multiplexer_access_point_reception.multiplexer_access_point_reception_function_sync(multiplexer_access_point_channel, frame_data_unit_indication, user) {
                Ok(()) => Ok(()),
                Err(multiplexer_access_point_reception_function_error) => Err(ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(multiplexer_access_point_reception_function_error)),
            },
            FrameDelivery::VirtualChannelPacketExtraction(virtual_channel) => match virtual_channel_packet_extraction_function_sync(&self.packet_length_field, virtual_channel, frame_data_unit_indication, user) {
                Ok(()) => Ok(()),
                Err(virtual_channel_packet_extraction_function_error) => Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
            },
            FrameDelivery::VirtualChannelAccess => match SyncSender::send(user, &virtual_channel_access_indication(frame_data_unit_indication)) {
                Ok(()) => Ok(()),
                Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
    async fn frame_delivery_async<User, UserError>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), ReceptionError<Farm, Security, UserError, core::convert::Infallible>>
    where
        User: AsyncUser<UserError>,
    {
        match self.frame_delivery(frame_data_unit_indication) {
            FrameDelivery::Discard => Ok(()),
            FrameDelivery::MultiplexerAccessPointPacketExtraction(multiplexer_access_point_channel) => match self.multiplexer_access_point_packet_extraction.multiplexer_access_point_packet_extraction_function_async(&self.packet_length_field, multiplexer_access_point_channel, frame_data_unit_indication, user).await {
                Ok(()) => Ok(()),
                Err(multiplexer_access_point_packet_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
            },
            FrameDelivery::MultiplexerAccessPointReception(multiplexer_access_point_channel) => match self.multiplexer_access_point_reception.multiplexer_access_point_reception_function_async(multiplexer_access_point_channel, frame_data_unit_indication, user).await {
                Ok(()) => Ok(()),
                Err(multiplexer_access_point_reception_function_error) => Err(ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(multiplexer_access_point_reception_function_error)),
            },
            FrameDelivery::VirtualChannelPacketExtraction(virtual_channel) => match virtual_channel_packet_extraction_function_async(&self.packet_length_field, virtual_channel, frame_data_unit_indication, user).await {
                Ok(()) => Ok(()),
                Err(virtual_channel_packet_extraction_function_error) => Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
            },
            FrameDelivery::VirtualChannelAccess => match AsyncSender::send(user, &virtual_channel_access_indication(frame_data_unit_indication)).await {
                Ok(()) => Ok(()),
                Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
            },
        }
    }
}

/// CCSDS 232.0-B-4 - 3.6.3.4 VCA.indication
fn virtual_channel_access_indication<'x>(frame_data_unit_indication: &FrameDataUnitIndication<'x>) -> VirtualChannelAccessIndication<'x> {
    VirtualChannelAccessIndication {
        virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(frame_data_unit_indication.user_data),
        global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
        service_type: Some(frame_data_unit_indication.service_type),
        verification_status_code: None,
    }
}

/// CCSDS 232.0-B-4 - 4.4.9.2.3 Frame Delimiting and Fill Removal Procedure
fn with_receiver_error<FarmError, SecurityError, UserError, ReceiverError>(receiving_end_error: ReceivingEndError<FarmError, SecurityError, UserError, core::convert::Infallible>) -> ReceivingEndError<FarmError, SecurityError, UserError, ReceiverError> {
    match receiving_end_error {
        ReceivingEndError::InvalidReceivedLength => ReceivingEndError::InvalidReceivedLength,
        ReceivingEndError::VirtualChannelReceptionFunctionError(error) => ReceivingEndError::VirtualChannelReceptionFunctionError(error),
        ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(error) => ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(error),
        ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(error) => ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(error),
        ReceivingEndError::VirtualChannelPacketExtractionFunctionError(error) => ReceivingEndError::VirtualChannelPacketExtractionFunctionError(error),
        ReceivingEndError::ReceiverError(infallible) => match infallible {},
        ReceivingEndError::UserError(error) => ReceivingEndError::UserError(error),
    }
}

#[cfg(test)]
mod test {
    use core::future::Future;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::sync_receiver::SyncReceiver;

    use crate::function::ReassemblyBuffer;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
    use crate::function::receiving_end::ReceivingEndError;
    use crate::function::receiving_end::receiving_end::ReceivingEnd;
    use crate::function::test::FailingUser;
    use crate::function::test::Indication;
    use crate::function::test::Loopback;
    use crate::function::test::Recorder;
    use crate::function::test::SpacePacketLengthField;
    use crate::function::test::ToyFrameAcceptanceAndReportingMechanism;
    use crate::function::test::ToySecurity;
    use crate::function::test::ToySecurityError;
    use crate::function::test::block_on;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channel_reception;
    use crate::function::test::virtual_channels;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ReceiverError {
        Disconnected,
    }

    struct Receiver<'d> {
        data: &'d [u8],
        received_length: Option<usize>,
    }

    impl Receiver<'_> {
        fn copy(&mut self, buffer: &mut [u8]) -> Result<usize, ReceiverError> {
            let data_start = 0usize;
            let data_end = self.data.len();

            match self.received_length {
                Some(received_length) => {
                    buffer[data_start..data_end].copy_from_slice(self.data);

                    Ok(received_length)
                },
                None => Err(ReceiverError::Disconnected),
            }
        }
    }

    impl SyncReceiver for Receiver<'_> {
        type Error = ReceiverError;

        fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            self.copy(buffer)
        }
    }

    impl AsyncReceiver for Receiver<'_> {
        type Error = ReceiverError;

        fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>> {
            let result = self.copy(buffer);

            async move { result }
        }
    }

    fn receiving_end<'c, 'p, 'b>(virtual_channels: &'c [VirtualChannelManagedParameters<'c>], multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], master_channels: &'c [MasterChannelManagedParameters<'c>], packet_reassembly_buffers: &'p mut [ReassemblyBuffer<'b>]) -> ReceivingEnd<'c, 'p, 'b, ToyFrameAcceptanceAndReportingMechanism, ToySecurity, SpacePacketLengthField> {
        let all_frames_reception = match AllFramesReceptionFunction::new(physical_channel(true)) {
            Ok(all_frames_reception) => all_frames_reception,
            Err(all_frames_reception_function_error) => panic!("{:?}", all_frames_reception_function_error),
        };

        ReceivingEnd {
            all_frames_reception,
            master_channel_demultiplexing: MasterChannelDemultiplexingFunction::new(&[]),
            virtual_channel_demultiplexing: VirtualChannelDemultiplexingFunction::new(master_channels, &[]),
            virtual_channel_reception: virtual_channel_reception(virtual_channels, multiplexer_access_point_channels),
            multiplexer_access_point_demultiplexing: MultiplexerAccessPointDemultiplexingFunction::new(multiplexer_access_point_channels),
            multiplexer_access_point_packet_extraction: MultiplexerAccessPointPacketExtractionFunction::new(packet_reassembly_buffers),
            multiplexer_access_point_reception: MultiplexerAccessPointReceptionFunction::new(&mut []),
            packet_length_field: SpacePacketLengthField,
        }
    }

    fn generate(loopback: &mut Loopback) {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let virtual_channel_access_service_data_unit = [0x55u8; 4];

        for virtual_channel_identifier in [4u8, 3] {
            let virtual_channel_access_request = VirtualChannelAccessRequest::<TestParameters> { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&virtual_channel_access_service_data_unit), global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), service_data_unit_identifier: 1, service_type: ServiceType::Expedited };

            assert_eq!(virtual_channel_generation.virtual_channel_access_request_sync(&virtual_channel_access_request, loopback), Ok(()));
        }
    }

    #[test]
    fn receives_from_lower_layer() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut receiving_end = receiving_end(&virtual_channels, &multiplexer_access_point_channels, &master_channels, &mut []);
        let mut loopback = Loopback::new();
        let mut buffer = [0u8; 64];

        generate(&mut loopback);

        let data_start = 0usize;
        let data_end = loopback.length;
        let mut receiver = Receiver { data: &loopback.buffer[data_start..data_end], received_length: Some(data_end) };
        let mut recorder = Recorder::new();

        assert_eq!(receiving_end.receive_from_sync(&mut receiver, &mut buffer, &mut recorder), Ok(()));
        assert_eq!(block_on(receiving_end.receive_from_async(&mut receiver, &mut buffer, &mut recorder)), Ok(()));
        assert_eq!(recorder.find(Indication::VirtualChannelAccess).count(), 4);

        receiver.received_length = Some(buffer.len() + 1);

        assert_eq!(receiving_end.receive_from_sync(&mut receiver, &mut buffer, &mut recorder), Err(ReceivingEndError::InvalidReceivedLength));

        receiver.received_length = None;

        assert_eq!(block_on(receiving_end.receive_from_async(&mut receiver, &mut buffer, &mut recorder)), Err(ReceivingEndError::ReceiverError(ReceiverError::Disconnected)));
    }

    #[test]
    fn discards_invalid_frames_and_returns_errors() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut receiving_end = receiving_end(&virtual_channels, &multiplexer_access_point_channels, &master_channels, &mut []);
        let mut loopback = Loopback::new();
        let mut recorder = Recorder::new();

        generate(&mut loopback);

        let mut corrupted = Loopback::new();
        let mut tampered = Loopback::new();
        let received_start = 0usize;
        let received_end = loopback.length;
        let first_user_data_index = 5usize;
        let second_transfer_frame_start = 11usize;
        let second_security_header_index = second_transfer_frame_start + 5;
        let second_frame_error_control_field_start = second_transfer_frame_start + 11;
        let second_frame_error_control_field_end = second_frame_error_control_field_start + FRAME_ERROR_CONTROL_FIELD_LENGTH;

        corrupted.buffer = loopback.buffer;
        tampered.buffer = loopback.buffer;
        corrupted.buffer[first_user_data_index] ^= 0xFF;
        tampered.buffer[second_security_header_index] ^= 0xFF;

        let protected_start = second_transfer_frame_start;
        let protected_end = second_frame_error_control_field_start;
        let protected_length = protected_end - protected_start;
        let (protected, frame_error_control_field) = tampered.buffer[protected_start..second_frame_error_control_field_end].split_at_mut(protected_length);

        match FrameErrorControlFieldMut::new(frame_error_control_field) {
            Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(protected),
            Err(_) => panic!("invalid frame error control field"),
        }

        assert_eq!(receiving_end.receive_sync(&mut corrupted.buffer[received_start..received_end], &mut recorder), Ok(()));
        assert_eq!(recorder.count, 1);
        assert_eq!(receiving_end.receive_sync(&mut tampered.buffer[received_start..received_end], &mut recorder), Err(ReceivingEndError::VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError::ProcessSecurityError(ToySecurityError::InvalidSecurityHeader))));
        assert_eq!(receiving_end.receive_sync(&mut loopback.buffer[received_start..received_end], &mut FailingUser), Err(ReceivingEndError::UserError(())));
        assert_eq!(block_on(receiving_end.receive_async(&mut loopback.buffer[received_start..received_end], &mut FailingUser)), Err(ReceivingEndError::UserError(())));
    }
}
