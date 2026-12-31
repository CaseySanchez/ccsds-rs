pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::ProxyClosureRequestError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::PROXY_CLOSURE_REQUEST_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
pub struct ProxyClosureRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> ProxyClosureRequest<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProxyClosureRequestError> {
        if buffer.len() != PROXY_CLOSURE_REQUEST_LENGTH {
            return Err(ProxyClosureRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.9 Proxy Closure Request
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::ProxyClosureRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::proxy_closure_request::ProxyClosureRequest;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let proxy_closure_request = ProxyClosureRequest::new(&buffer).unwrap();

        assert_eq!(proxy_closure_request.buffer(), &OCTETS);
        assert_eq!(proxy_closure_request.spare(), 0);
        assert_eq!(proxy_closure_request.closure_requested(), ClosureRequested::Requested);
        assert_eq!(proxy_closure_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], ProxyClosureRequestError); 1] = [
            (&[2], ProxyClosureRequestError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyClosureRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyClosureRequest::new(&[0u8; 0]).err(), Some(ProxyClosureRequestError::InvalidLength));
        assert_eq!(ProxyClosureRequest::new(&[0u8; 2]).err(), Some(ProxyClosureRequestError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = ProxyClosureRequest::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
