use core::convert::Infallible;

use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_io_rs::receiver::Receiver;
use ccsds_io_rs::sender::Sender;

use crate::function::AccessServiceDataUnitExtraction;
use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
use crate::function::multiplexer_access_point_octet_stream_extraction_function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunction;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
use crate::function::transfer_frame_address;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_indication::OctetStreamIndication;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;
use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;
use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
use crate::service_data_unit::packet::packet::Packet;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

pub use crate::service::receiving_end::ReceivingEndError;
pub use crate::service::receiving_end::ServiceUser;

type ProviderError<Security, UserError, ReceiverError> = ReceivingEndError<<Security as ProcessSecurity>::Error, UserError, ReceiverError>;

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    pub all_frames_reception_function: AllFramesReceptionFunction<'c>,
    pub master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
    pub master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
    pub virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
    pub virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Parameters, Security>],
    pub virtual_channel_packet_extraction_functions: &'p mut [VirtualChannelPacketExtractionFunction<'c, 'b, Length>],
    pub virtual_channel_access_service_data_unit_extractions: &'p mut [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'b>)],
    pub multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
    pub multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
    pub multiplexer_access_point_access_service_data_unit_extraction_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b>],
    pub multiplexer_access_point_octet_stream_extraction_functions: &'p [MultiplexerAccessPointOctetStreamExtractionFunction],
}

