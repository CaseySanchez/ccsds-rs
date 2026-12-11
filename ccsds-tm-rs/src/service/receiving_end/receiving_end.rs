use core::convert::Infallible;

use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::VirtualChannelAccessStatusFields;
use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_indication::MasterChannelFrameSecondaryHeaderIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_indication::VirtualChannelFrameSecondaryHeaderIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
use crate::service_data_unit::packet::packet::Packet;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

pub use crate::service::receiving_end::AsyncUser;
pub use crate::service::receiving_end::ReceivingEndError;
pub use crate::service::receiving_end::SyncUser;

type ProviderError<Security, UserError, ReceiverError> = ReceivingEndError<<Security as ProcessSecurity>::Error, UserError, ReceiverError>;

/// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Security, Length> {
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
    pub packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
}

impl<'p, 'c, 'b, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEnd<'p, 'c, 'b, Security, Length> {
    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
        packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
    ) -> Self {
        Self { all_frames_reception_function, master_channel_demultiplexing_function, master_channel_reception_functions, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions }
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    fn global_virtual_channel_identifier<UserError, ReceiverError>(transfer_frame: &[u8]) -> Result<GlobalVirtualChannelIdentifier, ProviderError<Security, UserError, ReceiverError>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
            Some(transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(ReceivingEndError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        Ok(GlobalVirtualChannelIdentifier { master_channel_identifier: MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header), virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier() })
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_sync<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: SyncUser<UserError>,
    {
        let transfer_frame_length = self.all_frames_reception_function.transfer_frame_length();

        if transfer_frame_length == 0 || !data.len().is_multiple_of(transfer_frame_length) {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        let mut result = Ok(());

        for transfer_frame in data.chunks_exact_mut(transfer_frame_length) {
            if let Err(receiving_end_error) = self.transfer_frame_sync(transfer_frame, user)
                && result.is_ok()
            {
                result = Err(receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_from_sync<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Receiver::Error>>
    where
        Receiver: SyncReceiver,
        User: SyncUser<UserError>,
    {
        let received_length = match receiver.receive(buffer) {
            Ok(received_length) => received_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let received_start = 0usize;
        let received_end = received_length;

        let data = match buffer.get_mut(received_start..received_end) {
            Some(data) => data,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        match self.receive_sync(data, user) {
            Ok(()) => Ok(()),
            Err(receiving_end_error) => Err(receiving_end_error.with_receiver_error()),
        }
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    fn transfer_frame_sync<User, UserError>(&mut self, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: SyncUser<UserError>,
    {
        let presence_of_frame_error_control = self.all_frames_reception_function.presence_of_frame_error_control();

        let transfer_frame = match self.all_frames_reception_function.receive(transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(_) => return Ok(()),
        };

        let global_virtual_channel_identifier = match Self::global_virtual_channel_identifier(transfer_frame) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let master_channel_identifier = global_virtual_channel_identifier.master_channel_identifier;

        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Self::master_channel_frame_indication_sync(user, transfer_frame, presence_of_frame_error_control, master_channel_identifier, frame_loss_flag),
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        let master_channel_reception_function = match self.master_channel_reception_functions.iter_mut().find(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier)) {
            Some(master_channel_reception_function) => master_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let master_channel_reception_output = match master_channel_reception_function.receive(transfer_frame) {
            Ok(master_channel_reception_output) => master_channel_reception_output,
            Err(master_channel_reception_function_error) => return Err(ReceivingEndError::MasterChannelReceptionFunctionError(master_channel_reception_function_error)),
        };

        if let Some(frame_secondary_header_service_data_unit) = master_channel_reception_output.frame_secondary_header_service_data_unit
            && let Err(receiving_end_error) = Self::master_channel_frame_secondary_header_indication_sync(user, frame_secondary_header_service_data_unit, master_channel_identifier, master_channel_reception_output.loss_flag)
        {
            return Err(receiving_end_error);
        }

        if let Some(operational_control_field_service_data_unit) = master_channel_reception_output.operational_control_field_service_data_unit
            && let Err(receiving_end_error) = Self::master_channel_operational_control_field_indication_sync(user, operational_control_field_service_data_unit, master_channel_identifier, master_channel_reception_output.loss_flag)
        {
            return Err(receiving_end_error);
        }

        if let Some(virtual_channel_demultiplexing_function) = self.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => return Self::virtual_channel_frame_indication_sync(user, transfer_frame, presence_of_frame_error_control, global_virtual_channel_identifier, frame_loss_flag),
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(virtual_channel_demultiplexing_function_error) => return Err(ReceivingEndError::VirtualChannelDemultiplexingFunctionError(virtual_channel_demultiplexing_function_error)),
            }
        }

        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let virtual_channel_reception_output = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(virtual_channel_reception_output) => virtual_channel_reception_output,
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        if let Some(frame_secondary_header_service_data_unit) = virtual_channel_reception_output.frame_secondary_header_service_data_unit
            && let Err(receiving_end_error) = Self::virtual_channel_frame_secondary_header_indication_sync(user, frame_secondary_header_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag)
        {
            return Err(receiving_end_error);
        }

        if let Some(operational_control_field_service_data_unit) = virtual_channel_reception_output.operational_control_field_service_data_unit
            && let Err(receiving_end_error) = Self::virtual_channel_operational_control_field_indication_sync(user, operational_control_field_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag)
        {
            return Err(receiving_end_error);
        }

        match virtual_channel_reception_output.data_unit {
            VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields } => Self::virtual_channel_access_indication_sync(user, virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag),
            VirtualChannelReceptionDataUnit::TransferFrameDataField(transfer_frame_data_field_indication) => self.virtual_channel_packet_indication_sync(user, transfer_frame_data_field_indication),
        }
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_async<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: AsyncUser<UserError>,
    {
        let transfer_frame_length = self.all_frames_reception_function.transfer_frame_length();

        if transfer_frame_length == 0 || !data.len().is_multiple_of(transfer_frame_length) {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        let mut result = Ok(());

        for transfer_frame in data.chunks_exact_mut(transfer_frame_length) {
            if let Err(receiving_end_error) = self.transfer_frame_async(transfer_frame, user).await
                && result.is_ok()
            {
                result = Err(receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_from_async<Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Receiver::Error>>
    where
        Receiver: AsyncReceiver,
        User: AsyncUser<UserError>,
    {
        let received_length = match receiver.receive(buffer).await {
            Ok(received_length) => received_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let received_start = 0usize;
        let received_end = received_length;

        let data = match buffer.get_mut(received_start..received_end) {
            Some(data) => data,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        match self.receive_async(data, user).await {
            Ok(()) => Ok(()),
            Err(receiving_end_error) => Err(receiving_end_error.with_receiver_error()),
        }
    }

    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    async fn transfer_frame_async<User, UserError>(&mut self, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: AsyncUser<UserError>,
    {
        let presence_of_frame_error_control = self.all_frames_reception_function.presence_of_frame_error_control();

        let transfer_frame = match self.all_frames_reception_function.receive(transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(_) => return Ok(()),
        };

        let global_virtual_channel_identifier = match Self::global_virtual_channel_identifier(transfer_frame) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let master_channel_identifier = global_virtual_channel_identifier.master_channel_identifier;

        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Self::master_channel_frame_indication_async(user, transfer_frame, presence_of_frame_error_control, master_channel_identifier, frame_loss_flag).await,
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        let master_channel_reception_function = match self.master_channel_reception_functions.iter_mut().find(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier)) {
            Some(master_channel_reception_function) => master_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let master_channel_reception_output = match master_channel_reception_function.receive(transfer_frame) {
            Ok(master_channel_reception_output) => master_channel_reception_output,
            Err(master_channel_reception_function_error) => return Err(ReceivingEndError::MasterChannelReceptionFunctionError(master_channel_reception_function_error)),
        };

        if let Some(frame_secondary_header_service_data_unit) = master_channel_reception_output.frame_secondary_header_service_data_unit
            && let Err(receiving_end_error) = Self::master_channel_frame_secondary_header_indication_async(user, frame_secondary_header_service_data_unit, master_channel_identifier, master_channel_reception_output.loss_flag).await
        {
            return Err(receiving_end_error);
        }

        if let Some(operational_control_field_service_data_unit) = master_channel_reception_output.operational_control_field_service_data_unit
            && let Err(receiving_end_error) = Self::master_channel_operational_control_field_indication_async(user, operational_control_field_service_data_unit, master_channel_identifier, master_channel_reception_output.loss_flag).await
        {
            return Err(receiving_end_error);
        }

        if let Some(virtual_channel_demultiplexing_function) = self.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => return Self::virtual_channel_frame_indication_async(user, transfer_frame, presence_of_frame_error_control, global_virtual_channel_identifier, frame_loss_flag).await,
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(virtual_channel_demultiplexing_function_error) => return Err(ReceivingEndError::VirtualChannelDemultiplexingFunctionError(virtual_channel_demultiplexing_function_error)),
            }
        }

        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let virtual_channel_reception_output = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(virtual_channel_reception_output) => virtual_channel_reception_output,
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        if let Some(frame_secondary_header_service_data_unit) = virtual_channel_reception_output.frame_secondary_header_service_data_unit
            && let Err(receiving_end_error) = Self::virtual_channel_frame_secondary_header_indication_async(user, frame_secondary_header_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await
        {
            return Err(receiving_end_error);
        }

        if let Some(operational_control_field_service_data_unit) = virtual_channel_reception_output.operational_control_field_service_data_unit
            && let Err(receiving_end_error) = Self::virtual_channel_operational_control_field_indication_async(user, operational_control_field_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await
        {
            return Err(receiving_end_error);
        }

        match virtual_channel_reception_output.data_unit {
            VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields } => Self::virtual_channel_access_indication_async(user, virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await,
            VirtualChannelReceptionDataUnit::TransferFrameDataField(transfer_frame_data_field_indication) => self.virtual_channel_packet_indication_async(user, transfer_frame_data_field_indication).await,
        }
    }

    /// CCSDS 132.0-B-3 - 3.3.3.3 VCP.indication
    fn virtual_channel_packet_indication_sync<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_indication.global_virtual_channel_identifier;

        let packet_extraction_function = match self.packet_extraction_functions.iter_mut().find(|packet_extraction_function| packet_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(packet_extraction_function) => packet_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_extraction = match packet_extraction_function.extract(transfer_frame_data_field_indication) {
            Ok(packet_extraction) => packet_extraction,
            Err(packet_extraction_function_error) => return Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
        };

        let mut result = Ok(());

        while let Some(packet_extraction_output) = packet_extraction.next_packet() {
            let packet_extraction_output = match packet_extraction_output {
                Ok(packet_extraction_output) => packet_extraction_output,
                Err(packet_extraction_function_error) => {
                    if result.is_ok() {
                        result = Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error));
                    }

                    continue;
                },
            };

            if let Err(user_error) = user.send(&VirtualChannelPacketIndication { packet: Packet::new(packet_extraction_output.packet), global_virtual_channel_identifier, packet_version_number: packet_extraction_output.packet_version_number, packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator), verification_status_code: None })
                && result.is_ok()
            {
                result = Err(ReceivingEndError::UserError(user_error));
            }
        }

        result
    }

    /// CCSDS 132.0-B-3 - 3.3.3.3 VCP.indication
    async fn virtual_channel_packet_indication_async<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_indication.global_virtual_channel_identifier;

        let packet_extraction_function = match self.packet_extraction_functions.iter_mut().find(|packet_extraction_function| packet_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(packet_extraction_function) => packet_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_extraction = match packet_extraction_function.extract(transfer_frame_data_field_indication) {
            Ok(packet_extraction) => packet_extraction,
            Err(packet_extraction_function_error) => return Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
        };

        let mut result = Ok(());

        while let Some(packet_extraction_output) = packet_extraction.next_packet() {
            let packet_extraction_output = match packet_extraction_output {
                Ok(packet_extraction_output) => packet_extraction_output,
                Err(packet_extraction_function_error) => {
                    if result.is_ok() {
                        result = Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error));
                    }

                    continue;
                },
            };

            if let Err(user_error) = user.send(&VirtualChannelPacketIndication { packet: Packet::new(packet_extraction_output.packet), global_virtual_channel_identifier, packet_version_number: packet_extraction_output.packet_version_number, packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator), verification_status_code: None }).await
                && result.is_ok()
            {
                result = Err(ReceivingEndError::UserError(user_error));
            }
        }

        result
    }

    /// CCSDS 132.0-B-3 - 3.4.3.3 VCA.indication
    fn virtual_channel_access_indication_sync<User, UserError>(user: &mut User, virtual_channel_access_service_data_unit: &[u8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>,
    {
        let virtual_channel_access_service_data_unit = VirtualChannelAccessServiceDataUnit::new(virtual_channel_access_service_data_unit);

        match user.send(&VirtualChannelAccessIndication { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag: Some(loss_flag), verification_status_code: None }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.4.3.3 VCA.indication
    async fn virtual_channel_access_indication_async<User, UserError>(user: &mut User, virtual_channel_access_service_data_unit: &[u8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>,
    {
        let virtual_channel_access_service_data_unit = VirtualChannelAccessServiceDataUnit::new(virtual_channel_access_service_data_unit);

        match user.send(&VirtualChannelAccessIndication { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag: Some(loss_flag), verification_status_code: None }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.5.3.3 VC_FSH.indication
    fn virtual_channel_frame_secondary_header_indication_sync<User, UserError>(user: &mut User, frame_secondary_header_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<VirtualChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>,
    {
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        match user.send(&VirtualChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit, global_virtual_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.5.3.3 VC_FSH.indication
    async fn virtual_channel_frame_secondary_header_indication_async<User, UserError>(user: &mut User, frame_secondary_header_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<VirtualChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>,
    {
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        match user.send(&VirtualChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit, global_virtual_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.6.3.3 VC_OCF.indication
    fn virtual_channel_operational_control_field_indication_sync<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>,
    {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match user.send(&VirtualChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.6.3.3 VC_OCF.indication
    async fn virtual_channel_operational_control_field_indication_async<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>,
    {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match user.send(&VirtualChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.7.3.3 VCF.indication
    fn virtual_channel_frame_indication_sync<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_error_control: bool, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match TmTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(tm_transfer_frame_error) => return Err(ReceivingEndError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        match user.send(&VirtualChannelFrameIndication { frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.7.3.3 VCF.indication
    async fn virtual_channel_frame_indication_async<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_error_control: bool, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match TmTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(tm_transfer_frame_error) => return Err(ReceivingEndError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        match user.send(&VirtualChannelFrameIndication { frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.8.3.3 MC_FSH.indication
    fn master_channel_frame_secondary_header_indication_sync<User, UserError>(user: &mut User, frame_secondary_header_service_data_unit: &[u8], master_channel_identifier: MasterChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<MasterChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>,
    {
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        match user.send(&MasterChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit, master_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.8.3.3 MC_FSH.indication
    async fn master_channel_frame_secondary_header_indication_async<User, UserError>(user: &mut User, frame_secondary_header_service_data_unit: &[u8], master_channel_identifier: MasterChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<MasterChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>,
    {
        let frame_secondary_header_service_data_unit = match FrameSecondaryHeaderServiceDataUnit::new(frame_secondary_header_service_data_unit) {
            Ok(frame_secondary_header_service_data_unit) => frame_secondary_header_service_data_unit,
            Err(frame_secondary_header_service_data_unit_error) => return Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(frame_secondary_header_service_data_unit_error)),
        };

        match user.send(&MasterChannelFrameSecondaryHeaderIndication { frame_secondary_header_service_data_unit, master_channel_identifier, frame_secondary_header_service_data_unit_loss_flag: Some(loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
    fn master_channel_operational_control_field_indication_sync<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], master_channel_identifier: MasterChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>,
    {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match user.send(&MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, master_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
    async fn master_channel_operational_control_field_indication_async<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], master_channel_identifier: MasterChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>,
    {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match user.send(&MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, master_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.10.3.3 MCF.indication
    fn master_channel_frame_indication_sync<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_error_control: bool, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> SyncSender<MasterChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match TmTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(tm_transfer_frame_error) => return Err(ReceivingEndError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        match user.send(&MasterChannelFrameIndication { frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.10.3.3 MCF.indication
    async fn master_channel_frame_indication_async<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_error_control: bool, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> AsyncSender<MasterChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match TmTransferFrame::new(transfer_frame, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(tm_transfer_frame_error) => return Err(ReceivingEndError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        match user.send(&MasterChannelFrameIndication { frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }
}

impl<ProcessSecurityError, UserError> ReceivingEndError<ProcessSecurityError, UserError, Infallible> {
    /// CCSDS 132.0-B-3 - 4.3 Protocol Procedures at the Receiving End
    fn with_receiver_error<ReceiverError>(self) -> ReceivingEndError<ProcessSecurityError, UserError, ReceiverError> {
        match self {
            ReceivingEndError::UnmanagedServiceAccessPoint => ReceivingEndError::UnmanagedServiceAccessPoint,
            ReceivingEndError::InvalidReceivedLength => ReceivingEndError::InvalidReceivedLength,
            ReceivingEndError::TransferFramePrimaryHeaderError(error) => ReceivingEndError::TransferFramePrimaryHeaderError(error),
            ReceivingEndError::TmTransferFrameError(error) => ReceivingEndError::TmTransferFrameError(error),
            ReceivingEndError::MasterChannelDemultiplexingFunctionError(error) => ReceivingEndError::MasterChannelDemultiplexingFunctionError(error),
            ReceivingEndError::MasterChannelReceptionFunctionError(error) => ReceivingEndError::MasterChannelReceptionFunctionError(error),
            ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error) => ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error),
            ReceivingEndError::VirtualChannelReceptionFunctionError(error) => ReceivingEndError::VirtualChannelReceptionFunctionError(error),
            ReceivingEndError::PacketExtractionFunctionError(error) => ReceivingEndError::PacketExtractionFunctionError(error),
            ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(error) => ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(error),
            ReceivingEndError::OperationalControlFieldServiceDataUnitError(error) => ReceivingEndError::OperationalControlFieldServiceDataUnitError(error),
            ReceivingEndError::ReceiverError(infallible) => match infallible {},
            ReceivingEndError::UserError(error) => ReceivingEndError::UserError(error),
        }
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::sync_receiver::SyncReceiver;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::TransferFrameDataFieldIndication;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::service::PacketQualityIndicator;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::RecordingUser;
    use crate::service::test::SHORT_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::VALID_VIRTUAL_CHANNEL_IDENTIFIERS;
    use crate::service::test::block_on;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;

    type TestReceivingEnd<'p, 'c, 'b> = ReceivingEnd<'p, 'c, 'b, NoSpaceDataLinkSecurity, SpacePacketAndEncapsulationPacket>;

    struct TestReceiver<'a> {
        data: &'a [u8],
    }

    impl SyncReceiver for TestReceiver<'_> {
        type Error = Infallible;

        fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            buffer[..self.data.len()].copy_from_slice(self.data);

            Ok(self.data.len())
        }
    }

    impl AsyncReceiver for TestReceiver<'_> {
        type Error = Infallible;

        async fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            SyncReceiver::receive(self, buffer)
        }
    }

    fn generate(transfer_frames: &mut [u8; 2 * TRANSFER_FRAME_LENGTH]) {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 }));
        expect(sending_end.release_sync());
        expect(sending_end.release_sync());

        transfer_frames.copy_from_slice(&sending_end.channel_coding.buffer[..2 * TRANSFER_FRAME_LENGTH]);
    }

    fn encode_frame_error_control_field(transfer_frame: &mut [u8]) {
        let (encoded_transfer_frame, frame_error_control_field) = transfer_frame.split_at_mut(TRANSFER_FRAME_LENGTH - 2);

        expect(FrameErrorControlFieldMut::new(frame_error_control_field)).frame_error_control_field_encoding_procedure(encoded_transfer_frame);
    }

    #[test]
    fn receives_transfer_frames() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();
        let mut buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        expect(receiving_end.receive_from_sync(&mut TestReceiver { data: &transfer_frames }, &mut buffer, &mut user));

        assert_eq!(user.packet_count, 1);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.master_channel_operational_control_field_count, 2);

        expect(block_on(receiving_end.receive_from_async(&mut TestReceiver { data: &transfer_frames[..TRANSFER_FRAME_LENGTH] }, &mut buffer, &mut user)));

        assert_eq!(user.master_channel_operational_control_field_count, 3);
        assert!(user.loss_flags);
    }

    #[test]
    fn discards_transfer_frames_with_detected_errors() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        transfer_frames[10] ^= 0xFF;

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();

        expect(receiving_end.receive_sync(&mut transfer_frames, &mut user));

        assert_eq!(user.packet_count, 0);
        assert_eq!(user.master_channel_operational_control_field_count, 1);
        assert_eq!(receiving_end.receive_sync(&mut transfer_frames[..TRANSFER_FRAME_LENGTH + 1], &mut user), Err(ReceivingEndError::InvalidReceivedLength));
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        transfer_frames[1] = 0x21;

        encode_frame_error_control_field(&mut transfer_frames[..TRANSFER_FRAME_LENGTH]);

        loopback_fixture!(_sending_end, receiving_end);

        let mut user = RecordingUser::default();

        assert_eq!(block_on(receiving_end.receive_async(&mut transfer_frames[..TRANSFER_FRAME_LENGTH], &mut user)), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn routes_frame_services() {
        let mut transfer_frames = [0u8; 2 * TRANSFER_FRAME_LENGTH];

        generate(&mut transfer_frames);

        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let master_channel = MasterChannelManagedParameters { valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS, ..master_channel(None, true) };
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 0))];
        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_demultiplexing_functions = [expect(VirtualChannelDemultiplexingFunction::new(master_channel, &mut virtual_channel_frame_service_access_points))];
        let mut virtual_channel_reception_functions: [VirtualChannelReceptionFunction<'_, NoSpaceDataLinkSecurity>; 0] = [];
        let mut packet_extraction_functions: [PacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];

        let mut receiving_end = ReceivingEnd::new(expect(AllFramesReceptionFunction::new(physical_channel)), None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);
        let mut user = RecordingUser::default();
        let mut virtual_channel_frames = transfer_frames;

        expect(receiving_end.receive_sync(&mut virtual_channel_frames, &mut user));

        assert_eq!(user.virtual_channel_frame_count, 2);
        assert_eq!(user.frame_loss_flags[..2], [Some(false), Some(false)]);
        assert_eq!(user.master_channel_operational_control_field_count, 2);

        receiving_end.master_channel_demultiplexing_function = Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points)));

        expect(block_on(receiving_end.receive_async(&mut transfer_frames, &mut user)));

        assert_eq!(user.master_channel_frame_count, 2);
        assert_eq!(user.virtual_channel_frame_count, 2);
        assert_eq!(user.master_channel_operational_control_field_count, 2);
    }

    fn transfer_frame_data_field() -> [u8; 20] {
        let mut transfer_frame_data_field = [0u8; 20];

        transfer_frame_data_field[..12].copy_from_slice(&LONG_SPACE_PACKET);
        transfer_frame_data_field[12..].copy_from_slice(&SHORT_SPACE_PACKET);

        transfer_frame_data_field
    }

    #[test]
    fn delivers_virtual_channel_packet_indications() {
        loopback_fixture!(_sending_end, receiving_end);

        let transfer_frame_data_field = transfer_frame_data_field();
        let mut user = RecordingUser::default();

        expect(receiving_end.virtual_channel_packet_indication_sync(&mut user, TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), transfer_frame_data_field: &transfer_frame_data_field, first_header_pointer: 0, loss_flag: false }));
        expect(block_on(receiving_end.virtual_channel_packet_indication_async(&mut user, TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), transfer_frame_data_field: &transfer_frame_data_field, first_header_pointer: 0, loss_flag: false })));

        assert_eq!(user.packet_count, 4);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert_eq!(user.packet(1), &SHORT_SPACE_PACKET);
        assert_eq!(user.packet_global_virtual_channel_identifiers[2], Some(global_virtual_channel_identifier(1, 2)));
        assert_eq!(user.packet_quality_indicators[0], Some(PacketQualityIndicator::Complete));
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_packet_indications() {
        loopback_fixture!(_sending_end, receiving_end);

        let transfer_frame_data_field = transfer_frame_data_field();
        let mut user = RecordingUser::default();

        assert_eq!(receiving_end.virtual_channel_packet_indication_sync(&mut user, TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), transfer_frame_data_field: &transfer_frame_data_field, first_header_pointer: 0, loss_flag: false }), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(receiving_end.virtual_channel_packet_indication_async(&mut user, TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), transfer_frame_data_field: &transfer_frame_data_field, first_header_pointer: 0, loss_flag: false })), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(user.packet_count, 0);
    }

    #[test]
    fn delivers_virtual_channel_access_indications() {
        let virtual_channel_access_status_fields = VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 };
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::virtual_channel_access_indication_sync(&mut user, &[0xC0; 20], virtual_channel_access_status_fields, global_virtual_channel_identifier(1, 1), false));
        expect(block_on(TestReceivingEnd::virtual_channel_access_indication_async(&mut user, &[0xC0; 20], virtual_channel_access_status_fields, global_virtual_channel_identifier(1, 1), false)));

        assert_eq!(user.virtual_channel_access_count, 2);
        assert_eq!(&user.virtual_channel_access_service_data_unit[..20], &[0xC0; 20]);
    }

    #[test]
    fn delivers_virtual_channel_frame_secondary_header_indications() {
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::virtual_channel_frame_secondary_header_indication_sync(&mut user, &[0x01, 0xAB], global_virtual_channel_identifier(1, 2), false));
        expect(block_on(TestReceivingEnd::virtual_channel_frame_secondary_header_indication_async(&mut user, &[0x01, 0xAB], global_virtual_channel_identifier(1, 2), false)));

        assert_eq!(user.virtual_channel_frame_secondary_header_count, 2);
        assert_eq!(user.virtual_channel_frame_secondary_header_service_data_unit, [0x01, 0xAB]);
    }

    #[test]
    fn rejects_invalid_virtual_channel_frame_secondary_header_service_data_units() {
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::virtual_channel_frame_secondary_header_indication_sync(&mut user, &[0x01], global_virtual_channel_identifier(1, 2), false), Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(_))));
        assert!(matches!(block_on(TestReceivingEnd::virtual_channel_frame_secondary_header_indication_async(&mut user, &[0x01], global_virtual_channel_identifier(1, 2), false)), Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(_))));
    }

    #[test]
    fn delivers_virtual_channel_operational_control_field_indications() {
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::virtual_channel_operational_control_field_indication_sync(&mut user, &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier(1, 0), false));
        expect(block_on(TestReceivingEnd::virtual_channel_operational_control_field_indication_async(&mut user, &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier(1, 0), false)));

        assert_eq!(user.virtual_channel_operational_control_field_count, 2);
        assert!(!user.loss_flags);
    }

    #[test]
    fn rejects_invalid_virtual_channel_operational_control_field_service_data_units() {
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::virtual_channel_operational_control_field_indication_sync(&mut user, &[0x01, 0x02, 0x03], global_virtual_channel_identifier(1, 0), false), Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(_))));
        assert!(matches!(block_on(TestReceivingEnd::virtual_channel_operational_control_field_indication_async(&mut user, &[0x01, 0x02, 0x03], global_virtual_channel_identifier(1, 0), false)), Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(_))));
    }

    #[test]
    fn delivers_virtual_channel_frame_indications() {
        let transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::virtual_channel_frame_indication_sync(&mut user, &transfer_frame, true, global_virtual_channel_identifier(1, 0), false));
        expect(block_on(TestReceivingEnd::virtual_channel_frame_indication_async(&mut user, &transfer_frame, true, global_virtual_channel_identifier(1, 0), true)));

        assert_eq!(user.virtual_channel_frame_count, 2);
        assert_eq!(user.frame_loss_flags[..2], [Some(false), Some(true)]);
    }

    #[test]
    fn rejects_invalid_virtual_channel_frames() {
        let transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::virtual_channel_frame_indication_sync(&mut user, &transfer_frame[..4], true, global_virtual_channel_identifier(1, 0), false), Err(ReceivingEndError::TmTransferFrameError(_))));
        assert!(matches!(block_on(TestReceivingEnd::virtual_channel_frame_indication_async(&mut user, &transfer_frame[..4], true, global_virtual_channel_identifier(1, 0), false)), Err(ReceivingEndError::TmTransferFrameError(_))));
        assert_eq!(user.virtual_channel_frame_count, 0);
    }

    #[test]
    fn delivers_master_channel_frame_secondary_header_indications() {
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::master_channel_frame_secondary_header_indication_sync(&mut user, &[0x01, 0xAB], master_channel_identifier(1), false));
        expect(block_on(TestReceivingEnd::master_channel_frame_secondary_header_indication_async(&mut user, &[0x01, 0xAB], master_channel_identifier(1), false)));

        assert_eq!(user.master_channel_frame_secondary_header_count, 2);
        assert!(!user.loss_flags);
    }

    #[test]
    fn rejects_invalid_master_channel_frame_secondary_header_service_data_units() {
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::master_channel_frame_secondary_header_indication_sync(&mut user, &[0x01], master_channel_identifier(1), false), Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(_))));
        assert!(matches!(block_on(TestReceivingEnd::master_channel_frame_secondary_header_indication_async(&mut user, &[0x01], master_channel_identifier(1), false)), Err(ReceivingEndError::FrameSecondaryHeaderServiceDataUnitError(_))));
    }

    #[test]
    fn delivers_master_channel_operational_control_field_indications() {
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::master_channel_operational_control_field_indication_sync(&mut user, &[0x01, 0x02, 0x03, 0x04], master_channel_identifier(1), false));
        expect(block_on(TestReceivingEnd::master_channel_operational_control_field_indication_async(&mut user, &[0x01, 0x02, 0x03, 0x04], master_channel_identifier(1), false)));

        assert_eq!(user.master_channel_operational_control_field_count, 2);
        assert_eq!(user.master_channel_operational_control_field_service_data_unit, [0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn rejects_invalid_master_channel_operational_control_field_service_data_units() {
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::master_channel_operational_control_field_indication_sync(&mut user, &[0x01, 0x02, 0x03], master_channel_identifier(1), false), Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(_))));
        assert!(matches!(block_on(TestReceivingEnd::master_channel_operational_control_field_indication_async(&mut user, &[0x01, 0x02, 0x03], master_channel_identifier(1), false)), Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(_))));
    }

    #[test]
    fn delivers_master_channel_frame_indications() {
        let transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let mut user = RecordingUser::default();

        expect(TestReceivingEnd::master_channel_frame_indication_sync(&mut user, &transfer_frame, true, master_channel_identifier(1), false));
        expect(block_on(TestReceivingEnd::master_channel_frame_indication_async(&mut user, &transfer_frame, true, master_channel_identifier(1), true)));

        assert_eq!(user.master_channel_frame_count, 2);
        assert_eq!(user.frame_loss_flags[..2], [Some(false), Some(true)]);
    }

    #[test]
    fn rejects_invalid_master_channel_frames() {
        let transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let mut user = RecordingUser::default();

        assert!(matches!(TestReceivingEnd::master_channel_frame_indication_sync(&mut user, &transfer_frame[..4], true, master_channel_identifier(1), false), Err(ReceivingEndError::TmTransferFrameError(_))));
        assert!(matches!(block_on(TestReceivingEnd::master_channel_frame_indication_async(&mut user, &transfer_frame[..4], true, master_channel_identifier(1), false)), Err(ReceivingEndError::TmTransferFrameError(_))));
        assert_eq!(user.master_channel_frame_count, 0);
    }
}
