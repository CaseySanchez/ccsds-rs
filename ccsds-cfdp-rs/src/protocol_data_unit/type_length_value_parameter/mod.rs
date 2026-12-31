pub mod filestore_request;
pub mod filestore_response;
pub mod message_to_user;
pub mod fault_handler_override;
pub mod flow_label;

pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST: u8 = 0;
pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE: u8 = 1;
pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER: u8 = 2;
pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE: u8 = 4;
pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_FLOW_LABEL: u8 = 5;
pub const TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER: u8 = 6;

/// CCSDS 727.0-B-5 - 5.4 TLV Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeLengthValueParameterType {
    FilestoreRequest,
    FilestoreResponse,
    MessageToUser,
    FaultHandlerOverride,
    FlowLabel,
    EntityIdentifier,
}

impl TryFrom<u8> for TypeLengthValueParameterType {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.4 TLV Parameters
    fn try_from(type_length_value_parameter_type: u8) -> Result<Self, Self::Error> {
        match type_length_value_parameter_type {
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST => Ok(TypeLengthValueParameterType::FilestoreRequest),
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE => Ok(TypeLengthValueParameterType::FilestoreResponse),
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER => Ok(TypeLengthValueParameterType::MessageToUser),
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE => Ok(TypeLengthValueParameterType::FaultHandlerOverride),
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_FLOW_LABEL => Ok(TypeLengthValueParameterType::FlowLabel),
            TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER => Ok(TypeLengthValueParameterType::EntityIdentifier),
            _ => Err(type_length_value_parameter_type),
        }
    }
}

impl From<TypeLengthValueParameterType> for u8 {
    /// CCSDS 727.0-B-5 - 5.4 TLV Parameters
    fn from(type_length_value_parameter_type: TypeLengthValueParameterType) -> u8 {
        match type_length_value_parameter_type {
            TypeLengthValueParameterType::FilestoreRequest => TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST,
            TypeLengthValueParameterType::FilestoreResponse => TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE,
            TypeLengthValueParameterType::MessageToUser => TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER,
            TypeLengthValueParameterType::FaultHandlerOverride => TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE,
            TypeLengthValueParameterType::FlowLabel => TYPE_LENGTH_VALUE_PARAMETER_TYPE_FLOW_LABEL,
            TypeLengthValueParameterType::EntityIdentifier => TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER,
        }
    }
}
