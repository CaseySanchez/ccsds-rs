pub use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitHeaderError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitType;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
pub struct ProtocolDataUnitHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> ProtocolDataUnitHeader<'a> {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProtocolDataUnitHeaderError> {
        if buffer.len() < PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH || buffer.len() > PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH {
            return Err(ProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn validate(&self) -> Result<(), ProtocolDataUnitHeaderError> {
        if self.version() != VERSION {
            return Err(ProtocolDataUnitHeaderError::InvalidVersion);
        }

        if self.header_length() != self.buffer.len() {
            return Err(ProtocolDataUnitHeaderError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn version(&self) -> u8 {
        let mut version = 0u8;

        version |= (self.buffer[0] & 0b1110_0000) >> 5;

        version
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn protocol_data_unit_type(&self) -> ProtocolDataUnitType {
        let mut protocol_data_unit_type = 0u8;

        protocol_data_unit_type |= (self.buffer[0] & 0b0001_0000) >> 4;

        match ProtocolDataUnitType::try_from(protocol_data_unit_type) {
            Ok(protocol_data_unit_type) => protocol_data_unit_type,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn direction(&self) -> Direction {
        let mut direction = 0u8;

        direction |= (self.buffer[0] & 0b0000_1000) >> 3;

        match Direction::try_from(direction) {
            Ok(direction) => direction,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn transmission_mode(&self) -> TransmissionMode {
        let mut transmission_mode = 0u8;

        transmission_mode |= (self.buffer[0] & 0b0000_0100) >> 2;

        match TransmissionMode::try_from(transmission_mode) {
            Ok(transmission_mode) => transmission_mode,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn cyclic_redundancy_check_flag(&self) -> CyclicRedundancyCheckFlag {
        let mut cyclic_redundancy_check_flag = 0u8;

        cyclic_redundancy_check_flag |= (self.buffer[0] & 0b0000_0010) >> 1;

        match CyclicRedundancyCheckFlag::try_from(cyclic_redundancy_check_flag) {
            Ok(cyclic_redundancy_check_flag) => cyclic_redundancy_check_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn large_file_flag(&self) -> LargeFileFlag {
        let mut large_file_flag = 0u8;

        large_file_flag |= self.buffer[0] & 0b0000_0001;

        match LargeFileFlag::try_from(large_file_flag) {
            Ok(large_file_flag) => large_file_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn protocol_data_unit_data_field_length(&self) -> u16 {
        let mut protocol_data_unit_data_field_length = 0u16;

        protocol_data_unit_data_field_length |= (self.buffer[1] as u16) << 8;
        protocol_data_unit_data_field_length |= self.buffer[2] as u16;

        protocol_data_unit_data_field_length
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn segmentation_control(&self) -> SegmentationControl {
        let mut segmentation_control = 0u8;

        segmentation_control |= (self.buffer[3] & 0b1000_0000) >> 7;

        match SegmentationControl::try_from(segmentation_control) {
            Ok(segmentation_control) => segmentation_control,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn length_of_entity_identifiers(&self) -> u8 {
        let mut length_of_entity_identifiers = 0u8;

        length_of_entity_identifiers |= (self.buffer[3] & 0b0111_0000) >> 4;

        length_of_entity_identifiers + 1
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn segment_metadata_flag(&self) -> SegmentMetadataFlag {
        let mut segment_metadata_flag = 0u8;

        segment_metadata_flag |= (self.buffer[3] & 0b0000_1000) >> 3;

        match SegmentMetadataFlag::try_from(segment_metadata_flag) {
            Ok(segment_metadata_flag) => segment_metadata_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[3] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn header_length(&self) -> usize {
        PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH + 2 * usize::from(self.length_of_entity_identifiers()) + usize::from(self.length_of_transaction_sequence_number())
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn destination_entity_identifier(&self) -> Result<EntityIdentifier<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let destination_entity_identifier_start = transaction_sequence_number_end;
        let destination_entity_identifier_end = destination_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifier::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_destination_entity_identifier(self) -> Result<EntityIdentifier<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let destination_entity_identifier_start = transaction_sequence_number_end;
        let destination_entity_identifier_end = destination_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifier::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitType;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header::ProtocolDataUnitHeader;

    const OCTETS: [u8; 9] = [0x3F, 0x01, 0x02, 0x98, 0x0A, 0x0B, 0x07, 0x0C, 0x0D];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let protocol_data_unit_header = ProtocolDataUnitHeader::new(&buffer).unwrap();

        assert_eq!(protocol_data_unit_header.buffer(), &OCTETS);
        assert_eq!(protocol_data_unit_header.version(), VERSION);
        assert_eq!(protocol_data_unit_header.protocol_data_unit_type(), ProtocolDataUnitType::FileData);
        assert_eq!(protocol_data_unit_header.direction(), Direction::TowardFileSender);
        assert_eq!(protocol_data_unit_header.transmission_mode(), TransmissionMode::Unacknowledged);
        assert_eq!(protocol_data_unit_header.cyclic_redundancy_check_flag(), CyclicRedundancyCheckFlag::Present);
        assert_eq!(protocol_data_unit_header.large_file_flag(), LargeFileFlag::LargeFile);
        assert_eq!(protocol_data_unit_header.protocol_data_unit_data_field_length(), 0x0102);
        assert_eq!(protocol_data_unit_header.segmentation_control(), SegmentationControl::RecordBoundariesPreserved);
        assert_eq!(protocol_data_unit_header.length_of_entity_identifiers(), 2);
        assert_eq!(protocol_data_unit_header.segment_metadata_flag(), SegmentMetadataFlag::Present);
        assert_eq!(protocol_data_unit_header.length_of_transaction_sequence_number(), 1);
        assert_eq!(protocol_data_unit_header.header_length(), 9);
        assert_eq!(protocol_data_unit_header.source_entity_identifier().unwrap().value(), 0x0A0B);
        assert_eq!(protocol_data_unit_header.transaction_sequence_number().unwrap().value(), 7);
        assert_eq!(protocol_data_unit_header.destination_entity_identifier().unwrap().value(), 0x0C0D);
        assert_eq!(protocol_data_unit_header.validate(), Ok(()));
    }

    #[test]
    fn reads_maximum_length() {
        let mut octets = [0xFFu8; 28];

        octets[0] = 0b0010_0000;

        let protocol_data_unit_header = ProtocolDataUnitHeader::new(&octets).unwrap();

        assert_eq!(protocol_data_unit_header.length_of_entity_identifiers(), 8);
        assert_eq!(protocol_data_unit_header.length_of_transaction_sequence_number(), 8);
        assert_eq!(protocol_data_unit_header.destination_entity_identifier().unwrap().value(), u64::MAX);
        assert_eq!(protocol_data_unit_header.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        assert_eq!(ProtocolDataUnitHeader::new(&[0u8; 7]).unwrap().validate(), Err(ProtocolDataUnitHeaderError::InvalidVersion));
        assert_eq!(ProtocolDataUnitHeader::new(&[0b0010_0000, 0, 0, 0, 0, 0, 0, 0]).unwrap().validate(), Err(ProtocolDataUnitHeaderError::LengthMismatch));

        let truncated = [0b0010_0000, 0, 0, 0b0111_0111, 0, 0, 0];
        let protocol_data_unit_header = ProtocolDataUnitHeader::new(&truncated).unwrap();

        assert_eq!(protocol_data_unit_header.source_entity_identifier().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(protocol_data_unit_header.transaction_sequence_number().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(protocol_data_unit_header.destination_entity_identifier().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProtocolDataUnitHeader::new(&[0u8; 0]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(ProtocolDataUnitHeader::new(&[0u8; 6]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(ProtocolDataUnitHeader::new(&[0u8; 29]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = ProtocolDataUnitHeader::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), ProtocolDataUnitHeader::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = ProtocolDataUnitHeader::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), ProtocolDataUnitHeader::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_entity_identifier = ProtocolDataUnitHeader::new(&buffer).unwrap().into_destination_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_entity_identifier.buffer(), ProtocolDataUnitHeader::new(&expected_buffer).unwrap().destination_entity_identifier().unwrap().buffer());
        }
    }
}
