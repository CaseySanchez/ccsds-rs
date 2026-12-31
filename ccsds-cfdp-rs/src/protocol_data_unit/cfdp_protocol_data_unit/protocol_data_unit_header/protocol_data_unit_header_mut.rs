pub use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitHeaderError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LENGTH_OF_ENTITY_IDENTIFIERS_MAXIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LENGTH_OF_ENTITY_IDENTIFIERS_MINIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitType;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION_MAXIMUM;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number_mut::TransactionSequenceNumberMut;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
pub struct ProtocolDataUnitHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ProtocolDataUnitHeaderMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ProtocolDataUnitHeaderError> {
        if buffer.len() < PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH || buffer.len() > PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH {
            return Err(ProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_version(&mut self, version: u8) -> Result<(), ProtocolDataUnitHeaderError> {
        if version > VERSION_MAXIMUM {
            return Err(ProtocolDataUnitHeaderError::InvalidVersion);
        }

        self.buffer[0] = (self.buffer[0] & 0b0001_1111) | (version << 5);

        Ok(())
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
    pub fn set_protocol_data_unit_type(&mut self, protocol_data_unit_type: ProtocolDataUnitType) {
        self.buffer[0] = (self.buffer[0] & 0b1110_1111) | (u8::from(protocol_data_unit_type) << 4);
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
    pub fn set_direction(&mut self, direction: Direction) {
        self.buffer[0] = (self.buffer[0] & 0b1111_0111) | (u8::from(direction) << 3);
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
    pub fn set_transmission_mode(&mut self, transmission_mode: TransmissionMode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1011) | (u8::from(transmission_mode) << 2);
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
    pub fn set_cyclic_redundancy_check_flag(&mut self, cyclic_redundancy_check_flag: CyclicRedundancyCheckFlag) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1101) | (u8::from(cyclic_redundancy_check_flag) << 1);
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
    pub fn set_large_file_flag(&mut self, large_file_flag: LargeFileFlag) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(large_file_flag);
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn protocol_data_unit_data_field_length(&self) -> u16 {
        let mut protocol_data_unit_data_field_length = 0u16;

        protocol_data_unit_data_field_length |= (self.buffer[1] as u16) << 8;
        protocol_data_unit_data_field_length |= self.buffer[2] as u16;

        protocol_data_unit_data_field_length
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn set_protocol_data_unit_data_field_length(&mut self, protocol_data_unit_data_field_length: u16) {
        self.buffer[1] = (protocol_data_unit_data_field_length >> 8) as u8;
        self.buffer[2] = protocol_data_unit_data_field_length as u8;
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
    pub fn set_segmentation_control(&mut self, segmentation_control: SegmentationControl) {
        self.buffer[3] = (self.buffer[3] & 0b0111_1111) | (u8::from(segmentation_control) << 7);
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn length_of_entity_identifiers(&self) -> u8 {
        let mut length_of_entity_identifiers = 0u8;

        length_of_entity_identifiers |= (self.buffer[3] & 0b0111_0000) >> 4;

        length_of_entity_identifiers + 1
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn set_length_of_entity_identifiers(&mut self, length_of_entity_identifiers: u8) -> Result<(), ProtocolDataUnitHeaderError> {
        if !(LENGTH_OF_ENTITY_IDENTIFIERS_MINIMUM..=LENGTH_OF_ENTITY_IDENTIFIERS_MAXIMUM).contains(&length_of_entity_identifiers) {
            return Err(ProtocolDataUnitHeaderError::InvalidLengthOfEntityIdentifiers);
        }

        self.buffer[3] = (self.buffer[3] & 0b1000_1111) | ((length_of_entity_identifiers - 1) << 4);

        Ok(())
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
    pub fn set_segment_metadata_flag(&mut self, segment_metadata_flag: SegmentMetadataFlag) {
        self.buffer[3] = (self.buffer[3] & 0b1111_0111) | (u8::from(segment_metadata_flag) << 3);
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[3] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn set_length_of_transaction_sequence_number(&mut self, length_of_transaction_sequence_number: u8) -> Result<(), ProtocolDataUnitHeaderError> {
        if !(LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM..=LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM).contains(&length_of_transaction_sequence_number) {
            return Err(ProtocolDataUnitHeaderError::InvalidLengthOfTransactionSequenceNumber);
        }

        self.buffer[3] = (self.buffer[3] & 0b1111_1000) | (length_of_transaction_sequence_number - 1);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn header_length(&self) -> usize {
        PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH + 2 * usize::from(self.length_of_entity_identifiers()) + usize::from(self.length_of_transaction_sequence_number())
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'_>, ProtocolDataUnitHeaderError> {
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
    pub fn source_entity_identifier_mut(&mut self) -> Result<EntityIdentifierMut<'_>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let source_entity_identifier_buffer = match self.buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'_>, ProtocolDataUnitHeaderError> {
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
    pub fn transaction_sequence_number_mut(&mut self) -> Result<TransactionSequenceNumberMut<'_>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn destination_entity_identifier(&self) -> Result<EntityIdentifier<'_>, ProtocolDataUnitHeaderError> {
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
    pub fn destination_entity_identifier_mut(&mut self) -> Result<EntityIdentifierMut<'_>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let destination_entity_identifier_start = transaction_sequence_number_end;
        let destination_entity_identifier_end = destination_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let destination_entity_identifier_buffer = match self.buffer.get_mut(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifierMut::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_source_entity_identifier_mut(self) -> Result<EntityIdentifierMut<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let buffer = self.buffer;

        let source_entity_identifier_buffer = match buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_transaction_sequence_number_mut(self) -> Result<TransactionSequenceNumberMut<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let buffer = self.buffer;

        let transaction_sequence_number_buffer = match buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(ProtocolDataUnitHeaderError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn into_destination_entity_identifier_mut(self) -> Result<EntityIdentifierMut<'a>, ProtocolDataUnitHeaderError> {
        let source_entity_identifier_start = PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifiers());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let destination_entity_identifier_start = transaction_sequence_number_end;
        let destination_entity_identifier_end = destination_entity_identifier_start + usize::from(self.length_of_entity_identifiers());

        let buffer = self.buffer;

        let destination_entity_identifier_buffer = match buffer.get_mut(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProtocolDataUnitHeaderError::InvalidLength),
        };

        match EntityIdentifierMut::new(destination_entity_identifier_buffer) {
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
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header_mut::ProtocolDataUnitHeaderMut;

    const OCTETS: [u8; 9] = [0x3F, 0x01, 0x02, 0x98, 0x0A, 0x0B, 0x07, 0x0C, 0x0D];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let protocol_data_unit_header = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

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

        let protocol_data_unit_header = ProtocolDataUnitHeaderMut::new(&mut octets).unwrap();

        assert_eq!(protocol_data_unit_header.length_of_entity_identifiers(), 8);
        assert_eq!(protocol_data_unit_header.length_of_transaction_sequence_number(), 8);
        assert_eq!(protocol_data_unit_header.destination_entity_identifier().unwrap().value(), u64::MAX);
        assert_eq!(protocol_data_unit_header.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        assert_eq!(ProtocolDataUnitHeaderMut::new(&mut [0u8; 7]).unwrap().validate(), Err(ProtocolDataUnitHeaderError::InvalidVersion));
        assert_eq!(ProtocolDataUnitHeaderMut::new(&mut [0b0010_0000, 0, 0, 0, 0, 0, 0, 0]).unwrap().validate(), Err(ProtocolDataUnitHeaderError::LengthMismatch));

        let mut truncated = [0b0010_0000, 0, 0, 0b0111_0111, 0, 0, 0];
        let protocol_data_unit_header = ProtocolDataUnitHeaderMut::new(&mut truncated).unwrap();

        assert_eq!(protocol_data_unit_header.source_entity_identifier().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(protocol_data_unit_header.transaction_sequence_number().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(protocol_data_unit_header.destination_entity_identifier().err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProtocolDataUnitHeaderMut::new(&mut [0u8; 0]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(ProtocolDataUnitHeaderMut::new(&mut [0u8; 6]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(ProtocolDataUnitHeaderMut::new(&mut [0u8; 29]).err(), Some(ProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 9];
        let mut protocol_data_unit_header = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        protocol_data_unit_header.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(protocol_data_unit_header.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 9];
        let mut protocol_data_unit_header = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(protocol_data_unit_header.set_version(8), Err(ProtocolDataUnitHeaderError::InvalidVersion));
        assert_eq!(protocol_data_unit_header.set_version(VERSION), Ok(()));
        protocol_data_unit_header.set_protocol_data_unit_type(ProtocolDataUnitType::FileData);
        protocol_data_unit_header.set_direction(Direction::TowardFileSender);
        protocol_data_unit_header.set_transmission_mode(TransmissionMode::Unacknowledged);
        protocol_data_unit_header.set_cyclic_redundancy_check_flag(CyclicRedundancyCheckFlag::Present);
        protocol_data_unit_header.set_large_file_flag(LargeFileFlag::LargeFile);
        protocol_data_unit_header.set_protocol_data_unit_data_field_length(0x0102);
        protocol_data_unit_header.set_segmentation_control(SegmentationControl::RecordBoundariesPreserved);
        protocol_data_unit_header.set_segment_metadata_flag(SegmentMetadataFlag::Present);
        assert_eq!(protocol_data_unit_header.set_length_of_entity_identifiers(0), Err(ProtocolDataUnitHeaderError::InvalidLengthOfEntityIdentifiers));
        assert_eq!(protocol_data_unit_header.set_length_of_entity_identifiers(9), Err(ProtocolDataUnitHeaderError::InvalidLengthOfEntityIdentifiers));
        assert_eq!(protocol_data_unit_header.set_length_of_entity_identifiers(2), Ok(()));
        assert_eq!(protocol_data_unit_header.set_length_of_transaction_sequence_number(0), Err(ProtocolDataUnitHeaderError::InvalidLengthOfTransactionSequenceNumber));
        assert_eq!(protocol_data_unit_header.set_length_of_transaction_sequence_number(9), Err(ProtocolDataUnitHeaderError::InvalidLengthOfTransactionSequenceNumber));
        assert_eq!(protocol_data_unit_header.set_length_of_transaction_sequence_number(1), Ok(()));
        assert_eq!(protocol_data_unit_header.source_entity_identifier_mut().unwrap().set_value(0x0A0B), Ok(()));
        assert_eq!(protocol_data_unit_header.transaction_sequence_number_mut().unwrap().set_value(7), Ok(()));
        assert_eq!(protocol_data_unit_header.destination_entity_identifier_mut().unwrap().set_value(0x0C0D), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let source_entity_identifier = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap().into_source_entity_identifier_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), ProtocolDataUnitHeaderMut::new(&mut expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let transaction_sequence_number = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap().into_transaction_sequence_number_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), ProtocolDataUnitHeaderMut::new(&mut expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let destination_entity_identifier = ProtocolDataUnitHeaderMut::new(&mut buffer).unwrap().into_destination_entity_identifier_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(destination_entity_identifier.buffer(), ProtocolDataUnitHeaderMut::new(&mut expected_buffer).unwrap().destination_entity_identifier().unwrap().buffer());
        }
    }
}
