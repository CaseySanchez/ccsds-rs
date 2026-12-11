use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::LINEAR_FEEDBACK_SHIFT_REGISTER_SEED;

/// CCSDS 132.0-B-3 - 4.1.4.6.2 OID Transfer Frame Data Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearFeedbackShiftRegister {
    state: u32,
}

impl Default for LinearFeedbackShiftRegister {
    /// CCSDS 132.0-B-3 - 4.1.4.6.2.1 Fibonacci Form
    fn default() -> Self {
        Self::new()
    }
}

impl LinearFeedbackShiftRegister {
    /// CCSDS 132.0-B-3 - 4.1.4.6.2.1 Fibonacci Form
    pub fn new() -> Self {
        Self { state: LINEAR_FEEDBACK_SHIFT_REGISTER_SEED }
    }

    /// CCSDS 132.0-B-3 - 4.1.4.6.2 OID Transfer Frame Data Field
    pub fn generate(&mut self, buffer: &mut [u8]) {
        for octet in buffer.iter_mut() {
            let mut idle_data = 0u8;

            for _ in 0..8 {
                let mut output = 0u32;

                output |= self.state >> 31;

                let mut feedback = 0u32;

                feedback |= (self.state >> 31) ^ (self.state >> 21) ^ (self.state >> 1) ^ self.state;

                self.state = (self.state << 1) | (feedback & 1);
                idle_data = (idle_data << 1) | (output as u8);
            }

            *octet = idle_data;
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::linear_feedback_shift_register::LinearFeedbackShiftRegister;

    #[test]
    fn generates_idle_data_pattern() {
        let mut linear_feedback_shift_register = LinearFeedbackShiftRegister::new();
        let mut first = [0u8; 10];
        let mut second = [0u8; 10];

        linear_feedback_shift_register.generate(&mut first);
        linear_feedback_shift_register.generate(&mut second);

        assert_eq!(first, [0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61, 0x45, 0x1F]);
        assert_eq!(second, [0x11, 0xF1, 0x97, 0x16, 0x72, 0x3C, 0xBE, 0x7E, 0x00, 0xB1]);
    }
}
