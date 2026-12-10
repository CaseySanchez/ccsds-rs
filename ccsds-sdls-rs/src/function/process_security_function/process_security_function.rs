pub use crate::function::CryptographicFunction;
pub use crate::function::process_security_function::ProcessSecurityFunctionError;
pub use crate::function::process_security_function::VerificationStatusCode;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
pub use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;

use crate::function::authentication_payload;
use crate::function::message_authentication_codes_match;
use crate::function::sequence_number_accepted;
use crate::function::sequence_number_octets;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::security_header::SecurityHeader;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_trailer::security_trailer::SecurityTrailer;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationServiceType;

/// CCSDS 355.0-B-2 - 3.3 Function at the Receiving End
pub struct ProcessSecurityFunction<'p, 'c, 's, Parameters: SpaceDataLinkSecurityParameters, Cryptography> {
    pub security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>,
    pub cryptographic_function: Cryptography,
    pub authentication_payload_buffer: &'s mut [u8],
}

impl<'p, 'c, 's, Parameters, Cryptography> ProcessSecurityFunction<'p, 'c, 's, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters,
    Cryptography: CryptographicFunction<Parameters>,
{
    /// CCSDS 355.0-B-2 - 3.3 Function at the Receiving End
    pub fn new(security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>, cryptographic_function: Cryptography, authentication_payload_buffer: &'s mut [u8]) -> Self {
        Self {
            security_association_data_base,
            cryptographic_function,
            authentication_payload_buffer,
        }
    }

    /// CCSDS 355.0-B-2 - 4.2.4 Receiving Procedures
    pub fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], ProcessSecurityFunctionError<Cryptography::Error>> {
        let security_parameter_index_start = security_header_start;
        let security_parameter_index_end = security_parameter_index_start + SECURITY_PARAMETER_INDEX_LENGTH;

        let security_parameter_index = match transfer_frame.get(security_parameter_index_start..security_parameter_index_end) {
            Some(security_parameter_index) => security_parameter_index,
            None => return Err(ProcessSecurityFunctionError::InvalidLength),
        };

        let mut received_security_parameter_index = 0u16;

        received_security_parameter_index |= (security_parameter_index[0] as u16) << 8;
        received_security_parameter_index |= security_parameter_index[1] as u16;

        let security_association = match self.security_association_data_base.security_association_mut(received_security_parameter_index) {
            Some(security_association) if security_association.active && security_association.security_association_context.iter().any(|context| context.matches(global_virtual_channel_identifier, global_multiplexer_access_point_identifier)) => security_association,
            Some(_) => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
            None => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
        };

        let security_header_lengths = security_association.security_header_lengths();
        let security_header_end = security_header_start + security_header_lengths.security_header_length();
        let transfer_frame_data_field_start = security_header_end;
        let security_trailer_end = transfer_frame.len();

        let security_trailer_start = match security_trailer_end.checked_sub(security_association.length_message_authentication_code) {
            Some(security_trailer_start) => security_trailer_start,
            None => return Err(ProcessSecurityFunctionError::InvalidLength),
        };

        let transfer_frame_data_field_end = security_trailer_start;

        if transfer_frame_data_field_start > transfer_frame_data_field_end {
            return Err(ProcessSecurityFunctionError::InvalidLength);
        }

        let mut initialization_vector = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];
        let initialization_vector_start = 0usize;
        let initialization_vector_end = initialization_vector_start + security_association.length_initialization_vector;
        let mut received_sequence_number = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];
        let received_sequence_number_start = 0usize;

        let (received_sequence_number_end, pad_length) = match SecurityHeader::new(&transfer_frame[security_header_start..security_header_end], security_header_lengths) {
            Ok(security_header) => {
                if let Err(security_header_error) = security_header.validate() {
                    return Err(ProcessSecurityFunctionError::SecurityHeaderError(security_header_error));
                }

                initialization_vector[initialization_vector_start..initialization_vector_end].copy_from_slice(security_header.initialization_vector());

                let sequence_number = if security_association.sequence_number_in_initialization_vector() {
                    security_header.initialization_vector()
                } else {
                    security_header.sequence_number()
                };

                let received_sequence_number_end = received_sequence_number_start + sequence_number.len();

                received_sequence_number[received_sequence_number_start..received_sequence_number_end].copy_from_slice(sequence_number);

                (received_sequence_number_end, security_header.pad_length())
            },
            Err(security_header_error) => return Err(ProcessSecurityFunctionError::SecurityHeaderError(security_header_error)),
        };

        let initialization_vector = &initialization_vector[initialization_vector_start..initialization_vector_end];
        let received_sequence_number = &received_sequence_number[received_sequence_number_start..received_sequence_number_end];
        let authenticated_encryption_with_associated_data = security_association.service_type == SecurityAssociationServiceType::AuthenticatedEncryption && self.cryptographic_function.authenticated_encryption_with_associated_data(security_association);

        if security_association.service_type.authentication() {
            let authentication_mask = match &security_association.authentication {
                Some(authentication) => authentication.authentication_mask,
                None => return Err(ProcessSecurityFunctionError::AuthenticationMaskTooShort),
            };

            let received_message_authentication_code = match SecurityTrailer::new(&transfer_frame[security_trailer_start..security_trailer_end]) {
                Ok(security_trailer) => security_trailer.message_authentication_code(),
                Err(security_trailer_error) => return Err(ProcessSecurityFunctionError::SecurityTrailerError(security_trailer_error)),
            };

            let verified = if authenticated_encryption_with_associated_data {
                let additional_authenticated_data_start = 0usize;
                let additional_authenticated_data_end = transfer_frame_data_field_start;

                let additional_authenticated_data = match authentication_payload(&transfer_frame[additional_authenticated_data_start..additional_authenticated_data_end], authentication_mask, self.authentication_payload_buffer) {
                    Ok(additional_authenticated_data) => additional_authenticated_data,
                    Err(authentication_payload_error) => return Err(ProcessSecurityFunctionError::from(authentication_payload_error)),
                };

                match self.cryptographic_function.verify_with_associated_data(security_association, initialization_vector, additional_authenticated_data, &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end], received_message_authentication_code) {
                    Ok(verified) => verified,
                    Err(cryptographic_function_error) => return Err(ProcessSecurityFunctionError::CryptographicFunctionError(cryptographic_function_error)),
                }
            } else {
                let authentication_payload_start = 0usize;
                let authentication_payload_end = transfer_frame_data_field_end;

                let authentication_payload = match authentication_payload(&transfer_frame[authentication_payload_start..authentication_payload_end], authentication_mask, self.authentication_payload_buffer) {
                    Ok(authentication_payload) => authentication_payload,
                    Err(authentication_payload_error) => return Err(ProcessSecurityFunctionError::from(authentication_payload_error)),
                };

                let mut computed_message_authentication_code = [0u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH];

                let computed_message_authentication_code_length = match self.cryptographic_function.compute_message_authentication_code(security_association, initialization_vector, authentication_payload, &mut computed_message_authentication_code) {
                    Ok(computed_message_authentication_code_length) => computed_message_authentication_code_length,
                    Err(cryptographic_function_error) => return Err(ProcessSecurityFunctionError::CryptographicFunctionError(cryptographic_function_error)),
                };

                if computed_message_authentication_code_length < received_message_authentication_code.len() || computed_message_authentication_code_length > MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH {
                    return Err(ProcessSecurityFunctionError::InvalidMessageAuthenticationCodeLength);
                }

                let truncated_message_authentication_code_start = 0usize;
                let truncated_message_authentication_code_end = truncated_message_authentication_code_start + received_message_authentication_code.len();

                message_authentication_codes_match(&computed_message_authentication_code[truncated_message_authentication_code_start..truncated_message_authentication_code_end], received_message_authentication_code)
            };

            if !verified {
                return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::MessageAuthenticationCodeVerificationFailure));
            }

            let sequence_number_in_initialization_vector = security_association.sequence_number_in_initialization_vector();
            let length_sequence_number = security_association.length_sequence_number;

            let accepted = match &security_association.authentication {
                Some(authentication) if sequence_number_in_initialization_vector => sequence_number_accepted(received_sequence_number, security_association.managed_initialization_vector(), authentication.sequence_window),
                Some(authentication) => {
                    let (managed_sequence_number, managed_sequence_number_start, managed_sequence_number_end) = sequence_number_octets(authentication.sequence_number, length_sequence_number);

                    sequence_number_accepted(received_sequence_number, &managed_sequence_number[managed_sequence_number_start..managed_sequence_number_end], authentication.sequence_window)
                },
                None => false,
            };

            if !accepted {
                return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure));
            }

            if sequence_number_in_initialization_vector {
                security_association.managed_initialization_vector_mut().copy_from_slice(received_sequence_number);
            } else if let Some(authentication) = &mut security_association.authentication {
                authentication.sequence_number = received_sequence_number.iter().fold(0u64, |sequence_number, octet| (sequence_number << 8) | u64::from(*octet));
            }
        }

        if security_association.service_type.encryption() {
            let result = if authenticated_encryption_with_associated_data {
                let (partial_transfer_frame, transfer_frame_remainder) = match transfer_frame.split_at_mut_checked(transfer_frame_data_field_start) {
                    Some(buffers) => buffers,
                    None => return Err(ProcessSecurityFunctionError::InvalidLength),
                };

                let authentication_mask = match &security_association.authentication {
                    Some(authentication) => authentication.authentication_mask,
                    None => return Err(ProcessSecurityFunctionError::AuthenticationMaskTooShort),
                };

                let additional_authenticated_data = match authentication_payload(partial_transfer_frame, authentication_mask, self.authentication_payload_buffer) {
                    Ok(additional_authenticated_data) => additional_authenticated_data,
                    Err(authentication_payload_error) => return Err(ProcessSecurityFunctionError::from(authentication_payload_error)),
                };

                let ciphertext_start = 0usize;
                let ciphertext_end = transfer_frame_data_field_end - transfer_frame_data_field_start;

                self.cryptographic_function.decrypt_with_associated_data(security_association, initialization_vector, additional_authenticated_data, &mut transfer_frame_remainder[ciphertext_start..ciphertext_end])
            } else {
                self.cryptographic_function.decrypt(security_association, initialization_vector, &mut transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end])
            };

            if let Err(cryptographic_function_error) = result {
                return Err(ProcessSecurityFunctionError::CryptographicFunctionError(cryptographic_function_error));
            }
        }

        let mut returned_transfer_frame_data_field_end = transfer_frame_data_field_end;

        if security_association.remove_fill_bytes {
            let fill_byte_count = usize::from(pad_length.unwrap_or(0));

            returned_transfer_frame_data_field_end = match transfer_frame_data_field_end.checked_sub(fill_byte_count) {
                Some(returned_transfer_frame_data_field_end) if returned_transfer_frame_data_field_end >= transfer_frame_data_field_start => returned_transfer_frame_data_field_end,
                Some(_) => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::PaddingError)),
                None => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::PaddingError)),
            };
        }

        Ok(&mut transfer_frame[transfer_frame_data_field_start..returned_transfer_frame_data_field_end])
    }
}
