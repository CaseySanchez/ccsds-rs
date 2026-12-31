pub use crate::protocol_data_unit::type_length_value_parameter::flow_label::FlowLabelError;

use crate::protocol_data_unit::type_length_value_parameter::flow_label::FLOW_LABEL_MAXIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
pub struct FlowLabelMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FlowLabelMut<'a> {
    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FlowLabelError> {
        if buffer.len() > FLOW_LABEL_MAXIMUM_LENGTH {
            return Err(FlowLabelError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.5 Flow Label TLV
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::flow_label::FlowLabelError;
    use crate::protocol_data_unit::type_length_value_parameter::flow_label::flow_label_mut::FlowLabelMut;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let flow_label = FlowLabelMut::new(&mut buffer).unwrap();

        assert_eq!(flow_label.buffer(), &OCTETS);

    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FlowLabelMut::new(&mut [0u8; 256]).err(), Some(FlowLabelError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut flow_label = FlowLabelMut::new(&mut buffer).unwrap();

        flow_label.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(flow_label.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = FlowLabelMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
