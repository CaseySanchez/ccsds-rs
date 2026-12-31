use crate::function::ProcedureError;
use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::NegativeAcknowledgmentScope;
use crate::function::transaction::Extent;
use crate::function::transaction::extent_list::ExtentList;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CYCLIC_REDUNDANCY_CHECK_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataFieldMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit_mut::CfdpProtocolDataUnitMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::SEGMENT_ADMINISTRATIVE_OCTET_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data_mut::FileDataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DIRECTIVE_CODE_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterFieldMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::ACKNOWLEDGMENT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_FINISHED;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_OTHER;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::END_OF_FILE_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive_mut::FileDirectiveMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FINISHED_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::METADATA_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment_mut::NegativeAcknowledgmentMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PROMPT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitType;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header_mut::ProtocolDataUnitHeaderMut;
use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolDataUnitHeaderParameters {
    pub direction: Direction,
    pub transmission_mode: TransmissionMode,
    pub cyclic_redundancy_check_flag: CyclicRedundancyCheckFlag,
    pub large_file_flag: LargeFileFlag,
    pub length_of_entity_identifiers: u8,
    pub length_of_transaction_sequence_number: u8,
    pub transaction_identifier: TransactionIdentifier,
    pub destination_entity_identifier: u64,
}

impl ProtocolDataUnitHeaderParameters {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub fn header_length(&self) -> usize {
        PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH + 2 * usize::from(self.length_of_entity_identifiers) + usize::from(self.length_of_transaction_sequence_number)
    }

    fn cyclic_redundancy_check_length(&self) -> usize {
        match self.cyclic_redundancy_check_flag {
            CyclicRedundancyCheckFlag::NotPresent => 0,
            CyclicRedundancyCheckFlag::Present => CYCLIC_REDUNDANCY_CHECK_LENGTH,
        }
    }
}

/// CCSDS 727.0-B-5 - 5.1.7 PDU Data Field
#[derive(Clone, Copy)]
pub enum ProtocolDataUnitContent<'a> {
    Metadata {
        closure_requested: ClosureRequested,
        checksum_type: u8,
        file_size: u64,
        source_file_name: &'a [u8],
        destination_file_name: &'a [u8],
        options: &'a [u8],
    },
    FileData {
        segmentation_control: SegmentationControl,
        record_continuation_state: RecordContinuationState,
        segment_metadata: &'a [u8],
        offset: u64,
        file_data: &'a [u8],
    },
    EndOfFile {
        condition_code: ConditionCode,
        file_checksum: u32,
        file_size: u64,
        fault_location: Option<u64>,
    },
    Finished {
        condition_code: ConditionCode,
        delivery_code: DeliveryCode,
        file_status: FileStatus,
        filestore_responses: &'a [u8],
        fault_location: Option<u64>,
    },
    Acknowledgment {
        directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit,
        condition_code: ConditionCode,
        transaction_status: TransactionStatus,
    },
    NegativeAcknowledgment {
        negative_acknowledgment_scope: NegativeAcknowledgmentScope,
        received_extents: &'a ExtentList<'a>,
    },
    Prompt {
        response_required: ResponseRequired,
    },
    KeepAlive {
        progress: u64,
    },
}

/// CCSDS 727.0-B-5 - 5.1.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProtocolDataUnitGenerationProcedure;

