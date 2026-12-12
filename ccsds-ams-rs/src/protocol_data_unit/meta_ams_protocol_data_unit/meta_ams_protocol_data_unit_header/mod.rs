pub mod meta_ams_protocol_data_unit_header;
pub mod meta_ams_protocol_data_unit_header_mut;

use ccsds_time_code_rs::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub const TIME_TAG_START: usize = 12;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub const VERSION_NUMBER_META_AMS: u8 = 0b00;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub const VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub const LENGTH_OF_DIGITAL_SIGNATURE_MAXIMUM: u8 = 255;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub const LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM: u16 = 4095;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_HEARTBEAT: u8 = 1;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_REJECTION: u8 = 2;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_DEAD: u8 = 3;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_NOTED: u8 = 4;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_UNKNOWN: u8 = 5;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECTED: u8 = 6;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_ANNOUNCE_REGISTRAR: u8 = 7;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_INVITE: u8 = 8;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_DISINVITE: u8 = 9;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_SPECIFICATION: u8 = 10;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_QUERY: u8 = 18;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_REGISTRATION: u8 = 19;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_IN: u8 = 20;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STARTING: u8 = 21;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_HERE: u8 = 22;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_SUBSCRIBE: u8 = 24;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_UNSUBSCRIBE: u8 = 25;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STOPPING: u8 = 26;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECT: u8 = 27;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_STATUS: u8 = 28;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_HAS_STARTED: u8 = 29;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_RUNNING: u8 = 30;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_STATUS: u8 = 31;

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
pub const META_AMS_PROTOCOL_DATA_UNIT_TYPE_MAXIMUM: u8 = 0b1_1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsProtocolDataUnitHeaderError {
    InvalidLength,
    InvalidVersionNumber,
    InvalidMetaAmsProtocolDataUnitType,
    InvalidLengthOfSupplementaryData,
    CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError),
}

/// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsProtocolDataUnitType {
    Heartbeat,
    Rejection,
    YouAreDead,
    RegistrarNoted,
    RegistrarUnknown,
    Reconnected,
    AnnounceRegistrar,
    Invite,
    Disinvite,
    CellSpecification,
    RegistrarQuery,
    ModuleRegistration,
    YouAreIn,
    IAmStarting,
    IAmHere,
    Subscribe,
    Unsubscribe,
    IAmStopping,
    Reconnect,
    CellStatus,
    ModuleHasStarted,
    IAmRunning,
    ModuleStatus,
    Reserved(u8),
}

impl From<u8> for MetaAmsProtocolDataUnitType {
    fn from(meta_ams_protocol_data_unit_type: u8) -> Self {
        match meta_ams_protocol_data_unit_type {
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_HEARTBEAT => MetaAmsProtocolDataUnitType::Heartbeat,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_REJECTION => MetaAmsProtocolDataUnitType::Rejection,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_DEAD => MetaAmsProtocolDataUnitType::YouAreDead,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_NOTED => MetaAmsProtocolDataUnitType::RegistrarNoted,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_UNKNOWN => MetaAmsProtocolDataUnitType::RegistrarUnknown,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECTED => MetaAmsProtocolDataUnitType::Reconnected,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_ANNOUNCE_REGISTRAR => MetaAmsProtocolDataUnitType::AnnounceRegistrar,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_INVITE => MetaAmsProtocolDataUnitType::Invite,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_DISINVITE => MetaAmsProtocolDataUnitType::Disinvite,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_SPECIFICATION => MetaAmsProtocolDataUnitType::CellSpecification,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_QUERY => MetaAmsProtocolDataUnitType::RegistrarQuery,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_REGISTRATION => MetaAmsProtocolDataUnitType::ModuleRegistration,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_IN => MetaAmsProtocolDataUnitType::YouAreIn,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STARTING => MetaAmsProtocolDataUnitType::IAmStarting,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_HERE => MetaAmsProtocolDataUnitType::IAmHere,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_SUBSCRIBE => MetaAmsProtocolDataUnitType::Subscribe,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_UNSUBSCRIBE => MetaAmsProtocolDataUnitType::Unsubscribe,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STOPPING => MetaAmsProtocolDataUnitType::IAmStopping,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECT => MetaAmsProtocolDataUnitType::Reconnect,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_STATUS => MetaAmsProtocolDataUnitType::CellStatus,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_HAS_STARTED => MetaAmsProtocolDataUnitType::ModuleHasStarted,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_RUNNING => MetaAmsProtocolDataUnitType::IAmRunning,
            META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_STATUS => MetaAmsProtocolDataUnitType::ModuleStatus,
            meta_ams_protocol_data_unit_type => MetaAmsProtocolDataUnitType::Reserved(meta_ams_protocol_data_unit_type),
        }
    }
}

