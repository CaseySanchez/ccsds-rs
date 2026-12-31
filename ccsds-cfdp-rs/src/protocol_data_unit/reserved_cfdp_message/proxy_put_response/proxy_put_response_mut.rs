pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::ProxyPutResponseError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::PROXY_PUT_RESPONSE_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
pub struct ProxyPutResponseMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ProxyPutResponseMut<'a> {
    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ProxyPutResponseError> {
        if buffer.len() != PROXY_PUT_RESPONSE_LENGTH {
            return Err(ProxyPutResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_condition_code(&mut self, condition_code: ConditionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(condition_code) << 4);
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
    pub fn set_delivery_code(&mut self, delivery_code: DeliveryCode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1011) | (u8::from(delivery_code) << 2);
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
    pub fn set_file_status(&mut self, file_status: FileStatus) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1100) | u8::from(file_status);
    }

    /// CCSDS 727.0-B-5 - 6.2.5.2 Proxy Put Response
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::ProxyPutResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::proxy_put_response_mut::ProxyPutResponseMut;

    const OCTETS: [u8; 1] = [0x76];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let proxy_put_response = ProxyPutResponseMut::new(&mut buffer).unwrap();

        assert_eq!(proxy_put_response.buffer(), &OCTETS);
        assert_eq!(proxy_put_response.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(proxy_put_response.spare(), 0);
        assert_eq!(proxy_put_response.delivery_code(), DeliveryCode::DataIncomplete);
        assert_eq!(proxy_put_response.file_status(), FileStatus::RetainedInFilestoreSuccessfully);
        assert_eq!(proxy_put_response.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], ProxyPutResponseError); 1] = [
            (&mut [8], ProxyPutResponseError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyPutResponseMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyPutResponseMut::new(&mut [0u8; 0]).err(), Some(ProxyPutResponseError::InvalidLength));
        assert_eq!(ProxyPutResponseMut::new(&mut [0u8; 2]).err(), Some(ProxyPutResponseError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut proxy_put_response = ProxyPutResponseMut::new(&mut buffer).unwrap();

        proxy_put_response.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(proxy_put_response.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut proxy_put_response = ProxyPutResponseMut::new(&mut buffer).unwrap();

        proxy_put_response.set_condition_code(ConditionCode::NakLimitReached);
        proxy_put_response.set_delivery_code(DeliveryCode::DataIncomplete);
        proxy_put_response.set_file_status(FileStatus::RetainedInFilestoreSuccessfully);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = ProxyPutResponseMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
