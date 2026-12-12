pub mod extended_procedures_tag;
pub mod extended_procedures_tag_mut;

/// CCSDS 355.1-B-1 - 5.3.2.2.1.1 General
pub const EXTENDED_PROCEDURES_TAG_LENGTH: usize = 1;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.1.2 Procedure Type Flag
pub const PROCEDURE_TYPE_COMMAND: u8 = 0b0;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.1.3 Procedure Type Flag
pub const PROCEDURE_TYPE_REPLY: u8 = 0b1;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.3.2 Service Group Field
pub const SERVICE_GROUP_KEY_MANAGEMENT: u8 = 0b00;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.3.3 Service Group Field
pub const SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_INITIATOR_TO_RECIPIENT: u8 = 0b01;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.3.4 Service Group Field
pub const SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_RECIPIENT_TO_INITIATOR: u8 = 0b10;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.3.5 Service Group Field
pub const SERVICE_GROUP_SECURITY_MONITORING_AND_CONTROL: u8 = 0b11;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_MAXIMUM: u8 = 0b1111;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_OVER_THE_AIR_REKEYING: u8 = 0b0001;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_KEY_ACTIVATION: u8 = 0b0010;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_KEY_DEACTIVATION: u8 = 0b0011;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_KEY_VERIFICATION: u8 = 0b0100;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_KEY_DESTRUCTION: u8 = 0b0110;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_KEY_INVENTORY: u8 = 0b0111;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_CREATE_SECURITY_ASSOCIATION: u8 = 0b0001;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_REKEY_SECURITY_ASSOCIATION: u8 = 0b0110;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_START_SECURITY_ASSOCIATION: u8 = 0b1011;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_STOP_SECURITY_ASSOCIATION: u8 = 0b1110;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_EXPIRE_SECURITY_ASSOCIATION: u8 = 0b1001;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_DELETE_SECURITY_ASSOCIATION: u8 = 0b0100;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER: u8 = 0b1010;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER_WINDOW: u8 = 0b0101;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_READ_ANTI_REPLAY_SEQUENCE_NUMBER: u8 = 0b0000;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_SECURITY_ASSOCIATION_STATUS_REQUEST: u8 = 0b1111;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_PING: u8 = 0b0001;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_LOG_STATUS_REQUEST: u8 = 0b0010;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_DUMP_LOG: u8 = 0b0011;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_ERASE_LOG: u8 = 0b0100;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_SELF_TEST: u8 = 0b0101;

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
pub const PROCEDURE_IDENTIFICATION_RESET_ALARM_FLAG: u8 = 0b0111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresTagError {
    InvalidLength,
    InvalidProcedureType,
    InvalidServiceGroup,
    InvalidProcedureIdentification,
    UnassignedProcedureIdentification,
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.1 Procedure Type Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcedureType {
    Command,
    Reply,
}

impl TryFrom<u8> for ProcedureType {
    type Error = ExtendedProceduresTagError;

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.1 Procedure Type Flag
    fn try_from(procedure_type: u8) -> Result<Self, Self::Error> {
        match procedure_type {
            PROCEDURE_TYPE_COMMAND => Ok(ProcedureType::Command),
            PROCEDURE_TYPE_REPLY => Ok(ProcedureType::Reply),
            _ => Err(ExtendedProceduresTagError::InvalidProcedureType),
        }
    }
}

impl From<ProcedureType> for u8 {
    /// CCSDS 355.1-B-1 - 5.3.2.2.2.1 Procedure Type Flag
    fn from(procedure_type: ProcedureType) -> Self {
        match procedure_type {
            ProcedureType::Command => PROCEDURE_TYPE_COMMAND,
            ProcedureType::Reply => PROCEDURE_TYPE_REPLY,
        }
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceGroup {
    KeyManagement,
    SecurityAssociationManagementInitiatorToRecipient,
    SecurityAssociationManagementRecipientToInitiator,
    SecurityMonitoringAndControl,
}

impl TryFrom<u8> for ServiceGroup {
    type Error = ExtendedProceduresTagError;

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
    fn try_from(service_group: u8) -> Result<Self, Self::Error> {
        match service_group {
            SERVICE_GROUP_KEY_MANAGEMENT => Ok(ServiceGroup::KeyManagement),
            SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_INITIATOR_TO_RECIPIENT => Ok(ServiceGroup::SecurityAssociationManagementInitiatorToRecipient),
            SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_RECIPIENT_TO_INITIATOR => Ok(ServiceGroup::SecurityAssociationManagementRecipientToInitiator),
            SERVICE_GROUP_SECURITY_MONITORING_AND_CONTROL => Ok(ServiceGroup::SecurityMonitoringAndControl),
            _ => Err(ExtendedProceduresTagError::InvalidServiceGroup),
        }
    }
}

impl From<ServiceGroup> for u8 {
    /// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
    fn from(service_group: ServiceGroup) -> Self {
        match service_group {
            ServiceGroup::KeyManagement => SERVICE_GROUP_KEY_MANAGEMENT,
            ServiceGroup::SecurityAssociationManagementInitiatorToRecipient => SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_INITIATOR_TO_RECIPIENT,
            ServiceGroup::SecurityAssociationManagementRecipientToInitiator => SERVICE_GROUP_SECURITY_ASSOCIATION_MANAGEMENT_RECIPIENT_TO_INITIATOR,
            ServiceGroup::SecurityMonitoringAndControl => SERVICE_GROUP_SECURITY_MONITORING_AND_CONTROL,
        }
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyManagementProcedure {
    OverTheAirRekeying,
    KeyActivation,
    KeyDeactivation,
    KeyVerification,
    KeyDestruction,
    KeyInventory,
}

impl TryFrom<u8> for KeyManagementProcedure {
    type Error = ExtendedProceduresTagError;

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn try_from(procedure_identification: u8) -> Result<Self, Self::Error> {
        match procedure_identification {
            PROCEDURE_IDENTIFICATION_OVER_THE_AIR_REKEYING => Ok(KeyManagementProcedure::OverTheAirRekeying),
            PROCEDURE_IDENTIFICATION_KEY_ACTIVATION => Ok(KeyManagementProcedure::KeyActivation),
            PROCEDURE_IDENTIFICATION_KEY_DEACTIVATION => Ok(KeyManagementProcedure::KeyDeactivation),
            PROCEDURE_IDENTIFICATION_KEY_VERIFICATION => Ok(KeyManagementProcedure::KeyVerification),
            PROCEDURE_IDENTIFICATION_KEY_DESTRUCTION => Ok(KeyManagementProcedure::KeyDestruction),
            PROCEDURE_IDENTIFICATION_KEY_INVENTORY => Ok(KeyManagementProcedure::KeyInventory),
            _ => Err(ExtendedProceduresTagError::UnassignedProcedureIdentification),
        }
    }
}

impl From<KeyManagementProcedure> for u8 {
    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn from(procedure: KeyManagementProcedure) -> Self {
        match procedure {
            KeyManagementProcedure::OverTheAirRekeying => PROCEDURE_IDENTIFICATION_OVER_THE_AIR_REKEYING,
            KeyManagementProcedure::KeyActivation => PROCEDURE_IDENTIFICATION_KEY_ACTIVATION,
            KeyManagementProcedure::KeyDeactivation => PROCEDURE_IDENTIFICATION_KEY_DEACTIVATION,
            KeyManagementProcedure::KeyVerification => PROCEDURE_IDENTIFICATION_KEY_VERIFICATION,
            KeyManagementProcedure::KeyDestruction => PROCEDURE_IDENTIFICATION_KEY_DESTRUCTION,
            KeyManagementProcedure::KeyInventory => PROCEDURE_IDENTIFICATION_KEY_INVENTORY,
        }
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAssociationManagementProcedure {
    CreateSecurityAssociation,
    RekeySecurityAssociation,
    StartSecurityAssociation,
    StopSecurityAssociation,
    ExpireSecurityAssociation,
    DeleteSecurityAssociation,
    SetAntiReplaySequenceNumber,
    SetAntiReplaySequenceNumberWindow,
    ReadAntiReplaySequenceNumber,
    SecurityAssociationStatusRequest,
}

impl TryFrom<u8> for SecurityAssociationManagementProcedure {
    type Error = ExtendedProceduresTagError;

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn try_from(procedure_identification: u8) -> Result<Self, Self::Error> {
        match procedure_identification {
            PROCEDURE_IDENTIFICATION_CREATE_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::CreateSecurityAssociation),
            PROCEDURE_IDENTIFICATION_REKEY_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::RekeySecurityAssociation),
            PROCEDURE_IDENTIFICATION_START_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::StartSecurityAssociation),
            PROCEDURE_IDENTIFICATION_STOP_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::StopSecurityAssociation),
            PROCEDURE_IDENTIFICATION_EXPIRE_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::ExpireSecurityAssociation),
            PROCEDURE_IDENTIFICATION_DELETE_SECURITY_ASSOCIATION => Ok(SecurityAssociationManagementProcedure::DeleteSecurityAssociation),
            PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER => Ok(SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumber),
            PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER_WINDOW => Ok(SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumberWindow),
            PROCEDURE_IDENTIFICATION_READ_ANTI_REPLAY_SEQUENCE_NUMBER => Ok(SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber),
            PROCEDURE_IDENTIFICATION_SECURITY_ASSOCIATION_STATUS_REQUEST => Ok(SecurityAssociationManagementProcedure::SecurityAssociationStatusRequest),
            _ => Err(ExtendedProceduresTagError::UnassignedProcedureIdentification),
        }
    }
}

impl From<SecurityAssociationManagementProcedure> for u8 {
    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn from(procedure: SecurityAssociationManagementProcedure) -> Self {
        match procedure {
            SecurityAssociationManagementProcedure::CreateSecurityAssociation => PROCEDURE_IDENTIFICATION_CREATE_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::RekeySecurityAssociation => PROCEDURE_IDENTIFICATION_REKEY_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::StartSecurityAssociation => PROCEDURE_IDENTIFICATION_START_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::StopSecurityAssociation => PROCEDURE_IDENTIFICATION_STOP_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::ExpireSecurityAssociation => PROCEDURE_IDENTIFICATION_EXPIRE_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::DeleteSecurityAssociation => PROCEDURE_IDENTIFICATION_DELETE_SECURITY_ASSOCIATION,
            SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumber => PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER,
            SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumberWindow => PROCEDURE_IDENTIFICATION_SET_ANTI_REPLAY_SEQUENCE_NUMBER_WINDOW,
            SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber => PROCEDURE_IDENTIFICATION_READ_ANTI_REPLAY_SEQUENCE_NUMBER,
            SecurityAssociationManagementProcedure::SecurityAssociationStatusRequest => PROCEDURE_IDENTIFICATION_SECURITY_ASSOCIATION_STATUS_REQUEST,
        }
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityMonitoringAndControlProcedure {
    Ping,
    LogStatusRequest,
    DumpLog,
    EraseLog,
    SelfTest,
    ResetAlarmFlag,
}

impl TryFrom<u8> for SecurityMonitoringAndControlProcedure {
    type Error = ExtendedProceduresTagError;

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn try_from(procedure_identification: u8) -> Result<Self, Self::Error> {
        match procedure_identification {
            PROCEDURE_IDENTIFICATION_PING => Ok(SecurityMonitoringAndControlProcedure::Ping),
            PROCEDURE_IDENTIFICATION_LOG_STATUS_REQUEST => Ok(SecurityMonitoringAndControlProcedure::LogStatusRequest),
            PROCEDURE_IDENTIFICATION_DUMP_LOG => Ok(SecurityMonitoringAndControlProcedure::DumpLog),
            PROCEDURE_IDENTIFICATION_ERASE_LOG => Ok(SecurityMonitoringAndControlProcedure::EraseLog),
            PROCEDURE_IDENTIFICATION_SELF_TEST => Ok(SecurityMonitoringAndControlProcedure::SelfTest),
            PROCEDURE_IDENTIFICATION_RESET_ALARM_FLAG => Ok(SecurityMonitoringAndControlProcedure::ResetAlarmFlag),
            _ => Err(ExtendedProceduresTagError::UnassignedProcedureIdentification),
        }
    }
}

impl From<SecurityMonitoringAndControlProcedure> for u8 {
    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4.2 Procedure Identification Field
    fn from(procedure: SecurityMonitoringAndControlProcedure) -> Self {
        match procedure {
            SecurityMonitoringAndControlProcedure::Ping => PROCEDURE_IDENTIFICATION_PING,
            SecurityMonitoringAndControlProcedure::LogStatusRequest => PROCEDURE_IDENTIFICATION_LOG_STATUS_REQUEST,
            SecurityMonitoringAndControlProcedure::DumpLog => PROCEDURE_IDENTIFICATION_DUMP_LOG,
            SecurityMonitoringAndControlProcedure::EraseLog => PROCEDURE_IDENTIFICATION_ERASE_LOG,
            SecurityMonitoringAndControlProcedure::SelfTest => PROCEDURE_IDENTIFICATION_SELF_TEST,
            SecurityMonitoringAndControlProcedure::ResetAlarmFlag => PROCEDURE_IDENTIFICATION_RESET_ALARM_FLAG,
        }
    }
}
