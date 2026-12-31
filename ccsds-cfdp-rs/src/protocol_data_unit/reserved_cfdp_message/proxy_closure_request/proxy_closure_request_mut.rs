pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::ProxyClosureRequestError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::PROXY_CLOSURE_REQUEST_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
pub struct ProxyClosureRequestMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ProxyClosureRequestMut<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ProxyClosureRequestError> {
        if buffer.len() != PROXY_CLOSURE_REQUEST_LENGTH {
            return Err(ProxyClosureRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn validate(&self) -> Result<(), ProxyClosureRequestError> {
        if self.spare() != 0 {
            return Err(ProxyClosureRequestError::InvalidSpare);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[0] & 0b1111_1110) >> 1;

        spare
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn closure_requested(&self) -> ClosureRequested {
        let mut closure_requested = 0u8;

        closure_requested |= self.buffer[0] & 0b0000_0001;

        match ClosureRequested::try_from(closure_requested) {
            Ok(closure_requested) => closure_requested,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn set_closure_requested(&mut self, closure_requested: ClosureRequested) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(closure_requested);
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::ProxyClosureRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::proxy_closure_request_mut::ProxyClosureRequestMut;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let proxy_closure_request = ProxyClosureRequestMut::new(&mut buffer).unwrap();

        assert_eq!(proxy_closure_request.buffer(), &OCTETS);
        assert_eq!(proxy_closure_request.spare(), 0);
        assert_eq!(proxy_closure_request.closure_requested(), ClosureRequested::Requested);
        assert_eq!(proxy_closure_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], ProxyClosureRequestError); 1] = [
            (&mut [2], ProxyClosureRequestError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyClosureRequestMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyClosureRequestMut::new(&mut [0u8; 0]).err(), Some(ProxyClosureRequestError::InvalidLength));
        assert_eq!(ProxyClosureRequestMut::new(&mut [0u8; 2]).err(), Some(ProxyClosureRequestError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut proxy_closure_request = ProxyClosureRequestMut::new(&mut buffer).unwrap();

        proxy_closure_request.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(proxy_closure_request.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut proxy_closure_request = ProxyClosureRequestMut::new(&mut buffer).unwrap();

        proxy_closure_request.set_closure_requested(ClosureRequested::Requested);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = ProxyClosureRequestMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
