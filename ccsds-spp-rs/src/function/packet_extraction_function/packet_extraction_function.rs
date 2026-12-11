pub use crate::function::packet_extraction_function::PacketExtractionFunctionError;
pub use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM;
use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
use crate::service::octet_string_service::DataLossIndicator;
use crate::service::octet_string_service::SecondaryHeaderIndicator;
use crate::service_data_unit::octet_string::octet_string::OctetString;

/// CCSDS 133.0-B-2 - 4.3.2 Packet Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketExtractionFunction {
    pub application_process_identifier: u16,
    pub generate_data_loss_indicator: bool,
    pub expected_packet_sequence_count: Option<u16>,
}

impl PacketExtractionFunction {
    /// CCSDS 133.0-B-2 - 4.3.2 Packet Extraction Function
    pub fn new(application_process_identifier: u16, generate_data_loss_indicator: bool) -> Result<Self, PacketExtractionFunctionError> {
        if application_process_identifier > APPLICATION_PROCESS_IDENTIFIER_MAXIMUM {
            return Err(PacketExtractionFunctionError::InvalidApplicationProcessIdentifier);
        }

        Ok(Self {
            application_process_identifier,
            generate_data_loss_indicator,
            expected_packet_sequence_count: None,
        })
    }

    /// CCSDS 133.0-B-2 - 4.3.2 Packet Extraction Function
    pub fn extract<'a>(&mut self, space_packet: &SpacePacket<'a>) -> Result<OctetStringIndication<'a>, PacketExtractionFunctionError> {
        let packet_identification = space_packet.packet_primary_header.packet_identification();
        let packet_sequence_control = space_packet.packet_primary_header.packet_sequence_control();

        let octet_string = match OctetString::new(space_packet.packet_data_field.buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => return Err(PacketExtractionFunctionError::OctetStringError(octet_string_error)),
        };

        let secondary_header_indicator = SecondaryHeaderIndicator::from(packet_identification.secondary_header_flag());

        let data_loss_indicator = if self.generate_data_loss_indicator {
            let packet_sequence_count = packet_sequence_control.packet_sequence_count_or_packet_name();

            let data_loss_indicator = match self.expected_packet_sequence_count {
                Some(expected_packet_sequence_count) if expected_packet_sequence_count != packet_sequence_count => DataLossIndicator::DataLost,
                Some(_) => DataLossIndicator::NoDataLost,
                None => DataLossIndicator::NoDataLost,
            };

            self.expected_packet_sequence_count = Some((packet_sequence_count + 1) & PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM);

            Some(data_loss_indicator)
        } else {
            None
        };

        match OctetStringIndication::new(octet_string, packet_identification.application_process_identifier(), secondary_header_indicator, data_loss_indicator) {
            Ok(octet_string_indication) => Ok(octet_string_indication),
            Err(octet_string_service_error) => Err(PacketExtractionFunctionError::OctetStringServiceError(octet_string_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_extraction_function::PacketExtractionFunctionError;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;

    fn space_packet(buffer: &[u8]) -> SpacePacket<'_> {
        match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    fn packet_extraction_function(generate_data_loss_indicator: bool) -> PacketExtractionFunction {
        match PacketExtractionFunction::new(0x124, generate_data_loss_indicator) {
            Ok(packet_extraction_function) => packet_extraction_function,
            Err(packet_extraction_error) => panic!("invalid packet extraction: {:?}", packet_extraction_error),
        }
    }

    fn data_loss_indicator(packet_extraction_function: &mut PacketExtractionFunction, buffer: &[u8]) -> Option<DataLossIndicator> {
        match packet_extraction_function.extract(&space_packet(buffer)) {
            Ok(octet_string_indication) => octet_string_indication.data_loss_indicator,
            Err(packet_extraction_error) => panic!("packet extraction failed: {:?}", packet_extraction_error),
        }
    }

    #[test]
    fn extracts_octet_string_by_removing_packet_primary_header() {
        let mut packet_extraction_function = packet_extraction_function(false);
        let buffer = [0x09, 0x24, 0xC0, 0x00, 0x00, 0x02, 0x11, 0x22, 0xAA];

        match packet_extraction_function.extract(&space_packet(&buffer)) {
            Ok(octet_string_indication) => {
                assert_eq!(octet_string_indication.octet_string.buffer, &[0x11, 0x22, 0xAA]);
                assert_eq!(octet_string_indication.application_process_identifier, 0x124);
                assert_eq!(octet_string_indication.secondary_header_indicator, SecondaryHeaderIndicator::Present);
                assert_eq!(octet_string_indication.data_loss_indicator, None);
            },
            Err(packet_extraction_error) => panic!("packet extraction failed: {:?}", packet_extraction_error),
        }
    }

    #[test]
    fn generates_data_loss_indicator_from_packet_sequence_count_discontinuity() {
        let mut packet_extraction_function = packet_extraction_function(true);

        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::NoDataLost));
        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xC0, 0x01, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::NoDataLost));
        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xC0, 0x03, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::DataLost));
        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xC0, 0x04, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::NoDataLost));
    }

    #[test]
    fn rejects_invalid_application_process_identifier() {
        assert_eq!(PacketExtractionFunction::new(0x800, true).err(), Some(PacketExtractionFunctionError::InvalidApplicationProcessIdentifier));
    }

    #[test]
    fn treats_packet_sequence_count_as_continuous_modulo_16384() {
        let mut packet_extraction_function = packet_extraction_function(true);

        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xFF, 0xFF, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::NoDataLost));
        assert_eq!(data_loss_indicator(&mut packet_extraction_function, &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE]), Some(DataLossIndicator::NoDataLost));
    }
}
