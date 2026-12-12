pub mod meta_ams_endpoint_name;
pub mod cell_descriptor;
pub mod module_list;
pub mod delivery_point_name;
pub mod delivery_vector;
pub mod delivery_vector_list;
pub mod contact_summary;
pub mod subscription_assertion_structure;
pub mod subscription_assertion_structure_mut;
pub mod invitation_assertion_structure;
pub mod invitation_assertion_structure_mut;
pub mod subscription_list;
pub mod invitation_list;
pub mod declaration_structure;
pub mod module_status_structure;
pub mod module_status_list;
pub mod subscription_cancellation_structure;
pub mod subscription_cancellation_structure_mut;
pub mod invitation_cancellation_structure;
pub mod invitation_cancellation_structure_mut;
pub mod reconnect_structure;
pub mod digital_signature;

/// CCSDS 735.1-B-1 - 5.1.5.1 General
pub const NULL_CHARACTER: u8 = 0x00;

/// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
pub const UNIT_NUMBER_LENGTH: usize = 2;

/// CCSDS 735.1-B-1 - 5.1.5.4 Module List
pub const NUMBER_OF_MODULES_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.5 Assigned Module Number
pub const ASSIGNED_MODULE_NUMBER_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
pub const DELIVERY_POINT_NAME_SEPARATOR: u8 = b'=';

/// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
pub const TRANSPORT_SERVICE_NAME_LENGTH_MAXIMUM: usize = 15;

/// CCSDS 735.1-B-1 - 5.1.5.6 Delivery Point Name
pub const ENDPOINT_NAME_LENGTH_MAXIMUM: usize = 63;

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
pub const DELIVERY_POINT_NAME_DELIMITER: u8 = b',';

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
pub const DELIVERY_VECTOR_NUMBER_MAXIMUM: u8 = 0b1111;

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
pub const NUMBER_OF_DELIVERY_POINT_NAMES_MAXIMUM: u8 = 0b1111;

/// CCSDS 735.1-B-1 - 5.1.5.8 Delivery Vector List
pub const NUMBER_OF_DELIVERY_VECTORS_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub const SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH: usize = 9;

/// CCSDS 735.1-B-1 - 5.1.5.11 Invitation Assertion Structure
pub const INVITATION_ASSERTION_STRUCTURE_LENGTH: usize = 9;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub const RESERVED_MAXIMUM: u8 = 0b1;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub const CONTINUUM_NUMBER_MAXIMUM: u16 = 0x7FFF;

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub const PRIORITY_MAXIMUM: u8 = 0b1111;

/// CCSDS 735.1-B-1 - 5.1.5.12 Subscription List
pub const NUMBER_OF_ASSERTION_STRUCTURES_LENGTH: usize = 2;

/// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
pub const MODULE_NUMBER_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
pub const ROLE_NUMBER_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
pub const NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH: usize = 4;

/// CCSDS 735.1-B-1 - 5.1.5.17 Subscription Cancellation Structure
pub const SUBSCRIPTION_CANCELLATION_STRUCTURE_LENGTH: usize = 7;

/// CCSDS 735.1-B-1 - 5.1.5.18 Invitation Cancellation Structure
pub const INVITATION_CANCELLATION_STRUCTURE_LENGTH: usize = 7;

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
pub const REFUSAL_REASON_LENGTH: usize = 1;

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
pub const REFUSAL_REASON_DUPLICATE_REGISTRAR: u8 = 1;

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
pub const REFUSAL_REASON_CELL_CENSUS_STILL_IN_PROGRESS: u8 = 2;

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
pub const REFUSAL_REASON_CELL_IS_FULL: u8 = 3;

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
pub const REFUSAL_REASON_NO_SUCH_UNIT: u8 = 4;

/// CCSDS 735.1-B-1 - 5.1.4.1 General
pub const NONCE_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplementaryDataError {
    InvalidLength,
    MissingNullCharacter,
    InvalidCharacter,
    MissingDeliveryPointNameSeparator,
    InvalidTransportServiceName,
    InvalidEndpointName,
    InvalidNumberOfEntries,
    InvalidReserved,
    InvalidContinuumNumber,
    InvalidDeliveryVectorNumber,
    InvalidPriority,
}

/// CCSDS 735.1-B-1 - 5.1.5.20 Refusal Reason
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    DuplicateRegistrar,
    CellCensusStillInProgress,
    CellIsFull,
    NoSuchUnit,
    Reserved(u8),
}

impl From<u8> for RefusalReason {
    fn from(refusal_reason: u8) -> Self {
        match refusal_reason {
            REFUSAL_REASON_DUPLICATE_REGISTRAR => RefusalReason::DuplicateRegistrar,
            REFUSAL_REASON_CELL_CENSUS_STILL_IN_PROGRESS => RefusalReason::CellCensusStillInProgress,
            REFUSAL_REASON_CELL_IS_FULL => RefusalReason::CellIsFull,
            REFUSAL_REASON_NO_SUCH_UNIT => RefusalReason::NoSuchUnit,
            refusal_reason => RefusalReason::Reserved(refusal_reason),
        }
    }
}

impl From<RefusalReason> for u8 {
    fn from(refusal_reason: RefusalReason) -> Self {
        match refusal_reason {
            RefusalReason::DuplicateRegistrar => REFUSAL_REASON_DUPLICATE_REGISTRAR,
            RefusalReason::CellCensusStillInProgress => REFUSAL_REASON_CELL_CENSUS_STILL_IN_PROGRESS,
            RefusalReason::CellIsFull => REFUSAL_REASON_CELL_IS_FULL,
            RefusalReason::NoSuchUnit => REFUSAL_REASON_NO_SUCH_UNIT,
            RefusalReason::Reserved(refusal_reason) => refusal_reason,
        }
    }
}
