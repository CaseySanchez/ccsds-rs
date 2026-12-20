use ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters;

use crate::function::FrameDataUnitIndication;
use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use crate::function::all_frames_reception_function::all_frames_reception_function::ReceivedTransferFrames;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint as MultiplexerAccessPointServiceAccessPoint;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::ExtractedPacket;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPackets;
use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::ServiceDataUnitLocation;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPackets;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::ServiceAccessPoint as VirtualChannelServiceAccessPoint;
use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

pub use crate::service::receiving_end::Indication;
pub use crate::service::receiving_end::ReceivingEndError;

type ProviderError<Security> = ReceivingEndError<<Security as ProcessSecurity>::Error>;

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
    pub fn buffer_release_signal(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security>> {
        match self.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => {
                virtual_channel_reception_function.buffer_release_signal();

                Ok(())
            },
            None => Err(ReceivingEndError::UnmanagedServiceAccessPoint),
        }
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn communications_link_control_word(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, status_field: u8, no_radio_frequency_available_flag: bool, no_bit_lock_flag: bool, communications_link_control_word: &mut [u8]) -> Result<(), ProviderError<Security>> {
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
    fn virtual_channel_access_indication<'a>(frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> VirtualChannelAccessIndication<&'a [u8]> {
        VirtualChannelAccessIndication {
            virtual_channel_access_service_data_unit: frame_data_unit_indication.user_data,
            global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
            service_type: Some(frame_data_unit_indication.service_type),
            verification_status_code: None,
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn receive<'e>(&'e mut self, data: &'e mut [u8]) -> ReceivingEndIndications<'e, 'p, 'c, 'b, FarmParameters, Security, Length> {
        let transfer_frames = self.all_frames_reception_function.receive(data);

        ReceivingEndIndications { receiving_end: self, transfer_frames, packets: None }
    }
}

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
enum PendingPackets<'e> {
    MultiplexerAccessPointPackets { index: usize, multiplexer_access_point_packets: MultiplexerAccessPointPackets<'e> },
    VirtualChannelPackets { index: usize, virtual_channel_packets: VirtualChannelPackets<'e> },
}

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
enum ReceivedServiceDataUnit<'e> {
    Indication(Indication<'e>),
    MultiplexerAccessPointPacket { index: usize, extracted_packet: ExtractedPacket<'e> },
    MultiplexerAccessPointServiceDataUnit { index: usize, service_data_unit_location: ServiceDataUnitLocation<'e>, frame_data_unit_indication: FrameDataUnitIndication<'e> },
}

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
pub struct ReceivingEndIndications<'e, 'p, 'c, 'b, FarmParameters, Security, Length>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
{
    receiving_end: &'e mut ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length>,
    transfer_frames: ReceivedTransferFrames<'c, 'e>,
    packets: Option<PendingPackets<'e>>,
}

impl<'e, 'p, 'c, 'b, FarmParameters, Security, Length> ReceivingEndIndications<'e, 'p, 'c, 'b, FarmParameters, Security, Length>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
    Security: ProcessSecurity,
    Length: PacketLengthField,
{
    /// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
    pub fn poll(&mut self) -> Result<Option<Indication<'_>>, ProviderError<Security>> {
        let received_service_data_unit = loop {
            if let Some(received_service_data_unit) = self.next_packet() {
                break received_service_data_unit;
            }

            let transfer_frame = match self.transfer_frames.next() {
                Some(Ok(transfer_frame)) => transfer_frame,
                Some(Err(_)) => continue,
                None => return Ok(None),
            };

            match self.transfer_frame(transfer_frame) {
                Ok(Some(received_service_data_unit)) => break received_service_data_unit,
                Ok(None) => {},
                Err(receiving_end_error) => return Err(receiving_end_error),
            }
        };

        match received_service_data_unit {
            ReceivedServiceDataUnit::Indication(indication) => Ok(Some(indication)),
            ReceivedServiceDataUnit::MultiplexerAccessPointPacket { index, extracted_packet } => Ok(Some(Indication::MultiplexerAccessPointPacketIndication(self.receiving_end.multiplexer_access_point_packet_extraction_functions[index].indication(extracted_packet)))),
            ReceivedServiceDataUnit::MultiplexerAccessPointServiceDataUnit { index, service_data_unit_location, frame_data_unit_indication } => Ok(Some(Indication::MultiplexerAccessPointAccessIndication(self.receiving_end.multiplexer_access_point_reception_functions[index].indication(service_data_unit_location, &frame_data_unit_indication)))),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    fn next_packet(&mut self) -> Option<ReceivedServiceDataUnit<'e>> {
        let received_service_data_unit = match &mut self.packets {
            Some(PendingPackets::MultiplexerAccessPointPackets { index, multiplexer_access_point_packets }) => self.receiving_end.multiplexer_access_point_packet_extraction_functions[*index].next_packet(multiplexer_access_point_packets).map(|extracted_packet| ReceivedServiceDataUnit::MultiplexerAccessPointPacket { index: *index, extracted_packet }),
            Some(PendingPackets::VirtualChannelPackets { index, virtual_channel_packets }) => self.receiving_end.virtual_channel_packet_extraction_functions[*index].poll(virtual_channel_packets).map(|virtual_channel_packet_indication| ReceivedServiceDataUnit::Indication(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))),
            None => None,
        };

        if received_service_data_unit.is_none() {
            self.packets = None;
        }

        received_service_data_unit
    }

    /// CCSDS 232.0-B-4 - 4.4.8 Master Channel Demultiplexing Function
    fn transfer_frame(&mut self, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let (master_channel_demultiplexing_route, virtual_channel_demultiplexing_route) = {
            let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.receiving_end.all_frames_reception_function.presence_of_frame_error_control()) {
                Ok(tc_transfer_frame) => tc_transfer_frame,
                Err(_) => return Ok(None),
            };

            (self.receiving_end.master_channel_demultiplexing_function.demultiplex(&tc_transfer_frame), self.receiving_end.virtual_channel_demultiplexing_functions.iter().find_map(|virtual_channel_demultiplexing_function| virtual_channel_demultiplexing_function.demultiplex(&tc_transfer_frame)))
        };

        match (master_channel_demultiplexing_route, virtual_channel_demultiplexing_route) {
            (MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier), _) => Ok(Some(ReceivedServiceDataUnit::Indication(Indication::MasterChannelFrameIndication(MasterChannelFrameIndication { frame: transfer_frame, master_channel_identifier })))),
            (MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_), Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier))) => Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelFrameIndication(VirtualChannelFrameIndication { frame: transfer_frame, global_virtual_channel_identifier })))),
            (MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_), Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier))) => self.virtual_channel_reception(&global_virtual_channel_identifier, transfer_frame),
            (MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(_), None) => Ok(None),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
    fn virtual_channel_reception(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, transfer_frame: &'e mut [u8]) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let virtual_channel_reception_function = match self.receiving_end.virtual_channel_reception_functions.iter_mut().find(|virtual_channel_reception_function| virtual_channel_reception_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_reception_function) => virtual_channel_reception_function,
            None => return Ok(None),
        };

        let (service_access_point, frame_data_unit_indication) = match virtual_channel_reception_function.receive(transfer_frame) {
            Ok(Some(frame_data_unit)) => frame_data_unit,
            Ok(None) => return Ok(None),
            Err(virtual_channel_reception_function_error) => return Err(ReceivingEndError::VirtualChannelReceptionFunctionError(virtual_channel_reception_function_error)),
        };

        match service_access_point {
            VirtualChannelServiceAccessPoint::MultiplexerAccessPointDemultiplexingFunction => self.multiplexer_access_point_demultiplexing(frame_data_unit_indication),
            VirtualChannelServiceAccessPoint::VirtualChannelPacketExtractionFunction => {
                let index = match self.receiving_end.virtual_channel_packet_extraction_functions.iter().position(|virtual_channel_packet_extraction_function| virtual_channel_packet_extraction_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
                    Some(index) => index,
                    None => return Ok(None),
                };

                match self.receiving_end.virtual_channel_packet_extraction_functions[index].extract(&frame_data_unit_indication) {
                    Ok(virtual_channel_packets) => {
                        self.packets = Some(PendingPackets::VirtualChannelPackets { index, virtual_channel_packets });

                        Ok(None)
                    },
                    Err(virtual_channel_packet_extraction_function_error) => Err(ReceivingEndError::VirtualChannelPacketExtractionFunctionError(virtual_channel_packet_extraction_function_error)),
                }
            },
            VirtualChannelServiceAccessPoint::VirtualChannelAccessServiceUser => Ok(Some(ReceivedServiceDataUnit::Indication(Indication::VirtualChannelAccessIndication(ReceivingEnd::<'p, 'c, 'b, FarmParameters, Security, Length>::virtual_channel_access_indication(&frame_data_unit_indication))))),
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
    fn multiplexer_access_point_demultiplexing(&mut self, frame_data_unit_indication: FrameDataUnitIndication<'e>) -> Result<Option<ReceivedServiceDataUnit<'e>>, ProviderError<Security>> {
        let multiplexer_access_point_demultiplexing_function = match self.receiving_end.multiplexer_access_point_demultiplexing_functions.iter().find(|multiplexer_access_point_demultiplexing_function| multiplexer_access_point_demultiplexing_function.matches(&frame_data_unit_indication.global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            None => return Ok(None),
        };

        match multiplexer_access_point_demultiplexing_function.demultiplex(&frame_data_unit_indication) {
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction(global_multiplexer_access_point_identifier)) => {
                let index = match self.receiving_end.multiplexer_access_point_packet_extraction_functions.iter().position(|multiplexer_access_point_packet_extraction_function| multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(index) => index,
                    None => return Ok(None),
                };

                match self.receiving_end.multiplexer_access_point_packet_extraction_functions[index].extract(&frame_data_unit_indication) {
                    Ok(multiplexer_access_point_packets) => {
                        self.packets = Some(PendingPackets::MultiplexerAccessPointPackets { index, multiplexer_access_point_packets });

                        Ok(None)
                    },
                    Err(multiplexer_access_point_packet_extraction_function_error) => Err(ReceivingEndError::MultiplexerAccessPointPacketExtractionFunctionError(multiplexer_access_point_packet_extraction_function_error)),
                }
            },
            Some(MultiplexerAccessPointServiceAccessPoint::MultiplexerAccessPointReceptionFunction(global_multiplexer_access_point_identifier)) => {
                let index = match self.receiving_end.multiplexer_access_point_reception_functions.iter().position(|multiplexer_access_point_reception_function| multiplexer_access_point_reception_function.matches(&global_multiplexer_access_point_identifier)) {
                    Some(index) => index,
                    None => return Ok(None),
                };

                match self.receiving_end.multiplexer_access_point_reception_functions[index].reassemble(&frame_data_unit_indication) {
                    Ok(Some(service_data_unit_location)) => Ok(Some(ReceivedServiceDataUnit::MultiplexerAccessPointServiceDataUnit { index, service_data_unit_location, frame_data_unit_indication })),
                    Ok(None) => Ok(None),
                    Err(multiplexer_access_point_reception_function_error) => Err(ReceivingEndError::MultiplexerAccessPointReceptionFunctionError(multiplexer_access_point_reception_function_error)),
                }
            },
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod test {

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWord;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::Recorder;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::receive;
    use crate::service::test::transfer;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

    #[test]
    fn receives_transfer_frames() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2, 3];
        let virtual_channel_access_request: VirtualChannelAccessRequest<_, TestParameters> = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &data, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        assert_eq!(transfer(&mut expect(sending_end.virtual_channel_access_request(&virtual_channel_access_request).map_err(|_| ())), &mut channel_coding, &mut notification_recorder), Ok(()));

        let mut receiving_end_indications = receiving_end.receive(channel_coding.received());

        match receiving_end_indications.poll() {
            Ok(Some(Indication::VirtualChannelAccessIndication(virtual_channel_access_indication))) => assert_eq!(virtual_channel_access_indication.virtual_channel_access_service_data_unit, &data),
            Ok(_) => panic!("missing virtual channel access indication"),
            Err(receiving_end_error) => panic!("{receiving_end_error:?}"),
        }

        assert!(matches!(receiving_end_indications.poll(), Ok(None)));
    }

    #[test]
    fn discards_invalid_transfer_frames() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(_sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut corrupted = crate::function::test::transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 3, true);
        let mut unmanaged = crate::function::test::transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 9, true);
        let corrupted_index = 6usize;
        let mut recorder = Recorder::new();

        corrupted[corrupted_index] ^= 0xFF;

        assert_eq!(receive(&mut receiving_end.receive(&mut corrupted), &mut recorder), Ok(()));
        assert_eq!(receive(&mut receiving_end.receive(&mut unmanaged), &mut recorder), Ok(()));
        assert_eq!(recorder.count, 0);
    }

    #[test]
    fn reports_communications_link_control_words() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(_sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        assert_eq!(receiving_end.communications_link_control_word(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), 0, false, true, &mut buffer), Ok(()));
        assert_eq!(expect(CommunicationsLinkControlWord::new(&buffer)).virtual_channel_identification(), 1);
        assert!(expect(CommunicationsLinkControlWord::new(&buffer)).no_bit_lock_flag());
        assert_eq!(receiving_end.communications_link_control_word(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4), 0, false, false, &mut buffer), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(receiving_end.buffer_release_signal(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)), Ok(()));
        assert_eq!(receiving_end.buffer_release_signal(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4)), Err(ReceivingEndError::UnmanagedServiceAccessPoint));
    }
}
