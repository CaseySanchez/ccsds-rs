pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PROMPT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;

/// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
pub struct PromptMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PromptMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PromptError> {
        if buffer.len() != PROMPT_LENGTH {
            return Err(PromptError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_response_required(&mut self, response_required: ResponseRequired) {
        self.buffer[0] = (self.buffer[0] & 0b0111_1111) | (u8::from(response_required) << 7);
    }

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt_mut::PromptMut;

    const OCTETS: [u8; 1] = [0x80];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let prompt = PromptMut::new(&mut buffer).unwrap();

        assert_eq!(prompt.buffer(), &OCTETS);
        assert_eq!(prompt.response_required(), ResponseRequired::KeepAlive);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(PromptMut::new(&mut [0u8; 0]).err(), Some(PromptError::InvalidLength));
        assert_eq!(PromptMut::new(&mut [0u8; 2]).err(), Some(PromptError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut prompt = PromptMut::new(&mut buffer).unwrap();

        prompt.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(prompt.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut prompt = PromptMut::new(&mut buffer).unwrap();

        prompt.set_response_required(ResponseRequired::KeepAlive);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = PromptMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
