pub use crate::function::ServiceAccessPoint;
pub use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
pub use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
pub use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
pub use crate::service::packet_service::packet_indication::PacketIndication;
pub use crate::service::receiving_end::ReceivingEndError;

use core::convert::Infallible;

use ccsds_io_rs::receiver::Receiver;
use ccsds_io_rs::sender::Sender;

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
enum Delivery<'a> {
    PacketIndication(PacketIndication<'a>),
    OctetStringIndication(OctetStringIndication<'a>),
}

/// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'c> {
    pub packet_reception_function: PacketReceptionFunction<'c>,
    pub packet_extraction_functions: &'c mut [PacketExtractionFunction],
}

impl<'c> ReceivingEnd<'c> {
    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(packet_reception_function: PacketReceptionFunction<'c>, packet_extraction_functions: &'c mut [PacketExtractionFunction]) -> Self {
        Self {
            packet_reception_function,
            packet_extraction_functions,
        }
    }

    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive<'a, User, UserError>(&mut self, buffer: &'a [u8], user: &mut User) -> Result<(), ReceivingEndError<Infallible, UserError>>
    where
        User: Sender<PacketIndication<'a>, Error = UserError> + Sender<OctetStringIndication<'a>, Error = UserError>,
    {
        let delivery = match self.process(buffer) {
            Ok(delivery) => delivery,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        deliver(delivery, user).await
    }

    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_from<'a, LowerLayer, User, UserError>(&mut self, receiver: &mut LowerLayer, buffer: &'a mut [u8], user: &mut User) -> Result<(), ReceivingEndError<LowerLayer::Error, UserError>>
    where
        LowerLayer: Receiver,
        User: Sender<PacketIndication<'a>, Error = UserError> + Sender<OctetStringIndication<'a>, Error = UserError>,
    {
        let space_packet_length = match receiver.receive(buffer).await {
            Ok(space_packet_length) => space_packet_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let buffer = match received(buffer, space_packet_length) {
            Ok(buffer) => buffer,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let delivery = match self.process(buffer) {
            Ok(delivery) => delivery,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        deliver(delivery, user).await
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    fn process<'a, ReceiverError, UserError>(&mut self, buffer: &'a [u8]) -> Result<Delivery<'a>, ReceivingEndError<ReceiverError, UserError>> {
        let (service_access_point, space_packet) = match self.packet_reception_function.receive(buffer) {
            Ok(received) => received,
            Err(packet_reception_function_error) => return Err(ReceivingEndError::PacketReceptionFunctionError(packet_reception_function_error)),
        };

        let application_process_identifier = service_access_point.application_process_identifier();

        match service_access_point {
            ServiceAccessPoint::PacketService { .. } => {
                match PacketIndication::new(space_packet, application_process_identifier, None) {
                    Ok(packet_indication) => Ok(Delivery::PacketIndication(packet_indication)),
                    Err(packet_service_error) => Err(ReceivingEndError::PacketServiceError(packet_service_error)),
                }
            },
            ServiceAccessPoint::OctetStringService { .. } => {
                let packet_extraction_function = match self.packet_extraction_functions.iter_mut().find(|packet_extraction_function| packet_extraction_function.application_process_identifier == application_process_identifier) {
                    Some(packet_extraction_function) => packet_extraction_function,
                    None => return Err(ReceivingEndError::MissingPacketExtractionFunction(application_process_identifier)),
                };

                match packet_extraction_function.extract(&space_packet) {
                    Ok(octet_string_indication) => Ok(Delivery::OctetStringIndication(octet_string_indication)),
                    Err(packet_extraction_function_error) => Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
                }
            },
        }
    }
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
fn received<ReceiverError, UserError>(buffer: &mut [u8], space_packet_length: usize) -> Result<&[u8], ReceivingEndError<ReceiverError, UserError>> {
    if space_packet_length > buffer.len() {
        return Err(ReceivingEndError::InvalidReceivedLength);
    }

    let buffer: &[u8] = buffer;

    let space_packet_start = 0usize;
    let space_packet_end = space_packet_start + space_packet_length;

    Ok(&buffer[space_packet_start..space_packet_end])
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
async fn deliver<'a, ReceiverError, User, UserError>(delivery: Delivery<'a>, user: &mut User) -> Result<(), ReceivingEndError<ReceiverError, UserError>>
where
    User: Sender<PacketIndication<'a>, Error = UserError> + Sender<OctetStringIndication<'a>, Error = UserError>,
{
    let result = match delivery {
        Delivery::PacketIndication(packet_indication) => Sender::<PacketIndication<'a>>::send(user, &packet_indication).await,
        Delivery::OctetStringIndication(octet_string_indication) => Sender::<OctetStringIndication<'a>>::send(user, &octet_string_indication).await,
    };

    match result {
        Ok(()) => Ok(()),
        Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_reception_function::PacketReceptionFunctionError;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::RecordingUser;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::block_on;
    use crate::service::test::packet_extraction_functions;

    #[test]
    fn delivers_packet_indication_to_packet_service_user() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        if let Err(receiving_end_error) = block_on(receiving_end.receive(&buffer, &mut user)) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &buffer);
        assert_eq!(user.application_process_identifier, Some(0x123));
        assert_eq!(user.packet_indications, 1);
    }

    #[test]
    fn delivers_octet_string_indication_through_packet_extraction_function() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let buffer = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        if let Err(receiving_end_error) = block_on(receiving_end.receive(&buffer, &mut user)) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &[0xDE]);
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
        assert_eq!(user.octet_string_indications, 1);
    }

    #[test]
    fn rejects_missing_packet_extraction_function() {
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut []);
        let mut user = RecordingUser::new();
        let buffer = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(block_on(receiving_end.receive(&buffer, &mut user)), Err(ReceivingEndError::MissingPacketExtractionFunction(0x124)));
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let buffer = [0x01, 0x25, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(block_on(receiving_end.receive(&buffer, &mut user)), Err(ReceivingEndError::PacketReceptionFunctionError(PacketReceptionFunctionError::UnmanagedApplicationProcessIdentifier(0x125))));
    }
}
