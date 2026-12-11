use core::convert::Infallible;

use ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters;
use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::FrameDataUnitIndication;
use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint as MultiplexerAccessPointServiceAccessPoint;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::ServiceAccessPoint as VirtualChannelServiceAccessPoint;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

pub use crate::service::receiving_end::AsyncUser;
pub use crate::service::receiving_end::ReceivingEndError;
pub use crate::service::receiving_end::SyncUser;

type ProviderError<Security, UserError, ReceiverError> = ReceivingEndError<<Security as ProcessSecurity>::Error, UserError, ReceiverError>;

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
{
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: MasterChannelDemultiplexingFunction<'c>,
    pub virtual_channel_demultiplexing_functions: &'p [VirtualChannelDemultiplexingFunction<'c>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, FarmParameters, Security>],
    pub multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
    pub multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
    pub multiplexer_access_point_reception_functions: &'p mut [MultiplexerAccessPointReceptionFunction<'c, 'b>],
    pub virtual_channel_packet_extraction_functions: &'p [VirtualChannelPacketExtractionFunction<'c, Length>],
}

impl<'p, 'c, 'b, FarmParameters, Security, Length> ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: MasterChannelDemultiplexingFunction<'c>,
        virtual_channel_demultiplexing_functions: &'p [VirtualChannelDemultiplexingFunction<'c>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, FarmParameters, Security>],
        multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
        multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
        multiplexer_access_point_reception_functions: &'p mut [MultiplexerAccessPointReceptionFunction<'c, 'b>],
        virtual_channel_packet_extraction_functions: &'p [VirtualChannelPacketExtractionFunction<'c, Length>],
    ) -> Self {
        Self {
            all_frames_reception_function,
            master_channel_demultiplexing_function,
            virtual_channel_demultiplexing_functions,
            virtual_channel_reception_functions,
            multiplexer_access_point_demultiplexing_functions,
            multiplexer_access_point_packet_extraction_functions,
            multiplexer_access_point_reception_functions,
            virtual_channel_packet_extraction_functions,
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.5.4 FARM-1 Procedure
    pub fn buffer_release_signal<UserError, ReceiverError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security, UserError, ReceiverError>> {
        match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => {
                virtual_channel_reception_function.buffer_release_signal();

                Ok(())
            },
            None => Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        }
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn communications_link_control_word<UserError, ReceiverError>(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, status_field: u8, no_radio_frequency_available_flag: bool, no_bit_lock_flag: bool, communications_link_control_word: &mut [u8]) -> Result<(), ProviderError<Security, UserError, ReceiverError>> {
        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        match virtual_channel_reception_function.communications_link_control_word(status_field, no_radio_frequency_available_flag, no_bit_lock_flag, communications_link_control_word) {
            Ok(()) => Ok(()),
            Err(virtual_channel_reception_function_error) => Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.6.3.4 VCA.indication
    fn virtual_channel_access_indication<'a>(frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> VirtualChannelAccessIndication<'a> {
        VirtualChannelAccessIndication {
            virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(frame_data_unit_indication.user_data),
            global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
            service_type: Some(frame_data_unit_indication.service_type),
            verification_status_code: None,
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn receive_sync<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: SyncUser<UserError>,
    {
        self.transfer_frames_sync(data, user)
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn receive_from_sync<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Receiver::Error>>
    where
        Receiver: SyncReceiver,
        User: SyncUser<UserError>,
    {
        let data_length = match receiver.receive(buffer) {
            Ok(data_length) => data_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let data_start = 0usize;
        let data_end = data_length;

        let data = match buffer.get_mut(data_start..data_end) {
            Some(data) => data,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        self.transfer_frames_sync(data, user)
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    fn transfer_frames_sync<User, UserError, ReceiverError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: SyncUser<UserError>,
    {
        let all_frames_reception_function = self.all_frames_reception_function;
        let presence_of_frame_error_control = all_frames_reception_function.presence_of_frame_error_control();
        let mut result = Ok(());

        for transfer_frame in all_frames_reception_function.receive(data) {
            let transfer_frame = match transfer_frame {
                Ok(transfer_frame) => transfer_frame,
                Err(_) => continue,
            };

            let global_virtual_channel_identifier = {
                let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
                    Ok(tc_transfer_frame) => tc_transfer_frame,
                    Err(_) => continue,
                };

                match self.master_channel_demultiplexing_function.demultiplex(&tc_transfer_frame) {
                    MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier) => {
                        if let Err(user_error) = SyncSender::send(user, &MasterChannelFrameIndication { frame: tc_transfer_frame, master_channel_identifier }) {
                            first_error(&mut result, ReceivingEndError::UserError(user_error));
                        }

                        continue;
                    },
                    MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_) => match self.virtual_channel_demultiplexing_functions.iter().find_map(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.demultiplex(&tc_transfer_frame)) {
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier)) => {
                            if let Err(user_error) = SyncSender::send(user, &VirtualChannelFrameIndication { frame: tc_transfer_frame, global_virtual_channel_identifier }) {
                                first_error(&mut result, ReceivingEndError::UserError(user_error));
                            }

                            continue;
                        },
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier)) => global_virtual_channel_identifier,
                        None => continue,
                    },
                }
            };

            if let Err(receiving_end_error) = self.virtual_channel_reception_sync(&global_virtual_channel_identifier, transfer_frame, user) {
                first_error(&mut result, receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    fn virtual_channel_reception_sync<User, UserError, ReceiverError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: SyncUser<UserError>,
    {
        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Ok(()),
        };

        let (service_access_point, frame_data_unit_indication) = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(Some(frame_data_unit)) => frame_data_unit,
            Ok(None) => return Ok(()),
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        match service_access_point {
            VirtualChannelServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction => self.multiplexer_access_point_demultiplexing_sync(&frame_data_unit_indication, user),
            VirtualChannelServiceAccessPoint::VirtualChannelPacketExtractionFunction => {
                let virtual_channel_packet_extraction_function = match self.virtual_channel_packet_extraction_functions.iter().find(|virtual_channel_packet_extraction_function| virtual_channel_packet_extraction_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
                    Some(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
                    None => return Ok(()),
                };

                let virtual_channel_packets = match virtual_channel_packet_extraction_function.extract(&frame_data_unit_indication) {
                    Ok(virtual_channel_packets) => virtual_channel_packets,
                    Err(virtual_channel_packet_extraction_function_error) => return Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
                };

                for virtual_channel_packet_indication in virtual_channel_packets {
                    if let Err(user_error) = SyncSender::send(user, &virtual_channel_packet_indication) {
                        return Err(ReceivingEndError::UserError(user_error));
                    }
                }

                Ok(())
            },
            VirtualChannelServiceAccessPoint::VirtualChannelAccessServiceUser => match SyncSender::send(user, &Self::virtual_channel_access_indication(&frame_data_unit_indication)) {
                Ok(()) => Ok(()),
                Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
    fn multiplexer_access_point_demultiplexing_sync<User, UserError, ReceiverError>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: SyncUser<UserError>,
    {
        let multiplexer_access_point_demultiplexing_function = match self.multiplexer_access_point_demultiplexing_functions.iter().find(|multiplexer_access_point_demultiplexing_function| multiplexer_access_point_demultiplexing_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            None => return Ok(()),
        };

        match multiplexer_access_point_demultiplexing_function.demultiplex(frame_data_unit_indication) {
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction(global_multiplexer_access_point_identifier)) => {
                let multiplexer_access_point_packet_extraction_function = match self.multiplexer_access_point_packet_extraction_functions.iter_mut().find(|multiplexer_access_point_packet_extraction_function| multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_packet_extraction_function) => multiplexer_access_point_packet_extraction_function,
                    None => return Ok(()),
                };

                let multiplexer_access_point_packets = match multiplexer_access_point_packet_extraction_function.extract(frame_data_unit_indication) {
                    Ok(multiplexer_access_point_packets) => multiplexer_access_point_packets,
                    Err(multiplexer_access_point_packet_extraction_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
                };

                for multiplexer_access_point_packet_indication in multiplexer_access_point_packets {
                    if let Err(user_error) = SyncSender::send(user, &multiplexer_access_point_packet_indication) {
                        return Err(ReceivingEndError::UserError(user_error));
                    }
                }

                Ok(())
            },
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointReceptionFunction(global_multiplexer_access_point_identifier)) => {
                let multiplexer_access_point_reception_function = match self.multiplexer_access_point_reception_functions.iter_mut().find(|multiplexer_access_point_reception_function| multiplexer_access_point_reception_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_reception_function) => multiplexer_access_point_reception_function,
                    None => return Ok(()),
                };

                match multiplexer_access_point_reception_function.receive(frame_data_unit_indication) {
                    Ok(Some(multiplexer_access_point_access_indication)) => match SyncSender::send(user, &multiplexer_access_point_access_indication) {
                        Ok(()) => Ok(()),
                        Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
                    },
                    Ok(None) => Ok(()),
                    Err(multiplexer_access_point_reception_function_error) => Err(ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(multiplexer_access_point_reception_function_error)),
                }
            },
            None => Ok(()),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub async fn receive_async<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: AsyncUser<UserError>,
    {
        self.transfer_frames_async(data, user).await
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub async fn receive_from_async<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Receiver::Error>>
    where
        Receiver: AsyncReceiver,
        User: AsyncUser<UserError>,
    {
        let data_length = match receiver.receive(buffer).await {
            Ok(data_length) => data_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let data_start = 0usize;
        let data_end = data_length;

        let data = match buffer.get_mut(data_start..data_end) {
            Some(data) => data,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        self.transfer_frames_async(data, user).await
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    async fn transfer_frames_async<User, UserError, ReceiverError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: AsyncUser<UserError>,
    {
        let all_frames_reception_function = self.all_frames_reception_function;
        let presence_of_frame_error_control = all_frames_reception_function.presence_of_frame_error_control();
        let mut result = Ok(());

        for transfer_frame in all_frames_reception_function.receive(data) {
            let transfer_frame = match transfer_frame {
                Ok(transfer_frame) => transfer_frame,
                Err(_) => continue,
            };

            let global_virtual_channel_identifier = {
                let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
                    Ok(tc_transfer_frame) => tc_transfer_frame,
                    Err(_) => continue,
                };

                match self.master_channel_demultiplexing_function.demultiplex(&tc_transfer_frame) {
                    MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier) => {
                        if let Err(user_error) = AsyncSender::send(user, &MasterChannelFrameIndication { frame: tc_transfer_frame, master_channel_identifier }).await {
                            first_error(&mut result, ReceivingEndError::UserError(user_error));
                        }

                        continue;
                    },
                    MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_) => match self.virtual_channel_demultiplexing_functions.iter().find_map(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.demultiplex(&tc_transfer_frame)) {
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier)) => {
                            if let Err(user_error) = AsyncSender::send(user, &VirtualChannelFrameIndication { frame: tc_transfer_frame, global_virtual_channel_identifier }).await {
                                first_error(&mut result, ReceivingEndError::UserError(user_error));
                            }

                            continue;
                        },
                        Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier)) => global_virtual_channel_identifier,
                        None => continue,
                    },
                }
            };

            if let Err(receiving_end_error) = self.virtual_channel_reception_async(&global_virtual_channel_identifier, transfer_frame, user).await {
                first_error(&mut result, receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    async fn virtual_channel_reception_async<User, UserError, ReceiverError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: AsyncUser<UserError>,
    {
        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Ok(()),
        };

        let (service_access_point, frame_data_unit_indication) = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(Some(frame_data_unit)) => frame_data_unit,
            Ok(None) => return Ok(()),
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        match service_access_point {
            VirtualChannelServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction => self.multiplexer_access_point_demultiplexing_async(&frame_data_unit_indication, user).await,
            VirtualChannelServiceAccessPoint::VirtualChannelPacketExtractionFunction => {
                let virtual_channel_packet_extraction_function = match self.virtual_channel_packet_extraction_functions.iter().find(|virtual_channel_packet_extraction_function| virtual_channel_packet_extraction_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
                    Some(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
                    None => return Ok(()),
                };

                let virtual_channel_packets = match virtual_channel_packet_extraction_function.extract(&frame_data_unit_indication) {
                    Ok(virtual_channel_packets) => virtual_channel_packets,
                    Err(virtual_channel_packet_extraction_function_error) => return Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
                };

                for virtual_channel_packet_indication in virtual_channel_packets {
                    if let Err(user_error) = AsyncSender::send(user, &virtual_channel_packet_indication).await {
                        return Err(ReceivingEndError::UserError(user_error));
                    }
                }

                Ok(())
            },
            VirtualChannelServiceAccessPoint::VirtualChannelAccessServiceUser => match AsyncSender::send(user, &Self::virtual_channel_access_indication(&frame_data_unit_indication)).await {
                Ok(()) => Ok(()),
                Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
    async fn multiplexer_access_point_demultiplexing_async<User, UserError, ReceiverError>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'_>, user: &mut User) -> Result<(), ProviderError<Security, UserError, ReceiverError>>
    where
        User: AsyncUser<UserError>,
    {
        let multiplexer_access_point_demultiplexing_function = match self.multiplexer_access_point_demultiplexing_functions.iter().find(|multiplexer_access_point_demultiplexing_function| multiplexer_access_point_demultiplexing_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            None => return Ok(()),
        };

        match multiplexer_access_point_demultiplexing_function.demultiplex(frame_data_unit_indication) {
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction(global_multiplexer_access_point_identifier)) => {
                let multiplexer_access_point_packet_extraction_function = match self.multiplexer_access_point_packet_extraction_functions.iter_mut().find(|multiplexer_access_point_packet_extraction_function| multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_packet_extraction_function) => multiplexer_access_point_packet_extraction_function,
                    None => return Ok(()),
                };

                let multiplexer_access_point_packets = match multiplexer_access_point_packet_extraction_function.extract(frame_data_unit_indication) {
                    Ok(multiplexer_access_point_packets) => multiplexer_access_point_packets,
                    Err(multiplexer_access_point_packet_extraction_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
                };

                for multiplexer_access_point_packet_indication in multiplexer_access_point_packets {
                    if let Err(user_error) = AsyncSender::send(user, &multiplexer_access_point_packet_indication).await {
                        return Err(ReceivingEndError::UserError(user_error));
                    }
                }

                Ok(())
            },
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointReceptionFunction(global_multiplexer_access_point_identifier)) => {
                let multiplexer_access_point_reception_function = match self.multiplexer_access_point_reception_functions.iter_mut().find(|multiplexer_access_point_reception_function| multiplexer_access_point_reception_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_reception_function) => multiplexer_access_point_reception_function,
                    None => return Ok(()),
                };

                match multiplexer_access_point_reception_function.receive(frame_data_unit_indication) {
                    Ok(Some(multiplexer_access_point_access_indication)) => match AsyncSender::send(user, &multiplexer_access_point_access_indication).await {
                        Ok(()) => Ok(()),
                        Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
                    },
                    Ok(None) => Ok(()),
                    Err(multiplexer_access_point_reception_function_error) => Err(ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(multiplexer_access_point_reception_function_error)),
                }
            },
            None => Ok(()),
        }
    }
}

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
fn first_error<Error>(result: &mut Result<(), Error>, error: Error) {
    if result.is_ok() {
        *result = Err(error);
    }
}

#[cfg(test)]
mod test {
    use core::future::Future;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::sync_receiver::SyncReceiver;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::block_on;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWord;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::test::FailingUser;
    use crate::service::test::Indication;
    use crate::service::test::Recorder;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    const RECEIVER_LENGTH: usize = 64;

    struct TestReceiver {
        data: [u8; RECEIVER_LENGTH],
        length: usize,
        reported_length: usize,
        failing: bool,
    }

    impl TestReceiver {
        fn new(received: &[u8]) -> Self {
            let mut data = [0u8; RECEIVER_LENGTH];
            let data_start = 0usize;
            let data_end = received.len();

            data[data_start..data_end].copy_from_slice(received);

            Self { data, length: received.len(), reported_length: received.len(), failing: false }
        }

        fn copy(&mut self, buffer: &mut [u8]) -> Result<usize, ()> {
            if self.failing {
                return Err(());
            }

            let data_start = 0usize;
            let data_end = self.length;

            buffer[data_start..data_end].copy_from_slice(&self.data[data_start..data_end]);

            Ok(self.reported_length)
        }
    }

    impl SyncReceiver for TestReceiver {
        type Error = ();

        fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            self.copy(buffer)
        }
    }

    impl AsyncReceiver for TestReceiver {
        type Error = ();

        fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>> {
            let result = self.copy(buffer);

            async move { result }
        }
    }

    fn assert_receive_from(asynchronous: bool) {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2, 3];
        let virtual_channel_access_request = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&data), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(SyncSender::send(&mut sending_end, &virtual_channel_access_request), Ok(()));

        let mut receiver = TestReceiver::new(sending_end.channel_coding.received());
        let mut buffer = [0u8; RECEIVER_LENGTH];
        let mut recorder = Recorder::new();

        let result = if asynchronous { block_on(receiving_end.receive_from_async(&mut receiver, &mut buffer, &mut recorder)) } else { receiving_end.receive_from_sync(&mut receiver, &mut buffer, &mut recorder) };

        assert_eq!(result, Ok(()));
        assert!(recorder.find(Indication::VirtualChannelAccess).next().is_some_and(|record| record.data() == data));

        receiver.reported_length = RECEIVER_LENGTH + 1;

        let result = if asynchronous { block_on(receiving_end.receive_from_async(&mut receiver, &mut buffer, &mut recorder)) } else { receiving_end.receive_from_sync(&mut receiver, &mut buffer, &mut recorder) };

        assert_eq!(result, Err(ReceivingEndError::InvalidReceivedLength));

        receiver.failing = true;

        let result = if asynchronous { block_on(receiving_end.receive_from_async(&mut receiver, &mut buffer, &mut recorder)) } else { receiving_end.receive_from_sync(&mut receiver, &mut buffer, &mut recorder) };

        assert_eq!(result, Err(ReceivingEndError::ReceiverError(())));

        let mut failing_user = FailingUser;
        let received = sending_end.channel_coding.received();

        let result = if asynchronous { block_on(receiving_end.receive_async(received, &mut failing_user)) } else { receiving_end.receive_sync(received, &mut failing_user) };

        assert_eq!(result, Err(ReceivingEndError::UserError(())));
    }

    #[test]
    fn receives_from_lower_layer_synchronously() {
        assert_receive_from(false);
    }

    #[test]
    fn receives_from_lower_layer_asynchronously() {
        assert_receive_from(true);
    }

    #[test]
    fn discards_invalid_transfer_frames() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut corrupted = crate::function::test::transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 3, true);
        let mut unmanaged = crate::function::test::transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 9, true);
        let corrupted_index = 6usize;
        let mut recorder = Recorder::new();

        corrupted[corrupted_index] ^= 0xFF;

        assert_eq!(receiving_end.receive_sync(&mut corrupted, &mut recorder), Ok(()));
        assert_eq!(receiving_end.receive_sync(&mut unmanaged, &mut recorder), Ok(()));
        assert_eq!(recorder.count, 0);
        assert_eq!(sending_end.channel_coding.count, 0);
    }

    #[test]
    fn reports_communications_link_control_words() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        assert_eq!(receiving_end.communications_link_control_word::<(), ()>(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), 0, false, true, &mut buffer), Ok(()));
        assert_eq!(expect(CommunicationsLinkControlWord::new(&buffer)).virtual_channel_identification(), 1);
        assert!(expect(CommunicationsLinkControlWord::new(&buffer)).no_bit_lock_flag());
        assert_eq!(receiving_end.communications_link_control_word::<(), ()>(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4), 0, false, false, &mut buffer), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(receiving_end.buffer_release_signal::<(), ()>(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)), Ok(()));
        assert_eq!(receiving_end.buffer_release_signal::<(), ()>(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4)), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.channel_coding.count, 0);
    }
}
