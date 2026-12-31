pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DIRECTIVE_CODE_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file::EndOfFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished::Finished;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive::KeepAlive;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment::NegativeAcknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt::Prompt;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

/// CCSDS 727.0-B-5 - 5.2.1 General
pub struct FileDirective<'a> {
    buffer: &'a [u8],
    large_file_flag: LargeFileFlag,
}

impl<'a> FileDirective<'a> {
    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn new(buffer: &'a [u8], large_file_flag: LargeFileFlag) -> Result<Self, FileDirectiveError> {
        if buffer.len() < DIRECTIVE_CODE_LENGTH {
            return Err(FileDirectiveError::InvalidLength);
        }

        Ok(Self {
            buffer,
            large_file_flag,
        })
    }

    /// CCSDS 727.0-B-5 - 5.2.1 General
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn directive_parameter_field(&self) -> Result<DirectiveParameterField<'a>, FileDirectiveError> {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive::FileDirective;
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
        let buffer = OCTETS;
        let file_directive = FileDirective::new(&buffer, LargeFileFlag::SmallFile).unwrap();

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
        let cases: [(&[u8], Result<(), FileDirectiveError>); 13] = [
            (&[0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&[0x05, 0x02], Ok(())),
            (&[0x06, 0x40, 0x01], Ok(())),
            (&[0x07, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&[0x08, 0, 0, 0, 0, 0, 0, 0, 0], Ok(())),
            (&[0x0C, 0, 0, 0, 0], Ok(())),
            (&[0x04], Err(FileDirectiveError::EndOfFileError(EndOfFileError::InvalidLength))),
            (&[0x05], Err(FileDirectiveError::FinishedError(FinishedError::InvalidLength))),
            (&[0x06, 0x40, 0x04], Err(FileDirectiveError::AcknowledgmentError(AcknowledgmentError::InvalidSpare))),
            (&[0x07], Err(FileDirectiveError::MetadataError(MetadataError::InvalidLength))),
            (&[0x08], Err(FileDirectiveError::NegativeAcknowledgmentError(NegativeAcknowledgmentError::InvalidLength))),
            (&[0x09], Err(FileDirectiveError::PromptError(PromptError::InvalidLength))),
            (&[0x0C], Err(FileDirectiveError::KeepAliveError(KeepAliveError::InvalidLength))),
        ];

        for (buffer, expected) in cases {
            assert_eq!(FileDirective::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), expected);
        }
    }

    #[test]
    fn rejects_reserved_and_undefined_directive_codes() {
        assert_eq!(FileDirective::new(&[0x03], LargeFileFlag::SmallFile).unwrap().directive_code(), Ok(DirectiveCode::Reserved(0x03)));
        assert_eq!(FileDirective::new(&[0xFF], LargeFileFlag::SmallFile).unwrap().directive_code(), Ok(DirectiveCode::Reserved(0xFF)));
        assert_eq!(FileDirective::new(&[0x03], LargeFileFlag::SmallFile).unwrap().validate(), Err(FileDirectiveError::InvalidDirectiveCode));
        assert_eq!(FileDirective::new(&[0x0A], LargeFileFlag::SmallFile).unwrap().directive_code(), Err(FileDirectiveError::InvalidDirectiveCode));
        assert_eq!(FileDirective::new(&[0x0B], LargeFileFlag::SmallFile).unwrap().directive_code(), Err(FileDirectiveError::InvalidDirectiveCode));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileDirective::new(&[0u8; 0], LargeFileFlag::SmallFile).err(), Some(FileDirectiveError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = FileDirective::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
