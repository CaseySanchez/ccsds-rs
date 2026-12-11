use core::convert::Infallible;

use ccsds_io_rs::receiver::Receiver;
use ccsds_io_rs::sender::Sender;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionDataUnit;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;
use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
use crate::service_data_unit::packet::packet::Packet;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

pub use crate::service::receiving_end::ReceivingEndError;
pub use crate::service::receiving_end::ServiceUser;

type ProviderError<Security, UserError, ReceiverError> = ReceivingEndError<<Security as ProcessSecurity>::Error, UserError, ReceiverError>;

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Security, Length> {
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
    pub packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
    pub bitstream_extraction_functions: &'p mut [BitstreamExtractionFunction],
}

impl<'p, 'c, 'b, Security: ProcessSecurity, Length: PacketLengthField> ReceivingEnd<'p, 'c, 'b, Security, Length> {
    /// CCSDS 732.0-B-5 - 2.2.4 Restrictions on Services
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Security>],
        packet_extraction_functions: &'p mut [PacketExtractionFunction<'c, 'b, Length>],
        bitstream_extraction_functions: &'p mut [BitstreamExtractionFunction],
    ) -> Result<Self, ReceivingEndError> {
        let master_channel_frame_service_access_points = match &master_channel_demultiplexing_function {
            Some(master_channel_demultiplexing_function) => master_channel_demultiplexing_function.master_channel_frame_service_access_points(),
            None => &[],
        };

        let virtual_channel_frame_service = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| !virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().is_empty());

        if all_frames_reception_function.physical_channel().presence_of_insert_zone && (!master_channel_frame_service_access_points.is_empty() || virtual_channel_frame_service) {
            return Err(ReceivingEndError::ViolatedServiceRestriction);
        }

        for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
            let master_channel_identifier = master_channel_frame_service_access_point.master_channel_identifier;
            let virtual_channel_demultiplexing = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier));
            let virtual_channel_reception = virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.global_virtual_channel_identifier().master_channel_identifier == master_channel_identifier);

            if virtual_channel_demultiplexing || virtual_channel_reception {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        for virtual_channel_demultiplexing_function in virtual_channel_demultiplexing_functions.iter() {
            for virtual_channel_frame_service_access_point in virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().iter() {
                if virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier)) {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        for packet_extraction_function in packet_extraction_functions.iter() {
            let global_virtual_channel_identifier = packet_extraction_function.global_virtual_channel_identifier();

            if !virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::MultiplexingProtocolDataUnit { .. })) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        for bitstream_extraction_function in bitstream_extraction_functions.iter() {
            let global_virtual_channel_identifier = bitstream_extraction_function.global_virtual_channel_identifier();

            if !virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_reception_function.data_field_content(), DataFieldContent::BitstreamProtocolDataUnit { .. })) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }
        }

        Ok(Self { all_frames_reception_function, master_channel_demultiplexing_function, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions, bitstream_extraction_functions })
    }

    /// CCSDS 732.0-B-5 - 3.8.2.4 Frame Loss Flag
    pub fn frame_loss_signal(&mut self) {
        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            master_channel_demultiplexing_function.frame_loss_signal();
        }

        self.all_frames_reception_function.frame_loss_signal();
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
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

        Ok(GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header))
    }

    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: ServiceUser<UserError>,
    {
        let transfer_frame_length = self.all_frames_reception_function.transfer_frame_length();

        if transfer_frame_length == 0 || !data.len().is_multiple_of(transfer_frame_length) {
            return Err(ReceivingEndError::InvalidReceivedLength);
        }

        let mut result = Ok(());

        for transfer_frame in data.chunks_exact_mut(transfer_frame_length) {
            if let Err(receiving_end_error) = self.transfer_frame(transfer_frame, user).await
                && result.is_ok()
            {
                result = Err(receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_from<LowerLayer, User, UserError>(&mut self, receiver: &mut LowerLayer, buffer: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, LowerLayer::Error>>
    where
        LowerLayer: Receiver,
        User: ServiceUser<UserError>,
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

        match self.receive(data, user).await {
            Ok(()) => Ok(()),
            Err(receiving_end_error) => Err(receiving_end_error.with_receiver_error()),
        }
    }

    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    async fn transfer_frame<User, UserError>(&mut self, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: ServiceUser<UserError>,
    {
        let physical_channel = self.all_frames_reception_function.physical_channel();

        let transfer_frame = match self.all_frames_reception_function.receive(transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(_) => return Ok(()),
        };

        if physical_channel.presence_of_insert_zone {
            let (insert_service_data_unit, insert_service_data_unit_loss_flag) = match self.all_frames_reception_function.insert_service_data_unit(transfer_frame) {
                Ok(insert_service_data_unit) => insert_service_data_unit,
                Err(_) => return Ok(()),
            };

            if let Err(receiving_end_error) = Self::insert_indication(user, insert_service_data_unit, physical_channel.physical_channel_name, insert_service_data_unit_loss_flag).await {
                return Err(receiving_end_error);
            }
        }

        let global_virtual_channel_identifier = match Self::global_virtual_channel_identifier(transfer_frame) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let master_channel_identifier = global_virtual_channel_identifier.master_channel_identifier;

        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Self::master_channel_frame_indication(user, transfer_frame, physical_channel.presence_of_frame_header_error_control, physical_channel.insert_zone_length(), physical_channel.presence_of_frame_error_control, master_channel_identifier, frame_loss_flag).await,
                Ok(Some(MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_))) => {},
                Ok(None) => return Ok(()),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        if let Some(virtual_channel_demultiplexing_function) = self.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => return Self::virtual_channel_frame_indication(user, transfer_frame, physical_channel.presence_of_frame_header_error_control, physical_channel.insert_zone_length(), physical_channel.presence_of_frame_error_control, global_virtual_channel_identifier, frame_loss_flag).await,
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(virtual_channel_demultiplexing_function_error) => return Err(ReceivingEndError::VirtualChannelDemultiplexingFunctionError(virtual_channel_demultiplexing_function_error)),
            }
        }

        let virtual_channel_reception_function = match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Ok(()),
        };

        let virtual_channel_reception_output = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(virtual_channel_reception_output) => virtual_channel_reception_output,
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        if let Some(operational_control_field_service_data_unit) = virtual_channel_reception_output.operational_control_field_service_data_unit
            && let Err(receiving_end_error) = Self::virtual_channel_operational_control_field_indication(user, operational_control_field_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await
        {
            return Err(receiving_end_error);
        }

        match virtual_channel_reception_output.data_unit {
            VirtualChannelReceptionDataUnit::MultiplexingProtocolDataUnit(multiplexing_protocol_data_unit) => self.virtual_channel_packet_indication(user, multiplexing_protocol_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await,
            VirtualChannelReceptionDataUnit::BitstreamProtocolDataUnit(bitstream_protocol_data_unit) => self.bitstream_indication(user, bitstream_protocol_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await,
            VirtualChannelReceptionDataUnit::VirtualChannelAccessServiceDataUnit(virtual_channel_access_service_data_unit) => Self::virtual_channel_access_indication(user, virtual_channel_access_service_data_unit, global_virtual_channel_identifier, virtual_channel_reception_output.loss_flag).await,
            VirtualChannelReceptionDataUnit::IdleData => Ok(()),
        }
    }

    /// CCSDS 732.0-B-5 - 3.3.3.3 VCP.indication
    async fn virtual_channel_packet_indication<User, UserError>(&mut self, user: &mut User, multiplexing_protocol_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>,
    {
        let packet_extraction_function = match self.packet_extraction_functions.iter_mut().find(|packet_extraction_function| packet_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(packet_extraction_function) => packet_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_extraction = match packet_extraction_function.extract(multiplexing_protocol_data_unit, loss_flag) {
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

    /// CCSDS 732.0-B-5 - 3.4.3.3 BITSTREAM.indication
    async fn bitstream_indication<User, UserError>(&mut self, user: &mut User, bitstream_protocol_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<BitstreamIndication<'x>, Error = UserError>,
    {
        let bitstream_extraction_function = match self.bitstream_extraction_functions.iter_mut().find(|bitstream_extraction_function| bitstream_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(bitstream_extraction_function) => bitstream_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let bitstream_extraction_output = match bitstream_extraction_function.extract(bitstream_protocol_data_unit, loss_flag) {
            Ok(Some(bitstream_extraction_output)) => bitstream_extraction_output,
            Ok(None) => return Ok(()),
            Err(bitstream_extraction_function_error) => return Err(ReceivingEndError::BitstreamExtractionFunctionError(bitstream_extraction_function_error)),
        };

        let bitstream_data = match BitstreamData::new(bitstream_extraction_output.bitstream_data, bitstream_extraction_output.number_of_bits) {
            Ok(bitstream_data) => bitstream_data,
            Err(bitstream_data_error) => return Err(ReceivingEndError::BitstreamDataError(bitstream_data_error)),
        };

        match user.send(&BitstreamIndication { bitstream_data, global_virtual_channel_identifier, bitstream_data_loss_flag: Some(bitstream_extraction_output.bitstream_data_loss_flag), verification_status_code: None }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.5.3.3 VCA.indication
    async fn virtual_channel_access_indication<User, UserError>(user: &mut User, virtual_channel_access_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>,
    {
        let virtual_channel_access_service_data_unit = VirtualChannelAccessServiceDataUnit::new(virtual_channel_access_service_data_unit);

        match user.send(&VirtualChannelAccessIndication { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag: Some(loss_flag), verification_status_code: None }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.6.3.3 VC_OCF.indication
    async fn virtual_channel_operational_control_field_indication<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>,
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

    /// CCSDS 732.0-B-5 - 3.7.3.3 VCF.indication
    async fn virtual_channel_frame_indication<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_frame_error_control: bool, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match AosTransferFrame::new(transfer_frame, presence_of_frame_header_error_control, insert_zone_length, false, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(aos_transfer_frame_error) => return Err(ReceivingEndError::AosTransferFrameError(aos_transfer_frame_error)),
        };

        match user.send(&VirtualChannelFrameIndication { frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.8.3.3 MCF.indication
    async fn master_channel_frame_indication<User, UserError>(user: &mut User, transfer_frame: &[u8], presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_frame_error_control: bool, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match AosTransferFrame::new(transfer_frame, presence_of_frame_header_error_control, insert_zone_length, false, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(aos_transfer_frame_error) => return Err(ReceivingEndError::AosTransferFrameError(aos_transfer_frame_error)),
        };

        match user.send(&MasterChannelFrameIndication { frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.9.3.3 INSERT.indication
    async fn insert_indication<User, UserError>(user: &mut User, insert_service_data_unit: &[u8], physical_channel_name: &str, insert_service_data_unit_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<InsertIndication<'x>, Error = UserError>,
    {
        let insert_service_data_unit = match InsertServiceDataUnit::new(insert_service_data_unit) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(insert_service_data_unit_error) => return Err(ReceivingEndError::InsertServiceDataUnitError(insert_service_data_unit_error)),
        };

        match user.send(&InsertIndication { insert_service_data_unit, physical_channel_name, insert_service_data_unit_loss_flag: Some(insert_service_data_unit_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }
}

impl<ProcessSecurityError, UserError> ReceivingEndError<ProcessSecurityError, UserError, Infallible> {
    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    fn with_receiver_error<ReceiverError>(self) -> ReceivingEndError<ProcessSecurityError, UserError, ReceiverError> {
        match self {
            ReceivingEndError::UnmanagedServiceAccessPoint => ReceivingEndError::UnmanagedServiceAccessPoint,
            ReceivingEndError::InvalidReceivedLength => ReceivingEndError::InvalidReceivedLength,
            ReceivingEndError::ViolatedServiceRestriction => ReceivingEndError::ViolatedServiceRestriction,
            ReceivingEndError::TransferFramePrimaryHeaderError(error) => ReceivingEndError::TransferFramePrimaryHeaderError(error),
            ReceivingEndError::AosTransferFrameError(error) => ReceivingEndError::AosTransferFrameError(error),
            ReceivingEndError::MasterChannelDemultiplexingFunctionError(error) => ReceivingEndError::MasterChannelDemultiplexingFunctionError(error),
            ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error) => ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error),
            ReceivingEndError::VirtualChannelReceptionFunctionError(error) => ReceivingEndError::VirtualChannelReceptionFunctionError(error),
            ReceivingEndError::PacketExtractionFunctionError(error) => ReceivingEndError::PacketExtractionFunctionError(error),
            ReceivingEndError::BitstreamExtractionFunctionError(error) => ReceivingEndError::BitstreamExtractionFunctionError(error),
            ReceivingEndError::BitstreamDataError(error) => ReceivingEndError::BitstreamDataError(error),
            ReceivingEndError::OperationalControlFieldServiceDataUnitError(error) => ReceivingEndError::OperationalControlFieldServiceDataUnitError(error),
            ReceivingEndError::InsertServiceDataUnitError(error) => ReceivingEndError::InsertServiceDataUnitError(error),
            ReceivingEndError::ReceiverError(infallible) => match infallible {},
            ReceivingEndError::UserError(error) => ReceivingEndError::UserError(error),
        }
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;

    use ccsds_io_rs::receiver::Receiver;
    use ccsds_io_rs::sender::Sender;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexing_protocol_data_unit;
    use crate::function::managed_parameters::test::packet_transfer;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::RecordingUser;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::block_on;
    use crate::service::test::expect;
    use crate::service::test::frame_service_fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::insert_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::transfer_frame;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;

    struct TestReceiver<'a> {
        data: &'a [u8],
    }

    impl Receiver for TestReceiver<'_> {
        type Error = Infallible;

        async fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            buffer[..self.data.len()].copy_from_slice(self.data);

            Ok(self.data.len())
        }
    }

    fn receiving_end<'c, 'b>(
        physical_channel: PhysicalChannelManagedParameters<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        virtual_channel_demultiplexing_functions: &mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &mut [VirtualChannelReceptionFunction<'c, NoSpaceDataLinkSecurity>],
        packet_extraction_functions: &mut [PacketExtractionFunction<'c, 'b, SpacePacketAndEncapsulationPacket>],
        bitstream_extraction_functions: &mut [BitstreamExtractionFunction],
    ) -> Result<(), ReceivingEndError> {
        let all_frames_reception_function = expect(AllFramesReceptionFunction::new(physical_channel));

        match ReceivingEnd::new(all_frames_reception_function, master_channel_demultiplexing_function, virtual_channel_demultiplexing_functions, virtual_channel_reception_functions, packet_extraction_functions, bitstream_extraction_functions) {
            Ok(_) => Ok(()),
            Err(receiving_end_error) => Err(receiving_end_error),
        }
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let insert_physical_channel = PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, ..physical_channel };
        let virtual_channel_0 = virtual_channel(0, multiplexing_protocol_data_unit(), false, None);
        let virtual_channel_1 = virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None);
        let mut packet_extraction_buffer = [0u8; 64];
        let mut master_channel_frame_service_access_points_1 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_2 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_3 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1))];
        let mut master_channel_frame_service_access_points_4 = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];
        let mut virtual_channel_frame_service_access_points_1 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];
        let mut virtual_channel_frame_service_access_points_2 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 0))];
        let mut virtual_channel_frame_service_access_points_3 = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];
        let mut virtual_channel_demultiplexing_functions_1 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut []))];
        let mut virtual_channel_demultiplexing_functions_2 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_1))];
        let mut virtual_channel_demultiplexing_functions_3 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_2))];
        let mut virtual_channel_demultiplexing_functions_4 = [expect(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points_3))];
        let mut virtual_channel_reception_functions = [
            expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel(1), virtual_channel_0, NoSpaceDataLinkSecurity)),
            expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel(1), virtual_channel_1, NoSpaceDataLinkSecurity)),
        ];
        let mut packet_extraction_functions = [expect(PacketExtractionFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(), SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer))];
        let mut bitstream_extraction_functions = [BitstreamExtractionFunction::new(global_virtual_channel_identifier(1, 0))];

        assert_eq!(receiving_end(insert_physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(insert_physical_channel, &mut master_channel_frame_service_access_points_1))), &mut [], &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(insert_physical_channel, None, &mut virtual_channel_demultiplexing_functions_2, &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_2))), &mut virtual_channel_demultiplexing_functions_1, &mut [], &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_3))), &mut [], &mut virtual_channel_reception_functions, &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut virtual_channel_demultiplexing_functions_3, &mut virtual_channel_reception_functions, &mut [], &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut [], &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, None, &mut [], &mut virtual_channel_reception_functions, &mut [], &mut bitstream_extraction_functions), Err(ReceivingEndError::ViolatedServiceRestriction));
        assert_eq!(receiving_end(physical_channel, Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points_4))), &mut virtual_channel_demultiplexing_functions_4, &mut virtual_channel_reception_functions, &mut [], &mut []), Ok(()));
    }

    #[test]
    fn receives_from_lower_layer() {
        frame_service_fixture!(sending_end, receiving_end);

        expect(block_on(sending_end.send(&VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        expect(block_on(sending_end.release()));

        let mut user = RecordingUser::default();
        let mut buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];
        let length = sending_end.channel_coding.length;

        expect(block_on(receiving_end.receive_from(&mut TestReceiver { data: &sending_end.channel_coding.buffer[..length] }, &mut buffer, &mut user)));

        assert_eq!(user.packet_count, 1);
        assert_eq!(user.packet(0), &LONG_SPACE_PACKET);
        assert!(matches!(block_on(receiving_end.receive_from(&mut TestReceiver { data: &sending_end.channel_coding.buffer[..TRANSFER_FRAME_LENGTH - 1] }, &mut buffer, &mut user)), Err(ReceivingEndError::InvalidReceivedLength)));
    }

    #[test]
    fn discards_transfer_frames() {
        frame_service_fixture!(sending_end, receiving_end);

        let virtual_channel_frame = transfer_frame(1, 1, 0);
        let mut corrupted_transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];

        expect(block_on(sending_end.send(&VirtualChannelFrameRequest { frame: expect(AosTransferFrame::new(&virtual_channel_frame, false, None, false, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        corrupted_transfer_frame.copy_from_slice(&sending_end.channel_coding.buffer[..TRANSFER_FRAME_LENGTH]);
        corrupted_transfer_frame[8] ^= 0x01;

        let mut transfer_frames = [corrupted_transfer_frame, transfer_frame(3, 0, 0), transfer_frame(1, 63, 0), transfer_frame(1, 3, 0)];
        let mut user = RecordingUser::default();

        expect(block_on(receiving_end.receive(transfer_frames.as_flattened_mut(), &mut user)));

        assert_eq!(user.virtual_channel_frame_count, 0);
        assert_eq!(user.master_channel_frame_count, 0);
        assert_eq!(user.packet_count, 0);
    }

    #[test]
    fn signals_frame_loss() {
        insert_fixture!(sending_end, receiving_end);

        expect(block_on(sending_end.send(&InsertRequest { insert_service_data_unit: expect(InsertServiceDataUnit::new(&[0x11, 0x22])), physical_channel_name: "test" })));
        expect(block_on(sending_end.release()));
        expect(block_on(sending_end.release()));

        let mut user = RecordingUser::default();
        let length = sending_end.channel_coding.length;

        receiving_end.frame_loss_signal();

        expect(block_on(receiving_end.receive(&mut sending_end.channel_coding.buffer[..length], &mut user)));

        assert_eq!(user.insert_count, 2);
        assert_eq!(&user.insert_service_data_unit_loss_flags[..2], &[Some(true), Some(false)]);
    }
}
