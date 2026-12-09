pub use crate::function::packet_assembly::packet_assembly::PacketAssembly;
pub use crate::function::packet_transfer::packet_transfer::PacketTransfer;
pub use crate::service::octet_string_service::OctetStringServiceProviderError;
pub use crate::service::octet_string_service::octet_string_request::OctetStringRequest;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 3.4 Octet String Service
pub struct OctetStringServiceProvider<'b, Sender> {
    pub packet_assembly: PacketAssembly,
    pub packet_transfer: PacketTransfer<Sender>,
    pub buffer: &'b mut [u8],
}

impl<'b, Sender> OctetStringServiceProvider<'b, Sender> {
    /// CCSDS 133.0-B-2 - 3.4 Octet String Service
    pub fn new(packet_assembly: PacketAssembly, packet_transfer: PacketTransfer<Sender>, buffer: &'b mut [u8]) -> Self {
        Self {
            packet_assembly,
            packet_transfer,
            buffer,
        }
    }
}

impl<'b, 'r, Sender, SenderError> SyncSender<OctetStringRequest<'r>> for OctetStringServiceProvider<'b, Sender>
where
    Sender: for<'p> SyncSender<SpacePacket<'p>, Error = SenderError>,
{
    type Error = OctetStringServiceProviderError<SenderError>;

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    fn send(&mut self, octet_string_request: &OctetStringRequest<'r>) -> Result<(), Self::Error> {
        let space_packet = match self.packet_assembly.assemble(octet_string_request, &mut *self.buffer) {
            Ok(space_packet) => space_packet,
            Err(packet_assembly_error) => return Err(OctetStringServiceProviderError::PacketAssemblyError(packet_assembly_error)),
        };

        match self.packet_transfer.transfer_sync(&space_packet) {
            Ok(()) => Ok(()),
            Err(packet_transfer_error) => Err(OctetStringServiceProviderError::PacketTransferError(packet_transfer_error)),
        }
    }
}

impl<'b, 'r, Sender, SenderError> AsyncSender<OctetStringRequest<'r>> for OctetStringServiceProvider<'b, Sender>
where
    Sender: for<'p> AsyncSender<SpacePacket<'p>, Error = SenderError>,
{
    type Error = OctetStringServiceProviderError<SenderError>;

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    async fn send(&mut self, octet_string_request: &OctetStringRequest<'r>) -> Result<(), Self::Error> {
        let space_packet = match self.packet_assembly.assemble(octet_string_request, &mut *self.buffer) {
            Ok(space_packet) => space_packet,
            Err(packet_assembly_error) => return Err(OctetStringServiceProviderError::PacketAssemblyError(packet_assembly_error)),
        };

        match self.packet_transfer.transfer_async(&space_packet).await {
            Ok(()) => Ok(()),
            Err(packet_transfer_error) => Err(OctetStringServiceProviderError::PacketTransferError(packet_transfer_error)),
        }
    }
}
