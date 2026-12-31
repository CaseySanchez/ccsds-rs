pub mod metadata;
pub mod metadata_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataError {
    InvalidLength,
    InvalidReservedForFutureUse,
    InvalidChecksumType,
}

pub const METADATA_FIXED_LENGTH: usize = 1;

/// CCSDS 727.0-B-5 - 4.2.2.2 Checksum Computation Procedure
pub const CHECKSUM_TYPE_MAXIMUM: u8 = 15;

pub const CLOSURE_REQUESTED_NOT_REQUESTED: u8 = 0;
pub const CLOSURE_REQUESTED_REQUESTED: u8 = 1;

/// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosureRequested {
    NotRequested,
    Requested,
}

impl TryFrom<u8> for ClosureRequested {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    fn try_from(closure_requested: u8) -> Result<Self, Self::Error> {
        match closure_requested {
            CLOSURE_REQUESTED_NOT_REQUESTED => Ok(ClosureRequested::NotRequested),
            CLOSURE_REQUESTED_REQUESTED => Ok(ClosureRequested::Requested),
            _ => Err(closure_requested),
        }
    }
}

impl From<ClosureRequested> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    fn from(closure_requested: ClosureRequested) -> u8 {
        match closure_requested {
            ClosureRequested::NotRequested => CLOSURE_REQUESTED_NOT_REQUESTED,
            ClosureRequested::Requested => CLOSURE_REQUESTED_REQUESTED,
        }
    }
}