impl From<MetaAmsProtocolDataUnitType> for u8 {
    fn from(meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType) -> Self {
        match meta_ams_protocol_data_unit_type {
            MetaAmsProtocolDataUnitType::Heartbeat => META_AMS_PROTOCOL_DATA_UNIT_TYPE_HEARTBEAT,
            MetaAmsProtocolDataUnitType::Rejection => META_AMS_PROTOCOL_DATA_UNIT_TYPE_REJECTION,
            MetaAmsProtocolDataUnitType::YouAreDead => META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_DEAD,
            MetaAmsProtocolDataUnitType::RegistrarNoted => META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_NOTED,
            MetaAmsProtocolDataUnitType::RegistrarUnknown => META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_UNKNOWN,
            MetaAmsProtocolDataUnitType::Reconnected => META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECTED,
            MetaAmsProtocolDataUnitType::AnnounceRegistrar => META_AMS_PROTOCOL_DATA_UNIT_TYPE_ANNOUNCE_REGISTRAR,
            MetaAmsProtocolDataUnitType::Invite => META_AMS_PROTOCOL_DATA_UNIT_TYPE_INVITE,
            MetaAmsProtocolDataUnitType::Disinvite => META_AMS_PROTOCOL_DATA_UNIT_TYPE_DISINVITE,
            MetaAmsProtocolDataUnitType::CellSpecification => META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_SPECIFICATION,
            MetaAmsProtocolDataUnitType::RegistrarQuery => META_AMS_PROTOCOL_DATA_UNIT_TYPE_REGISTRAR_QUERY,
            MetaAmsProtocolDataUnitType::ModuleRegistration => META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_REGISTRATION,
            MetaAmsProtocolDataUnitType::YouAreIn => META_AMS_PROTOCOL_DATA_UNIT_TYPE_YOU_ARE_IN,
            MetaAmsProtocolDataUnitType::IAmStarting => META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STARTING,
            MetaAmsProtocolDataUnitType::IAmHere => META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_HERE,
            MetaAmsProtocolDataUnitType::Subscribe => META_AMS_PROTOCOL_DATA_UNIT_TYPE_SUBSCRIBE,
            MetaAmsProtocolDataUnitType::Unsubscribe => META_AMS_PROTOCOL_DATA_UNIT_TYPE_UNSUBSCRIBE,
            MetaAmsProtocolDataUnitType::IAmStopping => META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_STOPPING,
            MetaAmsProtocolDataUnitType::Reconnect => META_AMS_PROTOCOL_DATA_UNIT_TYPE_RECONNECT,
            MetaAmsProtocolDataUnitType::CellStatus => META_AMS_PROTOCOL_DATA_UNIT_TYPE_CELL_STATUS,
            MetaAmsProtocolDataUnitType::ModuleHasStarted => META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_HAS_STARTED,
            MetaAmsProtocolDataUnitType::IAmRunning => META_AMS_PROTOCOL_DATA_UNIT_TYPE_I_AM_RUNNING,
            MetaAmsProtocolDataUnitType::ModuleStatus => META_AMS_PROTOCOL_DATA_UNIT_TYPE_MODULE_STATUS,
            MetaAmsProtocolDataUnitType::Reserved(meta_ams_protocol_data_unit_type) => meta_ams_protocol_data_unit_type,
        }
    }
}

/// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleIdentifier {
    pub module_number: u8,
    pub unit_number: u16,
    pub role_number: u8,
}

impl From<u32> for ModuleIdentifier {
    fn from(module_identifier: u32) -> Self {
        Self {
            module_number: module_identifier as u8,
            unit_number: (module_identifier >> 8) as u16,
            role_number: (module_identifier >> 24) as u8,
        }
    }
}

impl From<ModuleIdentifier> for u32 {
    fn from(module_identifier: ModuleIdentifier) -> Self {
        // $module\_identifier = module\_number + 256 \cdot unit\_number + 16777216 \cdot role\_number$
        u32::from(module_identifier.module_number) + 256 * u32::from(module_identifier.unit_number) + 16777216 * u32::from(module_identifier.role_number)
    }
}
