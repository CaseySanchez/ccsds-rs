pub mod acknowledgment;
pub mod acknowledgment_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcknowledgmentError {
    InvalidLength,
    InvalidDirectiveCodeOfAcknowledgedProtocolDataUnit,
    InvalidDirectiveSubtypeCode,
    InvalidSpare,
}

pub const ACKNOWLEDGMENT_LENGTH: usize = 2;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
pub const DIRECTIVE_SUBTYPE_CODE_MAXIMUM: u8 = 0b1111;
pub const DIRECTIVE_SUBTYPE_CODE_FINISHED: u8 = 0b0001;
pub const DIRECTIVE_SUBTYPE_CODE_OTHER: u8 = 0b0000;

pub const DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_END_OF_FILE: u8 = 4;
pub const DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_FINISHED: u8 = 5;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveCodeOfAcknowledgedProtocolDataUnit {
    EndOfFile,
    Finished,
}

impl TryFrom<u8> for DirectiveCodeOfAcknowledgedProtocolDataUnit {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    fn try_from(directive_code_of_acknowledged_protocol_data_unit: u8) -> Result<Self, Self::Error> {
        match directive_code_of_acknowledged_protocol_data_unit {
            DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_END_OF_FILE => Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile),
            DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_FINISHED => Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished),
            _ => Err(directive_code_of_acknowledged_protocol_data_unit),
        }
    }
}

impl From<DirectiveCodeOfAcknowledgedProtocolDataUnit> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    fn from(directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit) -> u8 {
        match directive_code_of_acknowledged_protocol_data_unit {
            DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile => DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_END_OF_FILE,
            DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished => DIRECTIVE_CODE_OF_ACKNOWLEDGED_PROTOCOL_DATA_UNIT_FINISHED,
        }
    }
}

pub const TRANSACTION_STATUS_UNDEFINED: u8 = 0;
pub const TRANSACTION_STATUS_ACTIVE: u8 = 1;
pub const TRANSACTION_STATUS_TERMINATED: u8 = 2;
pub const TRANSACTION_STATUS_UNRECOGNIZED: u8 = 3;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionStatus {
    Undefined,
    Active,
    Terminated,
    Unrecognized,
}

impl TryFrom<u8> for TransactionStatus {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    fn try_from(transaction_status: u8) -> Result<Self, Self::Error> {
        match transaction_status {
            TRANSACTION_STATUS_UNDEFINED => Ok(TransactionStatus::Undefined),
            TRANSACTION_STATUS_ACTIVE => Ok(TransactionStatus::Active),
            TRANSACTION_STATUS_TERMINATED => Ok(TransactionStatus::Terminated),
            TRANSACTION_STATUS_UNRECOGNIZED => Ok(TransactionStatus::Unrecognized),
            _ => Err(transaction_status),
        }
    }
}

impl From<TransactionStatus> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    fn from(transaction_status: TransactionStatus) -> u8 {
        match transaction_status {
            TransactionStatus::Undefined => TRANSACTION_STATUS_UNDEFINED,
            TransactionStatus::Active => TRANSACTION_STATUS_ACTIVE,
            TransactionStatus::Terminated => TRANSACTION_STATUS_TERMINATED,
            TransactionStatus::Unrecognized => TRANSACTION_STATUS_UNRECOGNIZED,
        }
    }
}
