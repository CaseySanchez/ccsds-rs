pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::ProxyTransmissionModeError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::PROXY_TRANSMISSION_MODE_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
pub struct ProxyTransmissionMode<'a> {
    buffer: &'a [u8],
}

impl<'a> ProxyTransmissionMode<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProxyTransmissionModeError> {
        if buffer.len() != PROXY_TRANSMISSION_MODE_LENGTH {
            return Err(ProxyTransmissionModeError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.6 Proxy Transmission Mode
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::ProxyTransmissionModeError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::proxy_transmission_mode::ProxyTransmissionMode;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let proxy_transmission_mode = ProxyTransmissionMode::new(&buffer).unwrap();

        assert_eq!(proxy_transmission_mode.buffer(), &OCTETS);
        assert_eq!(proxy_transmission_mode.spare(), 0);
        assert_eq!(proxy_transmission_mode.transmission_mode(), TransmissionMode::Unacknowledged);
        assert_eq!(proxy_transmission_mode.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], ProxyTransmissionModeError); 1] = [
            (&[2], ProxyTransmissionModeError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyTransmissionMode::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyTransmissionMode::new(&[0u8; 0]).err(), Some(ProxyTransmissionModeError::InvalidLength));
        assert_eq!(ProxyTransmissionMode::new(&[0u8; 2]).err(), Some(ProxyTransmissionModeError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = ProxyTransmissionMode::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
