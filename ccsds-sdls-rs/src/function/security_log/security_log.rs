pub use crate::function::security_log::SecurityLogError;

use crate::function::security_log::EVENT_MESSAGE_FIELD_LENGTH_MAXIMUM;
use crate::function::security_log::EVENT_MESSAGE_FIELD_LENGTH_MINIMUM;
use crate::service::encode_unsigned;

/// CCSDS 355.1-B-1 - 3.4.3.3 Dump Log
pub struct SecurityLog<'b> {
    pub event_message_tag_length: usize,
    pub event_message_length_length: usize,
    buffer: &'b mut [u8],
    length: usize,
    number_of_events: u64,
}

impl<'b> SecurityLog<'b> {
    /// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
    pub fn new(event_message_tag_length: usize, event_message_length_length: usize, buffer: &'b mut [u8]) -> Result<Self, SecurityLogError> {
        if !(EVENT_MESSAGE_FIELD_LENGTH_MINIMUM..=EVENT_MESSAGE_FIELD_LENGTH_MAXIMUM).contains(&event_message_tag_length) {
            return Err(SecurityLogError::InvalidEventMessageTagLength);
        }

        if !(EVENT_MESSAGE_FIELD_LENGTH_MINIMUM..=EVENT_MESSAGE_FIELD_LENGTH_MAXIMUM).contains(&event_message_length_length) {
            return Err(SecurityLogError::InvalidEventMessageLengthLength);
        }

        Ok(Self {
            event_message_tag_length,
            event_message_length_length,
            buffer,
            length: 0,
            number_of_events: 0,
        })
    }

    /// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
    pub fn append(&mut self, event_message_tag: u64, event_message: &[u8]) -> Result<(), SecurityLogError> {
        let event_message_length_start = self.length + self.event_message_tag_length;
        let event_message_length_end = event_message_length_start + self.event_message_length_length;
        let event_message_start = event_message_length_end;
        let event_message_end = event_message_start + event_message.len();

        if event_message_end > self.buffer.len() {
            return Err(SecurityLogError::InsufficientRemainingSpace);
        }

        let event_message_tag_start = self.length;
        let event_message_tag_end = event_message_length_start;

        if encode_unsigned(event_message_tag, &mut self.buffer[event_message_tag_start..event_message_tag_end]).is_err() {
            return Err(SecurityLogError::InvalidEventMessageTag);
        }

        let event_message_length = event_message.len() as u64;

        if encode_unsigned(event_message_length, &mut self.buffer[event_message_length_start..event_message_length_end]).is_err() {
            return Err(SecurityLogError::InvalidEventMessageLength);
        }

        self.buffer[event_message_start..event_message_end].copy_from_slice(event_message);
        self.length = event_message_end;
        self.number_of_events += 1;

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 5.6.1.2.3.2 Log Status Reply PDU
    pub fn number_of_events(&self) -> u64 {
        self.number_of_events
    }

    /// CCSDS 355.1-B-1 - 5.6.1.2.3.2 Log Status Reply PDU
    pub fn remaining_space(&self) -> u64 {
        (self.buffer.len() - self.length) as u64
    }

    /// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
    pub fn security_event_messages(&self) -> &[u8] {
        &self.buffer[..self.length]
    }

    /// CCSDS 355.1-B-1 - 3.4.3.4 Erase Log
    pub fn erase(&mut self) {
        self.buffer.fill(0);
        self.length = 0;
        self.number_of_events = 0;
    }
}

#[cfg(test)]
mod test {
    use crate::function::security_log::SecurityLogError;
    use crate::function::security_log::security_log::SecurityLog;

    #[test]
    fn appends_dumps_and_erases_events() {
        let mut buffer = [0u8; 8];

        match SecurityLog::new(1, 2, &mut buffer) {
            Ok(mut security_log) => {
                assert_eq!(security_log.append(0x11, &[0xAA, 0xBB]), Ok(()));
                assert_eq!(security_log.number_of_events(), 1);
                assert_eq!(security_log.remaining_space(), 3);
                assert_eq!(security_log.security_event_messages(), &[0x11, 0x00, 0x02, 0xAA, 0xBB]);
                assert_eq!(security_log.append(0x12, &[0xCC]), Err(SecurityLogError::InsufficientRemainingSpace));
                assert_eq!(security_log.append(0x100, &[]), Err(SecurityLogError::InvalidEventMessageTag));
                security_log.erase();
                assert_eq!(security_log.number_of_events(), 0);
                assert_eq!(security_log.remaining_space(), 8);
                assert_eq!(security_log.security_event_messages(), &[]);
            },
            Err(security_log_error) => panic!("invalid security log: {:?}", security_log_error),
        }
    }

    #[test]
    fn rejects_invalid_field_lengths() {
        assert_eq!(SecurityLog::new(0, 1, &mut [0u8; 4]).err(), Some(SecurityLogError::InvalidEventMessageTagLength));
        assert_eq!(SecurityLog::new(1, 9, &mut [0u8; 4]).err(), Some(SecurityLogError::InvalidEventMessageLengthLength));
    }
}
