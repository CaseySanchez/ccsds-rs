pub mod operational_control_field;
pub mod operational_control_field_mut;

/// CCSDS 732.1-B-3 - 4.1.5 Operational Control Field
pub const OPERATIONAL_CONTROL_FIELD_LENGTH: usize = 4;

/// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
pub const TYPE_FLAG_TYPE_1_REPORT: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
pub const TYPE_FLAG_TYPE_2_REPORT: u8 = 0b1;

/// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
pub const TYPE_2_REPORT_PROJECT_SPECIFIC: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
pub const TYPE_2_REPORT_FRAME_SECURITY_REPORT: u8 = 0b1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationalControlFieldError {
    InvalidLength,
    NotType2Report,
}

/// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeFlag {
    Type1Report,
    Type2Report,
}

impl TryFrom<u8> for TypeFlag {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
    fn try_from(type_flag: u8) -> Result<Self, Self::Error> {
        match type_flag {
            TYPE_FLAG_TYPE_1_REPORT => Ok(TypeFlag::Type1Report),
            TYPE_FLAG_TYPE_2_REPORT => Ok(TypeFlag::Type2Report),
            _ => Err(type_flag),
        }
    }
}

impl From<TypeFlag> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.5.2.1 Operational Control Field
    fn from(type_flag: TypeFlag) -> u8 {
        match type_flag {
            TypeFlag::Type1Report => TYPE_FLAG_TYPE_1_REPORT,
            TypeFlag::Type2Report => TYPE_FLAG_TYPE_2_REPORT,
        }
    }
}

/// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type2Report {
    ProjectSpecific,
    FrameSecurityReport,
}

impl TryFrom<u8> for Type2Report {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
    fn try_from(type_2_report: u8) -> Result<Self, Self::Error> {
        match type_2_report {
            TYPE_2_REPORT_PROJECT_SPECIFIC => Ok(Type2Report::ProjectSpecific),
            TYPE_2_REPORT_FRAME_SECURITY_REPORT => Ok(Type2Report::FrameSecurityReport),
            _ => Err(type_2_report),
        }
    }
}

impl From<Type2Report> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.5.2.2 Operational Control Field
    fn from(type_2_report: Type2Report) -> u8 {
        match type_2_report {
            Type2Report::ProjectSpecific => TYPE_2_REPORT_PROJECT_SPECIFIC,
            Type2Report::FrameSecurityReport => TYPE_2_REPORT_FRAME_SECURITY_REPORT,
        }
    }
}
