pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DIRECTIVE_CODE_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterFieldMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment_mut::AcknowledgmentMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file::EndOfFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file_mut::EndOfFileMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished::Finished;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished_mut::FinishedMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive::KeepAlive;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive_mut::KeepAliveMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata_mut::MetadataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment::NegativeAcknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment_mut::NegativeAcknowledgmentMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt::Prompt;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt_mut::PromptMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

/// CCSDS 727.0-B-5 - 5.2.1 General
pub struct FileDirectiveMut<'a> {
    buffer: &'a mut [u8],
    large_file_flag: LargeFileFlag,
}

impl<'a> FileDirectiveMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn new(buffer: &'a mut [u8], large_file_flag: LargeFileFlag) -> Result<Self, FileDirectiveError> {
        if buffer.len() < DIRECTIVE_CODE_LENGTH {
            return Err(FileDirectiveError::InvalidLength);
        }

        Ok(Self {
            buffer,
            large_file_flag,
        })
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn validate(&self) -> Result<(), FileDirectiveError> {
        match self.directive_parameter_field() {
            Ok(DirectiveParameterField::EndOfFile(end_of_file)) => match end_of_file.validate() {
                Ok(()) => Ok(()),
                Err(end_of_file_error) => Err(FileDirectiveError::EndOfFileError(end_of_file_error)),
            },
            Ok(DirectiveParameterField::Finished(finished)) => match finished.validate() {
                Ok(()) => Ok(()),
                Err(finished_error) => Err(FileDirectiveError::FinishedError(finished_error)),
            },
            Ok(DirectiveParameterField::Acknowledgment(acknowledgment)) => match acknowledgment.validate() {
                Ok(()) => Ok(()),
                Err(acknowledgment_error) => Err(FileDirectiveError::AcknowledgmentError(acknowledgment_error)),
            },
            Ok(DirectiveParameterField::Metadata(metadata)) => match metadata.validate() {
                Ok(()) => Ok(()),
                Err(metadata_error) => Err(FileDirectiveError::MetadataError(metadata_error)),
            },
            Ok(DirectiveParameterField::NegativeAcknowledgment(_)) => Ok(()),
            Ok(DirectiveParameterField::Prompt(_)) => Ok(()),
            Ok(DirectiveParameterField::KeepAlive(_)) => Ok(()),
            Err(file_directive_error) => Err(file_directive_error),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn directive_code(&self) -> Result<DirectiveCode, FileDirectiveError> {
        let mut directive_code = 0u8;

        directive_code |= self.buffer[0];

        match DirectiveCode::try_from(directive_code) {
            Ok(directive_code) => Ok(directive_code),
            Err(_) => Err(FileDirectiveError::InvalidDirectiveCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn set_directive_code(&mut self, directive_code: DirectiveCode) {
        self.buffer[0] = u8::from(directive_code);
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn directive_parameter_field(&self) -> Result<DirectiveParameterField<'_>, FileDirectiveError> {
        let directive_code = match self.directive_code() {
            Ok(directive_code) => directive_code,
            Err(file_directive_error) => return Err(file_directive_error),
        };

        let directive_parameter_field = &self.buffer[DIRECTIVE_CODE_LENGTH..];

        match directive_code {
            DirectiveCode::EndOfFile => match EndOfFile::new(directive_parameter_field, self.large_file_flag) {
                Ok(end_of_file) => Ok(DirectiveParameterField::EndOfFile(end_of_file)),
                Err(end_of_file_error) => Err(FileDirectiveError::EndOfFileError(end_of_file_error)),
            },
            DirectiveCode::Finished => match Finished::new(directive_parameter_field) {
                Ok(finished) => Ok(DirectiveParameterField::Finished(finished)),
                Err(finished_error) => Err(FileDirectiveError::FinishedError(finished_error)),
            },
            DirectiveCode::Acknowledgment => match Acknowledgment::new(directive_parameter_field) {
                Ok(acknowledgment) => Ok(DirectiveParameterField::Acknowledgment(acknowledgment)),
                Err(acknowledgment_error) => Err(FileDirectiveError::AcknowledgmentError(acknowledgment_error)),
            },
            DirectiveCode::Metadata => match Metadata::new(directive_parameter_field, self.large_file_flag) {
                Ok(metadata) => Ok(DirectiveParameterField::Metadata(metadata)),
                Err(metadata_error) => Err(FileDirectiveError::MetadataError(metadata_error)),
            },
            DirectiveCode::NegativeAcknowledgment => match NegativeAcknowledgment::new(directive_parameter_field, self.large_file_flag) {
                Ok(negative_acknowledgment) => Ok(DirectiveParameterField::NegativeAcknowledgment(negative_acknowledgment)),
                Err(negative_acknowledgment_error) => Err(FileDirectiveError::NegativeAcknowledgmentError(negative_acknowledgment_error)),
            },
            DirectiveCode::Prompt => match Prompt::new(directive_parameter_field) {
                Ok(prompt) => Ok(DirectiveParameterField::Prompt(prompt)),
                Err(prompt_error) => Err(FileDirectiveError::PromptError(prompt_error)),
            },
            DirectiveCode::KeepAlive => match KeepAlive::new(directive_parameter_field, self.large_file_flag) {
                Ok(keep_alive) => Ok(DirectiveParameterField::KeepAlive(keep_alive)),
                Err(keep_alive_error) => Err(FileDirectiveError::KeepAliveError(keep_alive_error)),
            },
            DirectiveCode::Reserved(_) => Err(FileDirectiveError::InvalidDirectiveCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn directive_parameter_field_mut(&mut self) -> Result<DirectiveParameterFieldMut<'_>, FileDirectiveError> {
        let directive_code = match self.directive_code() {
            Ok(directive_code) => directive_code,
            Err(file_directive_error) => return Err(file_directive_error),
        };

        let directive_parameter_field = &mut self.buffer[DIRECTIVE_CODE_LENGTH..];

        match directive_code {
            DirectiveCode::EndOfFile => match EndOfFileMut::new(directive_parameter_field, self.large_file_flag) {
                Ok(end_of_file) => Ok(DirectiveParameterFieldMut::EndOfFile(end_of_file)),
                Err(end_of_file_error) => Err(FileDirectiveError::EndOfFileError(end_of_file_error)),
            },
            DirectiveCode::Finished => match FinishedMut::new(directive_parameter_field) {
                Ok(finished) => Ok(DirectiveParameterFieldMut::Finished(finished)),
                Err(finished_error) => Err(FileDirectiveError::FinishedError(finished_error)),
            },
            DirectiveCode::Acknowledgment => match AcknowledgmentMut::new(directive_parameter_field) {
                Ok(acknowledgment) => Ok(DirectiveParameterFieldMut::Acknowledgment(acknowledgment)),
                Err(acknowledgment_error) => Err(FileDirectiveError::AcknowledgmentError(acknowledgment_error)),
            },
            DirectiveCode::Metadata => match MetadataMut::new(directive_parameter_field, self.large_file_flag) {
                Ok(metadata) => Ok(DirectiveParameterFieldMut::Metadata(metadata)),
                Err(metadata_error) => Err(FileDirectiveError::MetadataError(metadata_error)),
            },
            DirectiveCode::NegativeAcknowledgment => match NegativeAcknowledgmentMut::new(directive_parameter_field, self.large_file_flag) {
                Ok(negative_acknowledgment) => Ok(DirectiveParameterFieldMut::NegativeAcknowledgment(negative_acknowledgment)),
                Err(negative_acknowledgment_error) => Err(FileDirectiveError::NegativeAcknowledgmentError(negative_acknowledgment_error)),
            },
            DirectiveCode::Prompt => match PromptMut::new(directive_parameter_field) {
                Ok(prompt) => Ok(DirectiveParameterFieldMut::Prompt(prompt)),
                Err(prompt_error) => Err(FileDirectiveError::PromptError(prompt_error)),
            },
            DirectiveCode::KeepAlive => match KeepAliveMut::new(directive_parameter_field, self.large_file_flag) {
                Ok(keep_alive) => Ok(DirectiveParameterFieldMut::KeepAlive(keep_alive)),
                Err(keep_alive_error) => Err(FileDirectiveError::KeepAliveError(keep_alive_error)),
            },
            DirectiveCode::Reserved(_) => Err(FileDirectiveError::InvalidDirectiveCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterFieldMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive_mut::FileDirectiveMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::NegativeAcknowledgmentError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 2] = [0x09, 0x80];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let file_directive = FileDirectiveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(file_directive.buffer(), &OCTETS);
        assert_eq!(file_directive.directive_code(), Ok(DirectiveCode::Prompt));

        match file_directive.directive_parameter_field() {
            Ok(DirectiveParameterField::Prompt(prompt)) => assert_eq!(prompt.response_required(), ResponseRequired::KeepAlive),
            _ => panic!("missing prompt"),
        }

        assert_eq!(file_directive.validate(), Ok(()));
    }

    #[test]
    fn views_each_directive() {
        let cases: [(&mut [u8], Result<(), FileDirectiveError>); 13] = [
            (&mut [0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&mut [0x05, 0x02], Ok(())),
            (&mut [0x06, 0x40, 0x01], Ok(())),
            (&mut [0x07, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&mut [0x08, 0, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&mut [0x0C, 0, 0, 0, 0], Ok(())),
            (&mut [0x04], Err(FileDirectiveError::EndOfFileError(EndOfFileError::InvalidLength))),
            (&mut [0x05], Err(FileDirectiveError::FinishedError(FinishedError::InvalidLength))),
            (&mut [0x06, 0x40, 0x04], Err(FileDirectiveError::AcknowledgmentError(AcknowledgmentError::InvalidSpare))),
            (&mut [0x07], Err(FileDirectiveError::MetadataError(MetadataError::InvalidLength))),
            (&mut [0x08], Err(FileDirectiveError::NegativeAcknowledgmentError(NegativeAcknowledgmentError::InvalidLength))),
            (&mut [0x09], Err(FileDirectiveError::PromptError(PromptError::InvalidLength))),
            (&mut [0x0C], Err(FileDirectiveError::KeepAliveError(KeepAliveError::InvalidLength))),
        ];

        for (buffer, expected) in cases {
            assert_eq!(FileDirectiveMut::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), expected);
        }
    }

    #[test]
    fn rejects_reserved_and_undefined_directive_codes() {
        assert_eq!(FileDirectiveMut::new(&mut [0x03], LargeFileFlag::SmallFile).unwrap().directive_code(), Ok(DirectiveCode::Reserved(0x03)));
        assert_eq!(FileDirectiveMut::new(&mut [0xFF], LargeFileFlag::SmallFile).unwrap().directive_code(), Ok(DirectiveCode::Reserved(0xFF)));
        assert_eq!(FileDirectiveMut::new(&mut [0x03], LargeFileFlag::SmallFile).unwrap().validate(), Err(FileDirectiveError::InvalidDirectiveCode));
        assert_eq!(FileDirectiveMut::new(&mut [0x0A], LargeFileFlag::SmallFile).unwrap().directive_code(), Err(FileDirectiveError::InvalidDirectiveCode));
        assert_eq!(FileDirectiveMut::new(&mut [0x0B], LargeFileFlag::SmallFile).unwrap().directive_code(), Err(FileDirectiveError::InvalidDirectiveCode));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileDirectiveMut::new(&mut [0u8; 0], LargeFileFlag::SmallFile).err(), Some(FileDirectiveError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut file_directive = FileDirectiveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        file_directive.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(file_directive.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 2];
        let mut file_directive = FileDirectiveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        file_directive.set_directive_code(DirectiveCode::Prompt);

        match file_directive.directive_parameter_field_mut() {
            Ok(DirectiveParameterFieldMut::Prompt(mut prompt)) => prompt.set_response_required(ResponseRequired::KeepAlive),
            _ => panic!("missing prompt"),
        }
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = FileDirectiveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
