pub use crate::protocol_data_unit::type_length_value_parameter::flow_label::FlowLabelError;

use crate::protocol_data_unit::type_length_value_parameter::flow_label::FLOW_LABEL_MAXIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
pub struct FlowLabel<'a> {
    buffer: &'a [u8],
}

impl<'a> FlowLabel<'a> {
    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn new(buffer: &'a [u8]) -> Result<Self, FlowLabelError> {
        if buffer.len() > FLOW_LABEL_MAXIMUM_LENGTH {
            return Err(FlowLabelError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::flow_label::FlowLabelError;
    use crate::protocol_data_unit::type_length_value_parameter::flow_label::flow_label::FlowLabel;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let flow_label = FlowLabel::new(&buffer).unwrap();

        assert_eq!(flow_label.buffer(), &OCTETS);

    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FlowLabel::new(&[0u8; 256]).err(), Some(FlowLabelError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = FlowLabel::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
