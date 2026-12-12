pub mod transfer_frame_data_field_header;
pub mod transfer_frame_data_field_header_mut;

/// CCSDS 732.1-B-3 - 4.1.4.2.1 General
pub const TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM: usize = 1;

/// CCSDS 732.1-B-3 - 4.1.4.2.1 General
pub const TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM: usize = 3;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.1 Packets Spanning Multiple Frames
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_PACKETS_SPANNING_MULTIPLE_FRAMES: u8 = 0b000;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.2 Start of a MAPA_SDU or VCA_SDU
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_START_OF_ACCESS_SERVICE_DATA_UNIT: u8 = 0b001;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.3 Continuing Portion of a MAPA_SDU (or VCA_SDU)
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_PORTION_OF_ACCESS_SERVICE_DATA_UNIT: u8 = 0b010;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.4 Octet Stream
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_OCTET_STREAM: u8 = 0b011;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.5 Starting Segment
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_STARTING_SEGMENT: u8 = 0b100;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.6 Continuing Segment
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_SEGMENT: u8 = 0b101;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.7 Last Segment
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_LAST_SEGMENT: u8 = 0b110;

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2.8 No Segmentation
pub const TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_NO_SEGMENTATION: u8 = 0b111;

/// CCSDS 732.1-B-3 - 4.1.4.2.3 USLP Protocol Identifier
pub const UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM: u8 = 0b1_1111;

/// CCSDS 732.1-B-3 - 4.1.4.2.4 First Header/Last Valid Octet Pointer
pub const FIRST_HEADER_POINTER_NO_PACKET_START: u16 = 0xFFFF;

/// CCSDS 732.1-B-3 - 4.1.4.2.4 First Header/Last Valid Octet Pointer
pub const LAST_VALID_OCTET_POINTER_NOT_COMPLETED: u16 = 0xFFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldHeaderError {
    InvalidLength,
    InvalidUnifiedSpaceDataLinkProtocolIdentifier,
    InvalidFirstHeaderOrLastValidOctetPointerPresence,
}

/// CCSDS 732.1-B-3 - 4.1.4.2.2 TFDZ Construction Rules
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataZoneConstructionRules {
    PacketsSpanningMultipleFrames,
    StartOfAccessServiceDataUnit,
    ContinuingPortionOfAccessServiceDataUnit,
    OctetStream,
    StartingSegment,
    ContinuingSegment,
    LastSegment,
    NoSegmentation,
}

impl TransferFrameDataZoneConstructionRules {
    /// CCSDS 732.1-B-3 - 4.1.4.2.4 First Header/Last Valid Octet Pointer
    pub fn presence_of_first_header_or_last_valid_octet_pointer(&self) -> bool {
        matches!(self, TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames | TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit | TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit)
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.1 General
    pub fn transfer_frame_data_field_header_length(&self) -> usize {
        if self.presence_of_first_header_or_last_valid_octet_pointer() { TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM } else { TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM }
    }
}

impl TryFrom<u8> for TransferFrameDataZoneConstructionRules {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.4.2.2 TFDZ Construction Rules
    fn try_from(transfer_frame_data_zone_construction_rules: u8) -> Result<Self, Self::Error> {
        match transfer_frame_data_zone_construction_rules {
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_PACKETS_SPANNING_MULTIPLE_FRAMES => Ok(TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_START_OF_ACCESS_SERVICE_DATA_UNIT => Ok(TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_PORTION_OF_ACCESS_SERVICE_DATA_UNIT => Ok(TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_OCTET_STREAM => Ok(TransferFrameDataZoneConstructionRules::OctetStream),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_STARTING_SEGMENT => Ok(TransferFrameDataZoneConstructionRules::StartingSegment),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_SEGMENT => Ok(TransferFrameDataZoneConstructionRules::ContinuingSegment),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_LAST_SEGMENT => Ok(TransferFrameDataZoneConstructionRules::LastSegment),
            TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_NO_SEGMENTATION => Ok(TransferFrameDataZoneConstructionRules::NoSegmentation),
            _ => Err(transfer_frame_data_zone_construction_rules),
        }
    }
}

impl From<TransferFrameDataZoneConstructionRules> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.4.2.2 TFDZ Construction Rules
    fn from(transfer_frame_data_zone_construction_rules: TransferFrameDataZoneConstructionRules) -> u8 {
        match transfer_frame_data_zone_construction_rules {
            TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_PACKETS_SPANNING_MULTIPLE_FRAMES,
            TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_START_OF_ACCESS_SERVICE_DATA_UNIT,
            TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_PORTION_OF_ACCESS_SERVICE_DATA_UNIT,
            TransferFrameDataZoneConstructionRules::OctetStream => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_OCTET_STREAM,
            TransferFrameDataZoneConstructionRules::StartingSegment => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_STARTING_SEGMENT,
            TransferFrameDataZoneConstructionRules::ContinuingSegment => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_CONTINUING_SEGMENT,
            TransferFrameDataZoneConstructionRules::LastSegment => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_LAST_SEGMENT,
            TransferFrameDataZoneConstructionRules::NoSegmentation => TRANSFER_FRAME_DATA_ZONE_CONSTRUCTION_RULES_NO_SEGMENTATION,
        }
    }
}