impl ProtocolDataUnitGenerationProcedure {
    /// CCSDS 727.0-B-5 - 4.6.4.3.3 Acknowledged Mode Procedures at the Receiving Entity
    pub fn segment_requests_maximum(&self, buffer_length: usize, header_parameters: &ProtocolDataUnitHeaderParameters) -> usize {
        let segment_request_length = 2 * header_parameters.large_file_flag.file_size_sensitive_data_item_length();
        let fixed_length = header_parameters.header_length() + DIRECTIVE_CODE_LENGTH + segment_request_length + header_parameters.cyclic_redundancy_check_length();

        buffer_length.saturating_sub(fixed_length).min(usize::from(u16::MAX) - fixed_length) / segment_request_length
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn content_length(&self, header_parameters: &ProtocolDataUnitHeaderParameters, content: &ProtocolDataUnitContent<'_>) -> usize {
        let file_size_sensitive_data_item_length = header_parameters.large_file_flag.file_size_sensitive_data_item_length();
        let fault_location_length = TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + usize::from(header_parameters.length_of_entity_identifiers);

        match content {
            ProtocolDataUnitContent::Metadata { source_file_name, destination_file_name, options, .. } => {
                DIRECTIVE_CODE_LENGTH + METADATA_FIXED_LENGTH + file_size_sensitive_data_item_length + 2 * LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + source_file_name.len() + destination_file_name.len() + options.len()
            },
            ProtocolDataUnitContent::FileData { segment_metadata, file_data, .. } => Self::segment_administrative_octet_length(content) + segment_metadata.len() + file_size_sensitive_data_item_length + file_data.len(),
            ProtocolDataUnitContent::EndOfFile { fault_location, .. } => DIRECTIVE_CODE_LENGTH + END_OF_FILE_FIXED_LENGTH + file_size_sensitive_data_item_length + fault_location.map_or(0, |_| fault_location_length),
            ProtocolDataUnitContent::Finished { filestore_responses, fault_location, .. } => DIRECTIVE_CODE_LENGTH + FINISHED_MINIMUM_LENGTH + filestore_responses.len() + fault_location.map_or(0, |_| fault_location_length),
            ProtocolDataUnitContent::Acknowledgment { .. } => DIRECTIVE_CODE_LENGTH + ACKNOWLEDGMENT_LENGTH,
            ProtocolDataUnitContent::NegativeAcknowledgment { negative_acknowledgment_scope, .. } => DIRECTIVE_CODE_LENGTH + 2 * file_size_sensitive_data_item_length * (negative_acknowledgment_scope.number_of_segment_requests + 1),
            ProtocolDataUnitContent::Prompt { .. } => DIRECTIVE_CODE_LENGTH + PROMPT_LENGTH,
            ProtocolDataUnitContent::KeepAlive { .. } => DIRECTIVE_CODE_LENGTH + file_size_sensitive_data_item_length,
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn protocol_data_unit_length(&self, header_parameters: &ProtocolDataUnitHeaderParameters, content: &ProtocolDataUnitContent<'_>) -> usize {
        header_parameters.header_length() + self.content_length(header_parameters, content) + header_parameters.cyclic_redundancy_check_length()
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn generate(&self, buffer: &mut [u8], header_parameters: &ProtocolDataUnitHeaderParameters, content: &ProtocolDataUnitContent<'_>) -> Result<usize, ProcedureError> {
        let header_length = header_parameters.header_length();
        let protocol_data_unit_data_field_length = self.content_length(header_parameters, content) + header_parameters.cyclic_redundancy_check_length();
        let protocol_data_unit_length = header_length + protocol_data_unit_data_field_length;

        let protocol_data_unit_data_field_length = match u16::try_from(protocol_data_unit_data_field_length) {
            Ok(protocol_data_unit_data_field_length) => protocol_data_unit_data_field_length,
            Err(_) => return Err(ProcedureError::TransmissionBufferTooSmall),
        };

        let protocol_data_unit = match buffer.get_mut(..protocol_data_unit_length) {
            Some(protocol_data_unit) => protocol_data_unit,
            None => return Err(ProcedureError::TransmissionBufferTooSmall),
        };

        protocol_data_unit.fill(0);

        if let Err(procedure_error) = Self::write_header(&mut protocol_data_unit[..header_length], header_parameters, protocol_data_unit_data_field_length, content) {
            return Err(procedure_error);
        }

        let mut cfdp_protocol_data_unit = match CfdpProtocolDataUnitMut::new(protocol_data_unit) {
            Ok(cfdp_protocol_data_unit) => cfdp_protocol_data_unit,
            Err(cfdp_protocol_data_unit_error) => return Err(ProcedureError::CfdpProtocolDataUnitError(cfdp_protocol_data_unit_error)),
        };

        let written = match cfdp_protocol_data_unit.protocol_data_unit_data_field_mut() {
            Ok(ProtocolDataUnitDataFieldMut::FileDirective(mut file_directive)) => Self::write_file_directive(&mut file_directive, header_parameters, content),
            Ok(ProtocolDataUnitDataFieldMut::FileData(mut file_data)) => Self::write_file_data(&mut file_data, content),
            Err(cfdp_protocol_data_unit_error) => return Err(ProcedureError::CfdpProtocolDataUnitError(cfdp_protocol_data_unit_error)),
        };

        if !written {
            return Err(ProcedureError::InvalidTransactionParameter);
        }

        Ok(protocol_data_unit_length)
    }

    fn segment_administrative_octet_length(content: &ProtocolDataUnitContent<'_>) -> usize {
        match content {
            ProtocolDataUnitContent::FileData { segmentation_control, segment_metadata, .. } if *segmentation_control == SegmentationControl::RecordBoundariesPreserved || !segment_metadata.is_empty() => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH,
            _ => 0,
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn write_header(buffer: &mut [u8], header_parameters: &ProtocolDataUnitHeaderParameters, protocol_data_unit_data_field_length: u16, content: &ProtocolDataUnitContent<'_>) -> Result<(), ProcedureError> {
        let mut protocol_data_unit_header = match ProtocolDataUnitHeaderMut::new(buffer) {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(_) => return Err(ProcedureError::InvalidIdentifierLength),
        };

        if protocol_data_unit_header.set_version(VERSION).is_err()
            || protocol_data_unit_header.set_length_of_entity_identifiers(header_parameters.length_of_entity_identifiers).is_err()
            || protocol_data_unit_header.set_length_of_transaction_sequence_number(header_parameters.length_of_transaction_sequence_number).is_err()
        {
            return Err(ProcedureError::InvalidIdentifierLength);
        }

        protocol_data_unit_header.set_direction(header_parameters.direction);
        protocol_data_unit_header.set_transmission_mode(header_parameters.transmission_mode);
        protocol_data_unit_header.set_cyclic_redundancy_check_flag(header_parameters.cyclic_redundancy_check_flag);
        protocol_data_unit_header.set_large_file_flag(header_parameters.large_file_flag);
        protocol_data_unit_header.set_protocol_data_unit_data_field_length(protocol_data_unit_data_field_length);

        if let ProtocolDataUnitContent::FileData { segmentation_control, .. } = content {
            protocol_data_unit_header.set_protocol_data_unit_type(ProtocolDataUnitType::FileData);
            protocol_data_unit_header.set_segmentation_control(*segmentation_control);

            if Self::segment_administrative_octet_length(content) > 0 {
                protocol_data_unit_header.set_segment_metadata_flag(SegmentMetadataFlag::Present);
            }
        }

        let source_entity_identifier_written = match protocol_data_unit_header.source_entity_identifier_mut() {
            Ok(mut source_entity_identifier) => source_entity_identifier.set_value(header_parameters.transaction_identifier.source_entity_identifier).is_ok(),
            Err(_) => false,
        };
        let transaction_sequence_number_written = match protocol_data_unit_header.transaction_sequence_number_mut() {
            Ok(mut transaction_sequence_number) => transaction_sequence_number.set_value(header_parameters.transaction_identifier.transaction_sequence_number).is_ok(),
            Err(_) => false,
        };
        let destination_entity_identifier_written = match protocol_data_unit_header.destination_entity_identifier_mut() {
            Ok(mut destination_entity_identifier) => destination_entity_identifier.set_value(header_parameters.destination_entity_identifier).is_ok(),
            Err(_) => false,
        };

        if source_entity_identifier_written && transaction_sequence_number_written && destination_entity_identifier_written {
            return Ok(());
        }

        Err(ProcedureError::InvalidIdentifierLength)
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    fn write_file_data(file_data_view: &mut FileDataMut<'_>, content: &ProtocolDataUnitContent<'_>) -> bool {
        let (record_continuation_state, segment_metadata, offset, file_data) = match content {
            ProtocolDataUnitContent::FileData {
                record_continuation_state,
                segment_metadata,
                offset,
                file_data,
                ..
            } => (*record_continuation_state, *segment_metadata, *offset, *file_data),
            _ => return false,
        };

        if Self::segment_administrative_octet_length(content) > 0 {
            let segment_metadata_length = match u8::try_from(segment_metadata.len()) {
                Ok(segment_metadata_length) => segment_metadata_length,
                Err(_) => return false,
            };

            if file_data_view.set_record_continuation_state(record_continuation_state).is_err() || file_data_view.set_segment_metadata_length(segment_metadata_length).is_err() {
                return false;
            }

            if let Ok(Some(segment_metadata_view)) = file_data_view.segment_metadata_mut() {
                segment_metadata_view.copy_from_slice(segment_metadata);
            }
        }

        let offset_written = match file_data_view.offset_mut() {
            Ok(mut offset_view) => offset_view.set_value(offset).is_ok(),
            Err(_) => false,
        };

        match file_data_view.file_data_mut() {
            Ok(file_data_octets) if offset_written && file_data_octets.len() == file_data.len() => {
                file_data_octets.copy_from_slice(file_data);

                true
            },
            _ => false,
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    fn write_file_directive(file_directive: &mut FileDirectiveMut<'_>, header_parameters: &ProtocolDataUnitHeaderParameters, content: &ProtocolDataUnitContent<'_>) -> bool {
        let directive_code = match content {
            ProtocolDataUnitContent::Metadata { .. } => DirectiveCode::Metadata,
            ProtocolDataUnitContent::EndOfFile { .. } => DirectiveCode::EndOfFile,
            ProtocolDataUnitContent::Finished { .. } => DirectiveCode::Finished,
            ProtocolDataUnitContent::Acknowledgment { .. } => DirectiveCode::Acknowledgment,
            ProtocolDataUnitContent::NegativeAcknowledgment { .. } => DirectiveCode::NegativeAcknowledgment,
            ProtocolDataUnitContent::Prompt { .. } => DirectiveCode::Prompt,
            ProtocolDataUnitContent::KeepAlive { .. } => DirectiveCode::KeepAlive,
            ProtocolDataUnitContent::FileData { .. } => return false,
        };

        file_directive.set_directive_code(directive_code);

        let mut fault_location_octets = [0u8; ENTITY_IDENTIFIER_MAXIMUM_LENGTH];
        let fault_location_octets = &mut fault_location_octets[..usize::from(header_parameters.length_of_entity_identifiers)];

        if let ProtocolDataUnitContent::EndOfFile { fault_location: Some(fault_location), .. } | ProtocolDataUnitContent::Finished { fault_location: Some(fault_location), .. } = content {
            let fault_location_written = match EntityIdentifierMut::new(fault_location_octets) {
                Ok(mut fault_location_view) => fault_location_view.set_value(*fault_location).is_ok(),
                Err(_) => false,
            };

            if !fault_location_written {
                return false;
            }
        }

        match (content, file_directive.directive_parameter_field_mut()) {
            (
                ProtocolDataUnitContent::Metadata {
                    closure_requested,
                    checksum_type,
                    file_size,
                    source_file_name,
                    destination_file_name,
                    options,
                },
                Ok(DirectiveParameterFieldMut::Metadata(mut metadata)),
            ) => {
                metadata.set_closure_requested(*closure_requested);

                if metadata.set_checksum_type(*checksum_type).is_err() || metadata.file_size_mut().set_value(*file_size).is_err() || metadata.set_source_file_name(source_file_name).is_err() || metadata.set_destination_file_name(destination_file_name).is_err() {
                    return false;
                }

                let mut options_view = match metadata.options_mut() {
                    Ok(options_view) => options_view,
                    Err(_) => return false,
                };

                TypeLengthValueObjects::new(options).all(|option| match option {
                    Ok(option) => options_view.push(option.type_field(), option.value()).is_ok(),
                    Err(_) => false,
                })
            },
            (
                ProtocolDataUnitContent::EndOfFile {
                    condition_code,
                    file_checksum,
                    file_size,
                    fault_location,
                },
                Ok(DirectiveParameterFieldMut::EndOfFile(mut end_of_file)),
            ) => {
                end_of_file.set_condition_code(*condition_code);
                end_of_file.set_file_checksum(*file_checksum);

                end_of_file.file_size_mut().set_value(*file_size).is_ok() && (fault_location.is_none() || end_of_file.set_fault_location(fault_location_octets).is_ok())
            },
            (
                ProtocolDataUnitContent::Finished {
                    condition_code,
                    delivery_code,
                    file_status,
                    filestore_responses,
                    fault_location,
                },
                Ok(DirectiveParameterFieldMut::Finished(mut finished)),
            ) => {
                finished.set_condition_code(*condition_code);
                finished.set_delivery_code(*delivery_code);
                finished.set_file_status(*file_status);

                let mut type_length_value_objects = finished.type_length_value_objects_mut();

                let filestore_responses_written = TypeLengthValueObjects::new(filestore_responses).all(|filestore_response| match filestore_response {
                    Ok(filestore_response) => type_length_value_objects.push(filestore_response.type_field(), filestore_response.value()).is_ok(),
                    Err(_) => false,
                });

                filestore_responses_written && (fault_location.is_none() || type_length_value_objects.push(TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER, fault_location_octets).is_ok())
            },
            (
                ProtocolDataUnitContent::Acknowledgment {
                    directive_code_of_acknowledged_protocol_data_unit,
                    condition_code,
                    transaction_status,
                },
                Ok(DirectiveParameterFieldMut::Acknowledgment(mut acknowledgment)),
            ) => {
                acknowledgment.set_directive_code_of_acknowledged_protocol_data_unit(*directive_code_of_acknowledged_protocol_data_unit);
                acknowledgment.set_condition_code(*condition_code);
                acknowledgment.set_transaction_status(*transaction_status);

                let directive_subtype_code = match directive_code_of_acknowledged_protocol_data_unit {
                    DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile => DIRECTIVE_SUBTYPE_CODE_OTHER,
                    DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished => DIRECTIVE_SUBTYPE_CODE_FINISHED,
                };

                acknowledgment.set_directive_subtype_code(directive_subtype_code).is_ok()
            },
            (
                ProtocolDataUnitContent::NegativeAcknowledgment {
                    negative_acknowledgment_scope,
                    received_extents,
                },
                Ok(DirectiveParameterFieldMut::NegativeAcknowledgment(mut negative_acknowledgment)),
            ) => Self::write_negative_acknowledgment(&mut negative_acknowledgment, negative_acknowledgment_scope, received_extents),
            (ProtocolDataUnitContent::Prompt { response_required }, Ok(DirectiveParameterFieldMut::Prompt(mut prompt))) => {
                prompt.set_response_required(*response_required);

                true
            },
            (ProtocolDataUnitContent::KeepAlive { progress }, Ok(DirectiveParameterFieldMut::KeepAlive(mut keep_alive))) => keep_alive.progress_mut().set_value(*progress).is_ok(),
            _ => false,
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    fn write_negative_acknowledgment(negative_acknowledgment: &mut NegativeAcknowledgmentMut<'_>, negative_acknowledgment_scope: &NegativeAcknowledgmentScope, received_extents: &ExtentList<'_>) -> bool {
        let scope = negative_acknowledgment_scope.scope;

        if negative_acknowledgment.start_of_scope_mut().set_value(scope.start).is_err() || negative_acknowledgment.end_of_scope_mut().set_value(scope.end).is_err() {
            return false;
        }

        let first_data_segment_request = usize::from(negative_acknowledgment_scope.metadata_requested);
        let mut position = scope.start;

        for index in first_data_segment_request..negative_acknowledgment_scope.number_of_segment_requests {
            let gap = match received_extents.next_gap(Extent::new(position, scope.end)) {
                Some(gap) => gap,
                None => return false,
            };

            let mut segment_request = match negative_acknowledgment.segment_request_mut(index) {
                Some(segment_request) => segment_request,
                None => return false,
            };

            if segment_request.start_offset_mut().set_value(gap.start).is_err() || segment_request.end_offset_mut().set_value(gap.end).is_err() {
                return false;
            }

            position = gap.end;
        }

        true
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::NegativeAcknowledgmentScope;
    use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitContent;
    use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitGenerationProcedure;
    use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitHeaderParameters;
    use crate::function::transaction::Extent;
    use crate::function::transaction::extent_list::ExtentList;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::cfdp_service::TransactionIdentifier;

    fn header_parameters(large_file_flag: LargeFileFlag) -> ProtocolDataUnitHeaderParameters {
        ProtocolDataUnitHeaderParameters {
            direction: Direction::TowardFileReceiver,
            transmission_mode: TransmissionMode::Acknowledged,
            cyclic_redundancy_check_flag: CyclicRedundancyCheckFlag::NotPresent,
            large_file_flag,
            length_of_entity_identifiers: 1,
            length_of_transaction_sequence_number: 2,
            transaction_identifier: TransactionIdentifier::new(1, 3),
            destination_entity_identifier: 2,
        }
    }

    fn generate(content: ProtocolDataUnitContent<'_>, data_field: &[u8]) {
        let mut buffer = [0xFFu8; 128];
        let length = ProtocolDataUnitGenerationProcedure.generate(&mut buffer, &header_parameters(LargeFileFlag::SmallFile), &content).unwrap();

        assert_eq!(CfdpProtocolDataUnit::new(&buffer[..length]).unwrap().validate(), Ok(()));
        assert_eq!(&buffer[8..length], data_field);
    }

    #[test]
    fn generates_file_directives() {
        generate(
            ProtocolDataUnitContent::Metadata {
                closure_requested: ClosureRequested::Requested,
                checksum_type: 15,
                file_size: 9,
                source_file_name: b"a",
                destination_file_name: b"b",
                options: &[5, 1, 7],
            },
            &[0x07, 0x4F, 0, 0, 0, 9, 1, 0x61, 1, 0x62, 5, 1, 7],
        );
        generate(
            ProtocolDataUnitContent::EndOfFile {
                condition_code: ConditionCode::CancelRequestReceived,
                file_checksum: 0x0102_0304,
                file_size: 9,
                fault_location: Some(1),
            },
            &[0x04, 0xF0, 1, 2, 3, 4, 0, 0, 0, 9, 6, 1, 1],
        );
        generate(
            ProtocolDataUnitContent::Finished {
                condition_code: ConditionCode::InactivityDetected,
                delivery_code: DeliveryCode::DataIncomplete,
                file_status: FileStatus::DiscardedDeliberately,
                filestore_responses: &[1, 3, 0, 0, 0],
                fault_location: Some(2),
            },
            &[0x05, 0x84, 1, 3, 0, 0, 0, 6, 1, 2],
        );
        generate(
            ProtocolDataUnitContent::Acknowledgment {
                directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished,
                condition_code: ConditionCode::NoError,
                transaction_status: TransactionStatus::Active,
            },
            &[0x06, 0x51, 0x01],
        );
        generate(ProtocolDataUnitContent::Prompt { response_required: ResponseRequired::KeepAlive }, &[0x09, 0x80]);
        generate(ProtocolDataUnitContent::KeepAlive { progress: 7 }, &[0x0C, 0, 0, 0, 7]);
    }

    #[test]
    fn generates_negative_acknowledgment() {
        let mut extents = [Extent::default(); 2];
        let mut received_extents = ExtentList::new(&mut extents);

        assert_eq!(received_extents.add(Extent::new(2, 4)), Ok(()));

        generate(
            ProtocolDataUnitContent::NegativeAcknowledgment {
                negative_acknowledgment_scope: NegativeAcknowledgmentScope {
                    scope: Extent::new(0, 9),
                    metadata_requested: true,
                    number_of_segment_requests: 3,
                },
                received_extents: &received_extents,
            },
            &[0x08, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 4, 0, 0, 0, 9],
        );
    }

    #[test]
    fn generates_file_data() {
        let file_data = |segmentation_control, segment_metadata| ProtocolDataUnitContent::FileData {
            segmentation_control,
            record_continuation_state: RecordContinuationState::StartOfRecord,
            segment_metadata,
            offset: 4,
            file_data: &[1, 2],
        };

        generate(file_data(SegmentationControl::RecordBoundariesNotPreserved, &[]), &[0, 0, 0, 4, 1, 2]);
        generate(file_data(SegmentationControl::RecordBoundariesPreserved, &[]), &[0x40, 0, 0, 0, 4, 1, 2]);
        generate(file_data(SegmentationControl::RecordBoundariesPreserved, &[9]), &[0x41, 9, 0, 0, 0, 4, 1, 2]);
    }

    #[test]
    fn rejects_content_that_does_not_fit() {
        let content = ProtocolDataUnitContent::KeepAlive { progress: 1 << 32 };

        assert_eq!(ProtocolDataUnitGenerationProcedure.generate(&mut [0u8; 12], &header_parameters(LargeFileFlag::SmallFile), &content), Err(ProcedureError::TransmissionBufferTooSmall));
        assert_eq!(ProtocolDataUnitGenerationProcedure.generate(&mut [0u8; 13], &header_parameters(LargeFileFlag::SmallFile), &content), Err(ProcedureError::InvalidTransactionParameter));
        assert_eq!(ProtocolDataUnitGenerationProcedure.generate(&mut [0u8; 17], &header_parameters(LargeFileFlag::LargeFile), &content), Ok(17));
    }

    #[test]
    fn limits_segment_requests_to_buffer() {
        assert_eq!(ProtocolDataUnitGenerationProcedure.segment_requests_maximum(16, &header_parameters(LargeFileFlag::SmallFile)), 0);
        assert_eq!(ProtocolDataUnitGenerationProcedure.segment_requests_maximum(33, &header_parameters(LargeFileFlag::SmallFile)), 2);
        assert_eq!(ProtocolDataUnitGenerationProcedure.segment_requests_maximum(41, &header_parameters(LargeFileFlag::LargeFile)), 1);
    }
}
