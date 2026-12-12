use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.5.3.4 MAPA.indication
pub struct MultiplexerAccessPointAccessIndication<'a> {
    pub multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub quality_of_service: Option<QualityOfService>,
    pub multiplexer_access_point_access_service_data_unit_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_access_indication = MultiplexerAccessPointAccessIndication { multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), quality_of_service: Some(QualityOfService::SequenceControlled), multiplexer_access_point_access_service_data_unit_loss_flag: Some(false), verification_status_code: None };

        assert_eq!(multiplexer_access_point_access_indication.multiplexer_access_point_access_service_data_unit.buffer, &BUFFER);
        assert_eq!(multiplexer_access_point_access_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_access_indication.quality_of_service, Some(QualityOfService::SequenceControlled));
        assert_eq!(multiplexer_access_point_access_indication.multiplexer_access_point_access_service_data_unit_loss_flag, Some(false));
        assert_eq!(multiplexer_access_point_access_indication.verification_status_code, None);
    }
}
