pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::ProxyTransmissionModeError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::PROXY_TRANSMISSION_MODE_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
pub struct ProxyTransmissionModeMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ProxyTransmissionModeMut<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ProxyTransmissionModeError> {
        if buffer.len() != PROXY_TRANSMISSION_MODE_LENGTH {
            return Err(ProxyTransmissionModeError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn validate(&self) -> Result<(), ProxyTransmissionModeError> {
        if self.spare() != 0 {
            return Err(ProxyTransmissionModeError::InvalidSpare);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[0] & 0b1111_1110) >> 1;

        spare
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn transmission_mode(&self) -> TransmissionMode {
        let mut transmission_mode = 0u8;

        transmission_mode |= self.buffer[0] & 0b0000_0001;

        match TransmissionMode::try_from(transmission_mode) {
            Ok(transmission_mode) => transmission_mode,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn set_transmission_mode(&mut self, transmission_mode: TransmissionMode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(transmission_mode);
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::ProxyTransmissionModeError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::proxy_transmission_mode_mut::ProxyTransmissionModeMut;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let proxy_transmission_mode = ProxyTransmissionModeMut::new(&mut buffer).unwrap();

        assert_eq!(proxy_transmission_mode.buffer(), &OCTETS);
        assert_eq!(proxy_transmission_mode.spare(), 0);
        assert_eq!(proxy_transmission_mode.transmission_mode(), TransmissionMode::Unacknowledged);
        assert_eq!(proxy_transmission_mode.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], ProxyTransmissionModeError); 1] = [
            (&mut [2], ProxyTransmissionModeError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyTransmissionModeMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyTransmissionModeMut::new(&mut [0u8; 0]).err(), Some(ProxyTransmissionModeError::InvalidLength));
        assert_eq!(ProxyTransmissionModeMut::new(&mut [0u8; 2]).err(), Some(ProxyTransmissionModeError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut proxy_transmission_mode = ProxyTransmissionModeMut::new(&mut buffer).unwrap();

        proxy_transmission_mode.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(proxy_transmission_mode.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut proxy_transmission_mode = ProxyTransmissionModeMut::new(&mut buffer).unwrap();

        proxy_transmission_mode.set_transmission_mode(TransmissionMode::Unacknowledged);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = ProxyTransmissionModeMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