impl<'p, 'c, 'b, Parameters, Security, Length> ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 732.1-B-3 - 2.2.5 Restrictions on Services
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        all_frames_reception_function: AllFramesReceptionFunction<'c>,
        master_channel_demultiplexing_function: Option<MasterChannelDemultiplexingFunction<'c, 'b>>,
        master_channel_reception_functions: &'p mut [MasterChannelReceptionFunction<'c>],
        virtual_channel_demultiplexing_functions: &'p mut [VirtualChannelDemultiplexingFunction<'c, 'b>],
        virtual_channel_reception_functions: &'p mut [VirtualChannelReceptionFunction<'c, Parameters, Security>],
        virtual_channel_packet_extraction_functions: &'p mut [VirtualChannelPacketExtractionFunction<'c, 'b, Length>],
        virtual_channel_access_service_data_unit_extractions: &'p mut [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'b>)],
        multiplexer_access_point_demultiplexing_functions: &'p [MultiplexerAccessPointDemultiplexingFunction<'c>],
        multiplexer_access_point_packet_extraction_functions: &'p mut [MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length>],
        multiplexer_access_point_access_service_data_unit_extraction_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'b>],
        multiplexer_access_point_octet_stream_extraction_functions: &'p [MultiplexerAccessPointOctetStreamExtractionFunction],
    ) -> Result<Self, ReceivingEndError> {
        for virtual_channel_demultiplexing_function in virtual_channel_demultiplexing_functions.iter() {
            for virtual_channel_frame_service_access_point in virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points().iter() {
                if virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.matches(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier)) {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        if let Some(master_channel_demultiplexing_function) = &master_channel_demultiplexing_function {
            let master_channel_frame_service_access_points = master_channel_demultiplexing_function.master_channel_frame_service_access_points();

            if !master_channel_frame_service_access_points.is_empty() && virtual_channel_reception_functions.iter().any(|virtual_channel_reception_function| virtual_channel_reception_function.frame_acceptance_and_reporting_mechanism.is_some()) {
                return Err(ReceivingEndError::ViolatedServiceRestriction);
            }

            for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
                let master_channel_identifier = master_channel_frame_service_access_point.master_channel_identifier;
                let master_channel_reception = master_channel_reception_functions.iter().any(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier));
                let virtual_channel_demultiplexing = virtual_channel_demultiplexing_functions.iter().any(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier));

                if master_channel_reception || virtual_channel_demultiplexing {
                    return Err(ReceivingEndError::ViolatedServiceRestriction);
                }
            }
        }

        Ok(Self {
            all_frames_reception_function,
            master_channel_demultiplexing_function,
            master_channel_reception_functions,
            virtual_channel_demultiplexing_functions,
            virtual_channel_reception_functions,
            virtual_channel_packet_extraction_functions,
            virtual_channel_access_service_data_unit_extractions,
            multiplexer_access_point_demultiplexing_functions,
            multiplexer_access_point_packet_extraction_functions,
            multiplexer_access_point_access_service_data_unit_extraction_functions,
            multiplexer_access_point_octet_stream_extraction_functions,
        })
    }

    /// CCSDS 732.1-B-3 - 3.10.2.3 Frame Loss Flag
    pub fn frame_loss_signal(&mut self) {
        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            master_channel_demultiplexing_function.frame_loss_signal();
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.3 FARM Procedure
    pub fn report(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Option<CommunicationsLinkControlWordReport> {
        match self.virtual_channel_reception_functions.iter().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function.report(),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.3 FARM Procedure
    pub fn buffer_release_signal(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) {
        if let Some(virtual_channel_reception_function) = self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            virtual_channel_reception_function.buffer_release_signal();
        }
    }

    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive<User, UserError>(&mut self, data: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: ServiceUser<UserError>,
    {
        let all_frames_reception_function = self.all_frames_reception_function;
        let mut result = Ok(());

        for transfer_frame in all_frames_reception_function.receive(data) {
            let transfer_frame = match transfer_frame {
                Ok(transfer_frame) => transfer_frame,
                Err(_) => continue,
            };

            if let Err(receiving_end_error) = self.transfer_frame(transfer_frame, user).await
                && result.is_ok()
            {
                result = Err(receiving_end_error);
            }
        }

        result
    }

    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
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

    /// CCSDS 732.1-B-3 - 4.3.1 Overview
    async fn transfer_frame<User, UserError>(&mut self, transfer_frame: &mut [u8], user: &mut User) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: ServiceUser<UserError>,
    {
        let physical_channel = self.all_frames_reception_function.physical_channel();

        if let Some(insert_service_data_unit) = self.all_frames_reception_function.insert_service_data_unit(transfer_frame)
            && let Err(receiving_end_error) = Self::insert_indication(user, insert_service_data_unit, physical_channel.physical_channel_name).await
        {
            return Err(receiving_end_error);
        }

        let global_virtual_channel_identifier = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier,
            None => return Err(ReceivingEndError::InvalidReceivedLength),
        };

        let master_channel_identifier = global_virtual_channel_identifier.master_channel_identifier;

        if let Some(master_channel_demultiplexing_function) = &mut self.master_channel_demultiplexing_function {
            match master_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag })) => return Self::master_channel_frame_indication(user, transfer_frame, physical_channel.insert_zone_length(), physical_channel.presence_of_frame_error_control, master_channel_identifier, frame_loss_flag).await,
                Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(_))) => {},
                Ok(None) => return Ok(()),
                Err(master_channel_demultiplexing_function_error) => return Err(ReceivingEndError::MasterChannelDemultiplexingFunctionError(master_channel_demultiplexing_function_error)),
            }
        }

        if let Some(master_channel_reception_function) = self.master_channel_reception_functions.iter_mut().find(|master_channel_reception_function| master_channel_reception_function.matches(&master_channel_identifier)) {
            match master_channel_reception_function.receive(transfer_frame) {
                Ok(Some(master_channel_reception_output)) => {
                    if let Err(receiving_end_error) = Self::master_channel_operational_control_field_indication(user, master_channel_reception_output.operational_control_field_service_data_unit, master_channel_reception_output.global_virtual_channel_identifier, master_channel_reception_output.operational_control_field_service_data_unit_loss_flag).await {
                        return Err(receiving_end_error);
                    }
                },
                Ok(None) => {},
                Err(master_channel_reception_function_error) => return Err(ReceivingEndError::MasterChannelReceptionFunctionError(master_channel_reception_function_error)),
            }
        }

        if let Some(virtual_channel_demultiplexing_function) = self.virtual_channel_demultiplexing_functions.iter_mut().find(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.matches(&master_channel_identifier)) {
            match virtual_channel_demultiplexing_function.demultiplex(transfer_frame) {
                Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag })) => return Self::virtual_channel_frame_indication(user, transfer_frame, physical_channel.insert_zone_length(), physical_channel.presence_of_frame_error_control, global_virtual_channel_identifier, frame_loss_flag).await,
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
            Ok(Some(virtual_channel_reception_output)) => virtual_channel_reception_output,
            Ok(None) => return Ok(()),
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        let transfer_frame_data_field_indication = virtual_channel_reception_output.transfer_frame_data_field_indication;

        match virtual_channel_reception_output.service_access_point {
            crate::function::virtual_channel_reception_function::ServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction => self.multiplexer_access_point_demultiplexing(user, transfer_frame_data_field_indication).await,
            crate::function::virtual_channel_reception_function::ServiceAccessPoint::VirtualChannelPacketExtractionFunction => self.virtual_channel_packet_indication(user, transfer_frame_data_field_indication).await,
            crate::function::virtual_channel_reception_function::ServiceAccessPoint::VirtualChannelAccessServiceUser => self.virtual_channel_access_indication(user, transfer_frame_data_field_indication).await,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.5 MAP Demultiplexing Function
    async fn multiplexer_access_point_demultiplexing<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: ServiceUser<UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        let multiplexer_access_point_demultiplexing_function = match self.multiplexer_access_point_demultiplexing_functions.iter().find(|multiplexer_access_point_demultiplexing_function| multiplexer_access_point_demultiplexing_function.matches(&global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        match multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication) {
            Ok(Some((ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction, transfer_frame_data_field_indication))) => self.multiplexer_access_point_packet_indication(user, transfer_frame_data_field_indication).await,
            Ok(Some((ServiceAccessPoint::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction, transfer_frame_data_field_indication))) => self.multiplexer_access_point_access_indication(user, transfer_frame_data_field_indication).await,
            Ok(Some((ServiceAccessPoint::MultiplexerAccessPointOctetStreamExtractionFunction, transfer_frame_data_field_indication))) => self.octet_stream_indication(user, transfer_frame_data_field_indication).await,
            Ok(None) => Ok(()),
            Err(multiplexer_access_point_demultiplexing_function_error) => Err(ReceivingEndError::MultiplexerAccessPointDemultiplexingFunctionError(multiplexer_access_point_demultiplexing_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.3.3.4 MAPP.indication
    async fn multiplexer_access_point_packet_indication<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>,
    {
        let global_multiplexer_access_point_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_packet_extraction_function = match self.multiplexer_access_point_packet_extraction_functions.iter_mut().find(|multiplexer_access_point_packet_extraction_function| multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_extraction_function) => multiplexer_access_point_packet_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_extraction_iterator = match multiplexer_access_point_packet_extraction_function.extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
            Ok(packet_extraction_iterator) => packet_extraction_iterator,
            Err(multiplexer_access_point_packet_extraction_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
        };

        let mut result = Ok(());

        while let Some(packet_extraction_output) = packet_extraction_iterator.next_packet() {
            let packet_extraction_output = match packet_extraction_output {
                Ok(packet_extraction_output) => packet_extraction_output,
                Err(transfer_frame_data_field_extraction_error) => {
                    first_error(&mut result, ReceivingEndError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error));

                    continue;
                },
            };

            let multiplexer_access_point_packet_indication = MultiplexerAccessPointPacketIndication {
                packet: Packet::new(packet_extraction_output.packet),
                global_multiplexer_access_point_identifier,
                packet_version_number: packet_extraction_output.packet_version_number,
                quality_of_service: Some(transfer_frame_data_field_indication.service_type),
                packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator),
                verification_status_code: transfer_frame_data_field_indication.verification_status_code,
            };

            if let Err(user_error) = user.send(&multiplexer_access_point_packet_indication).await {
                first_error(&mut result, ReceivingEndError::UserError(user_error));
            }
        }

        result
    }

    /// CCSDS 732.1-B-3 - 3.4.3.4 VCP.indication
    async fn virtual_channel_packet_indication<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        let virtual_channel_packet_extraction_function = match self.virtual_channel_packet_extraction_functions.iter_mut().find(|virtual_channel_packet_extraction_function| virtual_channel_packet_extraction_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_extraction_iterator = match virtual_channel_packet_extraction_function.extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
            Ok(packet_extraction_iterator) => packet_extraction_iterator,
            Err(virtual_channel_packet_extraction_function_error) => return Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
        };

        let mut result = Ok(());

        while let Some(packet_extraction_output) = packet_extraction_iterator.next_packet() {
            let packet_extraction_output = match packet_extraction_output {
                Ok(packet_extraction_output) => packet_extraction_output,
                Err(transfer_frame_data_field_extraction_error) => {
                    first_error(&mut result, ReceivingEndError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error));

                    continue;
                },
            };

            let virtual_channel_packet_indication = VirtualChannelPacketIndication {
                packet: Packet::new(packet_extraction_output.packet),
                global_virtual_channel_identifier,
                packet_version_number: packet_extraction_output.packet_version_number,
                service_type: Some(transfer_frame_data_field_indication.service_type),
                packet_quality_indicator: Some(packet_extraction_output.packet_quality_indicator),
                verification_status_code: transfer_frame_data_field_indication.verification_status_code,
            };

            if let Err(user_error) = user.send(&virtual_channel_packet_indication).await {
                first_error(&mut result, ReceivingEndError::UserError(user_error));
            }
        }

        result
    }

    /// CCSDS 732.1-B-3 - 3.5.3.4 MAPA.indication
    async fn multiplexer_access_point_access_indication<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>,
    {
        let global_multiplexer_access_point_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_access_service_data_unit_extraction_function = match self.multiplexer_access_point_access_service_data_unit_extraction_functions.iter_mut().find(|multiplexer_access_point_access_service_data_unit_extraction_function| multiplexer_access_point_access_service_data_unit_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_access_service_data_unit_extraction_function) => multiplexer_access_point_access_service_data_unit_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let multiplexer_access_point_access_service_data_unit = match multiplexer_access_point_access_service_data_unit_extraction_function.extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
            Ok(Some(multiplexer_access_point_access_service_data_unit)) => multiplexer_access_point_access_service_data_unit,
            Ok(None) => return Ok(()),
            Err(multiplexer_access_point_access_service_data_unit_extraction_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError(multiplexer_access_point_access_service_data_unit_extraction_function_error)),
        };

        let multiplexer_access_point_access_indication = MultiplexerAccessPointAccessIndication {
            multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit::new(multiplexer_access_point_access_service_data_unit),
            global_multiplexer_access_point_identifier,
            quality_of_service: Some(transfer_frame_data_field_indication.service_type),
            multiplexer_access_point_access_service_data_unit_loss_flag: Some(transfer_frame_data_field_indication.loss_flag),
            verification_status_code: transfer_frame_data_field_indication.verification_status_code,
        };

        match user.send(&multiplexer_access_point_access_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.6.4.4 VCA.indication
    async fn virtual_channel_access_indication<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        let access_service_data_unit_extraction = match self.virtual_channel_access_service_data_unit_extractions.iter_mut().find(|(extraction_global_virtual_channel_identifier, _)| *extraction_global_virtual_channel_identifier == global_virtual_channel_identifier) {
            Some((_, access_service_data_unit_extraction)) => access_service_data_unit_extraction,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let virtual_channel_access_service_data_unit = match access_service_data_unit_extraction.extract(transfer_frame_data_field_indication.transfer_frame_data_field, transfer_frame_data_field_indication.loss_flag) {
            Ok(Some(virtual_channel_access_service_data_unit)) => virtual_channel_access_service_data_unit,
            Ok(None) => return Ok(()),
            Err(transfer_frame_data_field_extraction_error) => return Err(ReceivingEndError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        };

        let virtual_channel_access_indication = VirtualChannelAccessIndication {
            virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(virtual_channel_access_service_data_unit),
            global_virtual_channel_identifier,
            service_type: Some(transfer_frame_data_field_indication.service_type),
            verification_status_code: transfer_frame_data_field_indication.verification_status_code,
        };

        match user.send(&virtual_channel_access_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.7.3.3 OCTET_STREAM.indication
    async fn octet_stream_indication<User, UserError>(&mut self, user: &mut User, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'_>) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<OctetStreamIndication<'x>, Error = UserError>,
    {
        let global_multiplexer_access_point_identifier = transfer_frame_data_field_indication.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_octet_stream_extraction_function = match self.multiplexer_access_point_octet_stream_extraction_functions.iter().find(|multiplexer_access_point_octet_stream_extraction_function| multiplexer_access_point_octet_stream_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_octet_stream_extraction_function) => multiplexer_access_point_octet_stream_extraction_function,
            None => return Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        };

        let octet_stream_data = match multiplexer_access_point_octet_stream_extraction_function.extract(transfer_frame_data_field_indication.transfer_frame_data_field) {
            Ok(octet_stream_data) => octet_stream_data,
            Err(multiplexer_access_point_octet_stream_extraction_function_error) => return Err(ReceivingEndError::MultiplexerAccessPointOctetStreamExtractionFunctionError(multiplexer_access_point_octet_stream_extraction_function_error)),
        };

        let octet_stream_indication = OctetStreamIndication {
            octet_stream_data: OctetStreamData::new(octet_stream_data),
            global_multiplexer_access_point_identifier,
            octet_stream_data_loss_flag: Some(transfer_frame_data_field_indication.loss_flag),
            verification_status_code: transfer_frame_data_field_indication.verification_status_code,
        };

        match user.send(&octet_stream_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.8.3.3 USLP_MC_OCF.indication
    async fn master_channel_operational_control_field_indication<User, UserError>(user: &mut User, operational_control_field_service_data_unit: &[u8], global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, operational_control_field_service_data_unit_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>,
    {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(ReceivingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match user.send(&MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag: Some(operational_control_field_service_data_unit_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.9.3.3 VCF.indication
    async fn virtual_channel_frame_indication<User, UserError>(user: &mut User, transfer_frame: &[u8], insert_zone_length: Option<usize>, presence_of_frame_error_control: bool, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match UslpTransferFrame::new(transfer_frame, insert_zone_length, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(uslp_transfer_frame_error) => return Err(ReceivingEndError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        match user.send(&VirtualChannelFrameIndication { frame, global_virtual_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.10.3.3 MCF.indication
    async fn master_channel_frame_indication<User, UserError>(user: &mut User, transfer_frame: &[u8], insert_zone_length: Option<usize>, presence_of_frame_error_control: bool, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>,
    {
        let frame = match UslpTransferFrame::new(transfer_frame, insert_zone_length, presence_of_frame_error_control) {
            Ok(frame) => frame,
            Err(uslp_transfer_frame_error) => return Err(ReceivingEndError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        match user.send(&MasterChannelFrameIndication { frame, master_channel_identifier, frame_loss_flag: Some(frame_loss_flag) }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.11.3.3 INSERT.indication
    async fn insert_indication<User, UserError>(user: &mut User, insert_service_data_unit: &[u8], physical_channel_name: &str) -> Result<(), ProviderError<Security, UserError, Infallible>>
    where
        User: for<'x> Sender<InsertIndication<'x>, Error = UserError>,
    {
        let insert_service_data_unit = match InsertServiceDataUnit::new(insert_service_data_unit) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(insert_service_data_unit_error) => return Err(ReceivingEndError::InsertServiceDataUnitError(insert_service_data_unit_error)),
        };

        match user.send(&InsertIndication { insert_service_data_unit, physical_channel_name, insert_service_data_unit_loss_flag: None }).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }
}

impl<ProcessSecurityError, UserError> ReceivingEndError<ProcessSecurityError, UserError, Infallible> {
    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    fn with_receiver_error<ReceiverError>(self) -> ReceivingEndError<ProcessSecurityError, UserError, ReceiverError> {
        match self {
            ReceivingEndError::UnmanagedServiceAccessPoint => ReceivingEndError::UnmanagedServiceAccessPoint,
            ReceivingEndError::InvalidReceivedLength => ReceivingEndError::InvalidReceivedLength,
            ReceivingEndError::ViolatedServiceRestriction => ReceivingEndError::ViolatedServiceRestriction,
            ReceivingEndError::UslpTransferFrameError(error) => ReceivingEndError::UslpTransferFrameError(error),
            ReceivingEndError::MasterChannelDemultiplexingFunctionError(error) => ReceivingEndError::MasterChannelDemultiplexingFunctionError(error),
            ReceivingEndError::MasterChannelReceptionFunctionError(error) => ReceivingEndError::MasterChannelReceptionFunctionError(error),
            ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error) => ReceivingEndError::VirtualChannelDemultiplexingFunctionError(error),
            ReceivingEndError::VirtualChannelReceptionFunctionError(error) => ReceivingEndError::VirtualChannelReceptionFunctionError(error),
            ReceivingEndError::VirtualChannelPacketExtractionFunctionError(error) => ReceivingEndError::VirtualChannelPacketExtractionFunctionError(error),
            ReceivingEndError::MultiplexerAccessPointDemultiplexingFunctionError(error) => ReceivingEndError::MultiplexerAccessPointDemultiplexingFunctionError(error),
            ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(error) => ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(error),
            ReceivingEndError::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError(error) => ReceivingEndError::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError(error),
            ReceivingEndError::MultiplexerAccessPointOctetStreamExtractionFunctionError(error) => ReceivingEndError::MultiplexerAccessPointOctetStreamExtractionFunctionError(error),
            ReceivingEndError::TransferFrameDataFieldExtractionError(error) => ReceivingEndError::TransferFrameDataFieldExtractionError(error),
            ReceivingEndError::OperationalControlFieldServiceDataUnitError(error) => ReceivingEndError::OperationalControlFieldServiceDataUnitError(error),
            ReceivingEndError::InsertServiceDataUnitError(error) => ReceivingEndError::InsertServiceDataUnitError(error),
            ReceivingEndError::ReceiverError(infallible) => match infallible {},
            ReceivingEndError::UserError(error) => ReceivingEndError::UserError(error),
        }
    }
}

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
fn first_error<Error>(result: &mut Result<(), Error>, error: Error) {
    if result.is_ok() {
        *result = Err(error);
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::receiver::Receiver;
    use ccsds_io_rs::sender::Sender;

    use crate::function::AccessServiceDataUnitExtraction;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::test::frame_acceptance_and_reporting_mechanism;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::OTHER_SPACECRAFT_IDENTIFIER;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::master_channels;
    use crate::service::test::virtual_channels;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::block_on;
    use crate::function::test::space_packet;
    use crate::service::ServiceType;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::test::FailingUser;
    use crate::service::test::Indication;
    use crate::service::test::Recorder;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::packet::packet::Packet;

    struct TestReceiver<'a> {
        data: &'a [u8],
        received_length: Option<usize>,
    }

    impl Receiver for TestReceiver<'_> {
        type Error = ();

        async fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            let received_length = match self.received_length {
                Some(received_length) => received_length,
                None => return Err(()),
            };

            let data_start = 0usize;
            let data_end = self.data.len();

            buffer[data_start..data_end].copy_from_slice(self.data);

            Ok(received_length)
        }
    }

    #[test]
    fn receives_from_lower_layer() {
        loopback_fixture!(sending_end, receiving_end);

        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: Packet::new(&packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(block_on(sending_end.send(&virtual_channel_packet_request)), Ok(()));

        let received = sending_end.channel_coding.received();
        let mut buffer = [0u8; 64];
        let mut recorder = Recorder::new();
        let mut receiver = TestReceiver { data: received, received_length: Some(received.len()) };

        assert_eq!(block_on(receiving_end.receive_from(&mut receiver, &mut buffer, &mut recorder)), Ok(()));
        assert_eq!(recorder.find(Indication::VirtualChannelPacket).next().map(|record| (record.virtual_channel_identifier, record.data() == packet)), Some((Some(2), true)));

        receiver.received_length = Some(buffer.len() + 1);

        assert_eq!(block_on(receiving_end.receive_from(&mut receiver, &mut buffer, &mut recorder)), Err(ReceivingEndError::InvalidReceivedLength));

        receiver.received_length = None;

        assert_eq!(block_on(receiving_end.receive_from(&mut receiver, &mut buffer, &mut recorder)), Err(ReceivingEndError::ReceiverError(())));
    }

    #[test]
    fn delivers_user_errors() {
        loopback_fixture!(sending_end, receiving_end);

        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: Packet::new(&packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(block_on(sending_end.send(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(block_on(receiving_end.receive(sending_end.channel_coding.received(), &mut FailingUser)), Err(ReceivingEndError::UserError(())));
    }

    #[test]
    fn reports_frame_acceptance_and_reporting_mechanism() {
        loopback_fixture!(sending_end, receiving_end);

        let mut recorder = Recorder::new();
        let mut corrupted = [0u8; 12];

        receiving_end.frame_loss_signal();
        receiving_end.buffer_release_signal(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3));

        assert!(receiving_end.report(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)).is_some());
        assert_eq!(receiving_end.report(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)), None);
        assert_eq!(block_on(receiving_end.receive(&mut corrupted, &mut recorder)), Ok(()));
        assert_eq!(recorder.count, 0);
        assert_eq!(block_on(sending_end.release()), Ok(()));
    }

    fn violates_service_restriction(virtual_channel_identifier: u8, master_channel_frame_service: Option<MasterChannelIdentifier>) -> bool {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, TRANSFER_FRAME_LENGTH, false);
        let master_channels = master_channels();
        let virtual_channels = virtual_channels();
        let master_channel = master_channels[0];
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier))];
        let mut master_channel_frame_service_access_points = master_channel_frame_service.map(MasterChannelFrameServiceAccessPoint::new);
        let mut master_channel_reception_functions = [expect(MasterChannelReceptionFunction::new(physical_channel, master_channel))];
        let mut virtual_channel_demultiplexing_functions = [expect(VirtualChannelDemultiplexingFunction::new(physical_channel, master_channel, &mut virtual_channel_frame_service_access_points))];
        let mut virtual_channel_reception_functions = [expect(VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channels[2], Some(frame_acceptance_and_reporting_mechanism(3)), NoSpaceDataLinkSecurity))];
        let mut virtual_channel_packet_extraction_functions: [VirtualChannelPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut virtual_channel_access_service_data_unit_extractions: [(GlobalVirtualChannelIdentifier, AccessServiceDataUnitExtraction<'_>); 0] = [];
        let mut multiplexer_access_point_packet_extraction_functions: [MultiplexerAccessPointPacketExtractionFunction<'_, '_, SpacePacketAndEncapsulationPacket>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_extraction_functions: [MultiplexerAccessPointAccessServiceDataUnitExtractionFunction<'_>; 0] = [];

        let receiving_end = ReceivingEnd::new(
            expect(AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels)),
            Some(expect(MasterChannelDemultiplexingFunction::new(physical_channel, &master_channels, master_channel_frame_service_access_points.as_mut_slice()))),
            &mut master_channel_reception_functions,
            &mut virtual_channel_demultiplexing_functions,
            &mut virtual_channel_reception_functions,
            &mut virtual_channel_packet_extraction_functions,
            &mut virtual_channel_access_service_data_unit_extractions,
            &[],
            &mut multiplexer_access_point_packet_extraction_functions,
            &mut multiplexer_access_point_access_service_data_unit_extraction_functions,
            &[],
        );

        matches!(receiving_end, Err(ReceivingEndError::ViolatedServiceRestriction))
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        assert!(!violates_service_restriction(0, None));
        assert!(violates_service_restriction(3, None));
        assert!(violates_service_restriction(0, Some(master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER))));
    }
}
