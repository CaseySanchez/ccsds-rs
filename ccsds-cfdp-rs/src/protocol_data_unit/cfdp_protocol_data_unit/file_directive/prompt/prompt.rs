pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PROMPT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;

/// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
pub struct Prompt<'a> {
    buffer: &'a [u8],
}

impl<'a> Prompt<'a> {
    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn new(buffer: &'a [u8]) -> Result<Self, PromptError> {
        if buffer.len() != PROMPT_LENGTH {
            return Err(PromptError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn response_required(&self) -> ResponseRequired {
        let mut response_required = 0u8;

        response_required |= (self.buffer[0] & 0b1000_0000) >> 7;

        match ResponseRequired::try_from(response_required) {
            Ok(response_required) => response_required,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt::Prompt;

    const OCTETS: [u8; 1] = [0x80];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let prompt = Prompt::new(&buffer).unwrap();

        assert_eq!(prompt.buffer(), &OCTETS);
        assert_eq!(prompt.response_required(), ResponseRequired::KeepAlive);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(Prompt::new(&[0u8; 0]).err(), Some(PromptError::InvalidLength));
        assert_eq!(Prompt::new(&[0u8; 2]).err(), Some(PromptError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = Prompt::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
