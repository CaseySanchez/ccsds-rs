pub use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFieldsError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
pub struct StoreAndForwardOverlayReportFixedFields<'a> {
    buffer: &'a [u8],
}

impl<'a> StoreAndForwardOverlayReportFixedFields<'a> {
    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn new(buffer: &'a [u8]) -> Result<Self, StoreAndForwardOverlayReportFixedFieldsError> {
        if buffer.len() != STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH {
            return Err(StoreAndForwardOverlayReportFixedFieldsError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn validate(&self) -> Result<(), StoreAndForwardOverlayReportFixedFieldsError> {
        if let Err(store_and_forward_overlay_report_fixed_fields_error) = self.report_code() {
            return Err(store_and_forward_overlay_report_fixed_fields_error);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn prior_waypoints_count(&self) -> u8 {
        let mut prior_waypoints_count = 0u8;

        prior_waypoints_count |= self.buffer[0];

        prior_waypoints_count
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn prior_waypoints_count_of_request(&self) -> u8 {
        let mut prior_waypoints_count_of_request = 0u8;

        prior_waypoints_count_of_request |= self.buffer[1];

        prior_waypoints_count_of_request
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn report_code(&self) -> Result<ReportCode, StoreAndForwardOverlayReportFixedFieldsError> {
        let mut report_code = 0u8;

        report_code |= self.buffer[2];

        match ReportCode::try_from(report_code) {
            Ok(report_code) => Ok(report_code),
            Err(_) => Err(StoreAndForwardOverlayReportFixedFieldsError::InvalidReportCode),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[3] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn direction(&self) -> ReportDirection {
        let mut direction = 0u8;

        direction |= (self.buffer[3] & 0b0000_1000) >> 3;

        match ReportDirection::try_from(direction) {
            Ok(direction) => direction,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn delivery_code(&self) -> DeliveryCode {
        let mut delivery_code = 0u8;

        delivery_code |= (self.buffer[3] & 0b0000_0100) >> 2;

        match DeliveryCode::try_from(delivery_code) {
            Ok(delivery_code) => delivery_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn file_status(&self) -> FileStatus {
        let mut file_status = 0u8;

        file_status |= self.buffer[3] & 0b0000_0011;

        match FileStatus::try_from(file_status) {
            Ok(file_status) => file_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFieldsError;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFields;

    const OCTETS: [u8; 4] = [0x01, 0x02, 0x05, 0x7E];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let store_and_forward_overlay_report_fixed_fields = StoreAndForwardOverlayReportFixedFields::new(&buffer).unwrap();

        assert_eq!(store_and_forward_overlay_report_fixed_fields.buffer(), &OCTETS);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.prior_waypoints_count(), 1);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.prior_waypoints_count_of_request(), 2);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.report_code(), Ok(ReportCode::FinalFileDeliveryTransactionFailed));
        assert_eq!(store_and_forward_overlay_report_fixed_fields.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.direction(), ReportDirection::TowardDestination);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.delivery_code(), DeliveryCode::DataIncomplete);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.file_status(), FileStatus::RetainedInFilestoreSuccessfully);
        assert_eq!(store_and_forward_overlay_report_fixed_fields.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], StoreAndForwardOverlayReportFixedFieldsError); 2] = [
            (&[0, 0, 0, 0], StoreAndForwardOverlayReportFixedFieldsError::InvalidReportCode),
            (&[0, 0, 8, 0], StoreAndForwardOverlayReportFixedFieldsError::InvalidReportCode),
        ];

        for (buffer, expected) in cases {
            assert_eq!(StoreAndForwardOverlayReportFixedFields::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(StoreAndForwardOverlayReportFixedFields::new(&[0u8; 0]).err(), Some(StoreAndForwardOverlayReportFixedFieldsError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayReportFixedFields::new(&[0u8; 3]).err(), Some(StoreAndForwardOverlayReportFixedFieldsError::InvalidLength));
        assert_eq!(StoreAndForwardOverlayReportFixedFields::new(&[0u8; 5]).err(), Some(StoreAndForwardOverlayReportFixedFieldsError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = StoreAndForwardOverlayReportFixedFields::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
