pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::ProxyPutResponseError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::PROXY_PUT_RESPONSE_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
pub struct ProxyPutResponse<'a> {
    buffer: &'a [u8],
}

impl<'a> ProxyPutResponse<'a> {
    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProxyPutResponseError> {
        if buffer.len() != PROXY_PUT_RESPONSE_LENGTH {
            return Err(ProxyPutResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn validate(&self) -> Result<(), ProxyPutResponseError> {
        if self.spare() != 0 {
            return Err(ProxyPutResponseError::InvalidSpare);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[0] & 0b0000_1000) >> 3;

        spare
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn delivery_code(&self) -> DeliveryCode {
        let mut delivery_code = 0u8;

        delivery_code |= (self.buffer[0] & 0b0000_0100) >> 2;

        match DeliveryCode::try_from(delivery_code) {
            Ok(delivery_code) => delivery_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn file_status(&self) -> FileStatus {
        let mut file_status = 0u8;

        file_status |= self.buffer[0] & 0b0000_0011;

        match FileStatus::try_from(file_status) {
            Ok(file_status) => file_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::ProxyPutResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::proxy_put_response::ProxyPutResponse;

    const OCTETS: [u8; 1] = [0x76];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let proxy_put_response = ProxyPutResponse::new(&buffer).unwrap();

        assert_eq!(proxy_put_response.buffer(), &OCTETS);
        assert_eq!(proxy_put_response.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(proxy_put_response.spare(), 0);
        assert_eq!(proxy_put_response.delivery_code(), DeliveryCode::DataIncomplete);
        assert_eq!(proxy_put_response.file_status(), FileStatus::RetainedInFilestoreSuccessfully);
        assert_eq!(proxy_put_response.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], ProxyPutResponseError); 1] = [
            (&[8], ProxyPutResponseError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyPutResponse::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyPutResponse::new(&[0u8; 0]).err(), Some(ProxyPutResponseError::InvalidLength));
        assert_eq!(ProxyPutResponse::new(&[0u8; 2]).err(), Some(ProxyPutResponseError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = ProxyPutResponse::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
