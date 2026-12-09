pub use crate::function::PacketServiceRequest;
pub use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
pub use crate::service::encapsulation_service::EncapsulationServiceProviderError;
pub use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct EncapsulationServiceProvider<'b, 'c, Sender> {
    pub encapsulation_function: EncapsulationFunction<'c>,
    pub sender: Sender,
    pub buffer: &'b mut [u8],
}

impl<'b, 'c, Sender> EncapsulationServiceProvider<'b, 'c, Sender> {
    /// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
    pub fn new(encapsulation_function: EncapsulationFunction<'c>, sender: Sender, buffer: &'b mut [u8]) -> Self {
        Self {
            encapsulation_function,
            sender,
            buffer,
        }
    }
}

impl<'b, 'c, 'r, Sender, SenderError, SpaceDataLinkProtocolChannel> SyncSender<EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>> for EncapsulationServiceProvider<'b, 'c, Sender>
where
    Sender: for<'p> SyncSender<PacketServiceRequest<'p, SpaceDataLinkProtocolChannel>, Error = SenderError>,
{
    type Error = EncapsulationServiceProviderError<SenderError>;

    /// CCSDS 133.1-B-3 - 3.3.2.4 Effect on Receipt
    fn send(&mut self, encapsulation_request: &EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>) -> Result<(), Self::Error> {
        let encapsulation_packet = match self.encapsulation_function.encapsulate(encapsulation_request, &mut *self.buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_function_error) => return Err(EncapsulationServiceProviderError::EncapsulationFunctionError(encapsulation_function_error)),
        };

        let packet_service_request = PacketServiceRequest {
            encapsulation_packet,
            space_data_link_protocol_channel: &encapsulation_request.space_data_link_protocol_channel,
        };

        match self.sender.send(&packet_service_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(EncapsulationServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'b, 'c, 'r, Sender, SenderError, SpaceDataLinkProtocolChannel> AsyncSender<EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>> for EncapsulationServiceProvider<'b, 'c, Sender>
where
    Sender: for<'p> AsyncSender<PacketServiceRequest<'p, SpaceDataLinkProtocolChannel>, Error = SenderError>,
{
    type Error = EncapsulationServiceProviderError<SenderError>;

    /// CCSDS 133.1-B-3 - 3.3.2.4 Effect on Receipt
    async fn send(&mut self, encapsulation_request: &EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>) -> Result<(), Self::Error> {
        let encapsulation_packet = match self.encapsulation_function.encapsulate(encapsulation_request, &mut *self.buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_function_error) => return Err(EncapsulationServiceProviderError::EncapsulationFunctionError(encapsulation_function_error)),
        };

        let packet_service_request = PacketServiceRequest {
            encapsulation_packet,
            space_data_link_protocol_channel: &encapsulation_request.space_data_link_protocol_channel,
        };

        match self.sender.send(&packet_service_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(EncapsulationServiceProviderError::SenderError(sender_error)),
        }
    }
}
