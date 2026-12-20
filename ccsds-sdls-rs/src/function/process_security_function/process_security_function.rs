pub use crate::function::CryptographicFunction;
pub use crate::function::process_security_function::ProcessSecurityFunctionError;
pub use crate::function::process_security_function::VerificationStatusCode;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
pub use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;

use core::cell::RefCell;

use ccsds_skm_rs::function::key::CryptographicOperation;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;

use crate::function::authentication_payload;
use crate::function::message_authentication_codes_match;
use crate::function::sequence_number_accepted;
use crate::function::sequence_number_octets;
use crate::function::session_key;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
use crate::protocol_data_unit::frame_security_report::frame_security_report::FrameSecurityReport;
use crate::protocol_data_unit::frame_security_report::frame_security_report_mut::FrameSecurityReportMut;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::security_header::SecurityHeader;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_trailer::security_trailer::SecurityTrailer;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationServiceType;
use crate::service::security_association_management_service::SecurityAssociationState;

/// CCSDS 355.1-B-1 - 4.2.2.1.4 Frame Security Report
const FRAME_SECURITY_REPORT_INITIAL_VALUE: [u8; FRAME_SECURITY_REPORT_LENGTH] = [0b1100_0000, 0, 0, 0];

/// CCSDS 355.0-B-2 - 3.3 Function at the Receiving End
pub struct ProcessSecurityFunction<'p, 'c, 's, 'k, 'm, Parameters: SpaceDataLinkSecurityParameters, Cryptography> {
    pub security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>,
    pub key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>,
    pub cryptographic_function: Cryptography,
    pub authentication_payload_buffer: &'s mut [u8],
    pub frame_security_report: [u8; FRAME_SECURITY_REPORT_LENGTH],
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ProcessSecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters,
    Cryptography: CryptographicFunction<Parameters>,
{
    /// CCSDS 355.0-B-2 - 3.3 Function at the Receiving End
    pub fn new(security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>, key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>, cryptographic_function: Cryptography, authentication_payload_buffer: &'s mut [u8]) -> Self {
        Self {
            security_association_data_base,
            key_store,
            cryptographic_function,
            authentication_payload_buffer,
            frame_security_report: FRAME_SECURITY_REPORT_INITIAL_VALUE,
        }
    }

    /// CCSDS 355.1-B-1 - 4.2.2 Frame Security Report
    pub fn frame_security_report(&self) -> FrameSecurityReport<'_> {
        match FrameSecurityReport::new(&self.frame_security_report) {
            Ok(frame_security_report) => frame_security_report,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 3.4.3.6.2.3 Resetting the Alarm Flag of the Frame Security Report
    pub fn reset_alarm_flag(&mut self) {
        let mut frame_security_report = match FrameSecurityReportMut::new(&mut self.frame_security_report) {
            Ok(frame_security_report) => frame_security_report,
            Err(_) => unreachable!(),
        };

        frame_security_report.set_alarm_flag(false);
    }

    /// CCSDS 355.0-B-2 - 4.2.4 Receiving Procedures
    pub fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], ProcessSecurityFunctionError<Cryptography::Error>> {
        let result = self.process(transfer_frame, security_header_start, global_virtual_channel_identifier, global_multiplexer_access_point_identifier);

        let mut frame_security_report = match FrameSecurityReportMut::new(&mut self.frame_security_report) {
            Ok(frame_security_report) => frame_security_report,
            Err(_) => unreachable!(),
        };

        frame_security_report.set_bad_sequence_number_flag(matches!(result, Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure))));
        frame_security_report.set_bad_message_authentication_code_flag(matches!(result, Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::MessageAuthenticationCodeVerificationFailure))));
        frame_security_report.set_bad_security_association_flag(matches!(result, Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex))));

        if result.is_err() {
            frame_security_report.set_alarm_flag(true);
        }

        result
    }

    /// CCSDS 355.0-B-2 - 4.2.4 Receiving Procedures
    fn process<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], ProcessSecurityFunctionError<Cryptography::Error>> {
        let mut frame_security_report = match FrameSecurityReportMut::new(&mut self.frame_security_report) {
            Ok(frame_security_report) => frame_security_report,
            Err(_) => unreachable!(),
        };

        frame_security_report.set_sequence_number_value(0);

        let security_parameter_index_start = security_header_start;
        let security_parameter_index_end = security_parameter_index_start + SECURITY_PARAMETER_INDEX_LENGTH;

        let security_parameter_index = match transfer_frame.get(security_parameter_index_start..security_parameter_index_end) {
            Some(security_parameter_index) => security_parameter_index,
            None => return Err(ProcessSecurityFunctionError::InvalidLength),
        };

        let mut received_security_parameter_index = 0u16;

        received_security_parameter_index |= (security_parameter_index[0] as u16) << 8;
        received_security_parameter_index |= security_parameter_index[1] as u16;

        frame_security_report.set_last_security_parameter_index_used(received_security_parameter_index);

        if !self.security_association_data_base.applies(received_security_parameter_index, global_virtual_channel_identifier, global_multiplexer_access_point_identifier) {
            return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex));
        }

        let security_association = match self.security_association_data_base.security_association_mut(received_security_parameter_index) {
            Some(security_association) if security_association.state == SecurityAssociationState::Operational => security_association,
            Some(_) => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
            None => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
        };

        let key_store = match self.key_store.try_borrow() {
            Ok(key_store) => key_store,
            Err(_) => return Err(ProcessSecurityFunctionError::KeyStoreUnavailable),
        };

        let encryption_key = if security_association.service_type.encryption() {
            match session_key(&key_store, security_association.encryption_key(), CryptographicOperation::ProcessingOfAlreadyProtectedInformation) {
                Ok(encryption_key) => encryption_key,
                Err(_) => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
            }
        } else {
            &[]
        };

        let authentication_key = if security_association.service_type.authentication() {
            match session_key(&key_store, security_association.authentication_key(), CryptographicOperation::ProcessingOfAlreadyProtectedInformation) {
                Ok(authentication_key) => authentication_key,
                Err(_) => return Err(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)),
            }
        } else {
            &[]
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

        if security_association.service_type.authentication()
            && let Some(sequence_number_value) = received_sequence_number.last()
        {
            let mut frame_security_report = match FrameSecurityReportMut::new(&mut self.frame_security_report) {
                Ok(frame_security_report) => frame_security_report,
                Err(_) => unreachable!(),
            };

            frame_security_report.set_sequence_number_value(*sequence_number_value);
        }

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

                match self.cryptographic_function.verify_with_associated_data(security_association, authentication_key, initialization_vector, additional_authenticated_data, &transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end], received_message_authentication_code) {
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

                let computed_message_authentication_code_length = match self.cryptographic_function.compute_message_authentication_code(security_association, authentication_key, initialization_vector, authentication_payload, &mut computed_message_authentication_code) {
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

                self.cryptographic_function.decrypt_with_associated_data(security_association, authentication_key, initialization_vector, additional_authenticated_data, &mut transfer_frame_remainder[ciphertext_start..ciphertext_end])
            } else {
                self.cryptographic_function.decrypt(security_association, encryption_key, initialization_vector, &mut transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end])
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

#[cfg(test)]
mod test {
    use core::cell::RefCell;

    use ccsds_skm_rs::function::key::KeyType;
    use ccsds_skm_rs::function::key::SessionKeyPurpose;
    use ccsds_skm_rs::function::key::key::Key;
    use ccsds_skm_rs::function::key_store::key_store::KeyStore;
    use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
    use ccsds_skm_rs::service::key_activation::KeyActivationMessage;

    use crate::function::apply_security_function::apply_security_function::ApplySecurityFunction;
    use crate::function::process_security_function::ProcessSecurityFunctionError;
    use crate::function::process_security_function::VerificationStatusCode;
    use crate::function::process_security_function::process_security_function::ProcessSecurityFunction;
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::KEY_IDENTIFIERS;
    use crate::function::test::KEY_LENGTH;
    use crate::function::test::SECURITY_HEADER_START;
    use crate::function::test::TRANSFER_FRAME_DATA_FIELD;
    use crate::function::test::TRANSFER_FRAME_LENGTH;
    use crate::function::test::ToyCryptography;
    use crate::function::test::key_store_fixture;
    use crate::function::test::operational_data_base;
    use crate::function::test::transfer_frame;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn rejects_frames_failing_verification() {
        key_store_fixture!(key_store);

        let sending_security_association = security_association(1, SecurityAssociationServiceType::Authentication);
        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(security_association(1, SecurityAssociationServiceType::Authentication))];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(false), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(false), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;
        let mut sent_transfer_frames = [transfer_frame; 6];

        for sent_transfer_frame in sent_transfer_frames.iter_mut() {
            if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
                panic!("apply security failed: {:?}", apply_security_function_error);
            }
        }

        let [first, _, _, _, _, sixth] = &mut sent_transfer_frames;
        let mut tampered_transfer_frame = *first;
        let mut misdirected_transfer_frame = *first;
        let mut unknown_transfer_frame = *first;

        tampered_transfer_frame[transfer_frame_data_field_end - 1] ^= 0x01;
        unknown_transfer_frame[SECURITY_HEADER_START + 1] = 0x09;

        assert_eq!(process_security_function.process_security(&mut tampered_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::MessageAuthenticationCodeVerificationFailure)));
        assert_eq!(process_security_function.frame_security_report().buffer(), &[0b1100_1010, 0x00, 0x01, 0x01]);
        assert_eq!(process_security_function.process_security(&mut misdirected_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &8, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)));
        assert_eq!(process_security_function.frame_security_report().buffer(), &[0b1100_1001, 0x00, 0x01, 0x00]);
        assert_eq!(process_security_function.process_security(&mut unknown_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)));
        assert_eq!(process_security_function.process_security(&mut sixth[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure)));
        assert_eq!(process_security_function.frame_security_report().buffer(), &[0b1100_1100, 0x00, 0x01, 0x06]);
        assert!(process_security_function.process_security(&mut first[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).is_ok());
        assert_eq!(process_security_function.frame_security_report().buffer(), &[0b1100_1000, 0x00, 0x01, 0x01]);
        assert_eq!(process_security_function.frame_security_report().validate(), Ok(()));

        process_security_function.reset_alarm_flag();

        assert!(!process_security_function.frame_security_report().alarm_flag());
    }

    #[test]
    fn removes_fill_bytes_and_detects_padding_errors() {
        key_store_fixture!(key_store);

        let sending_security_association = security_association(1, SecurityAssociationServiceType::Encryption);
        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(security_association(1, SecurityAssociationServiceType::Encryption))];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(false), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(false), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;
        let mut padded_transfer_frame = transfer_frame;
        let mut overpadded_transfer_frame = transfer_frame;
        let unpadded_transfer_frame_data_field_start = 0usize;
        let unpadded_transfer_frame_data_field_end = TRANSFER_FRAME_DATA_FIELD.len() - 2;

        apply_security_function.cryptographic_function.fill_byte_count = 2;

        if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut padded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            panic!("apply security failed: {:?}", apply_security_function_error);
        }

        match process_security_function.process_security(&mut padded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            Ok(transfer_frame_data_field) => assert_eq!(transfer_frame_data_field, &TRANSFER_FRAME_DATA_FIELD[unpadded_transfer_frame_data_field_start..unpadded_transfer_frame_data_field_end]),
            Err(process_security_function_error) => panic!("process security failed: {:?}", process_security_function_error),
        }

        apply_security_function.cryptographic_function.fill_byte_count = 7;

        if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut overpadded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            panic!("apply security failed: {:?}", apply_security_function_error);
        }

        assert_eq!(process_security_function.process_security(&mut overpadded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::PaddingError)));
    }
}
