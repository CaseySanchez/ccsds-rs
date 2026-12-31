pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FINISHED_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER;

/// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
pub struct Finished<'a> {
    buffer: &'a [u8],
}

impl<'a> Finished<'a> {
    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn new(buffer: &'a [u8]) -> Result<Self, FinishedError> {
        if buffer.len() < FINISHED_MINIMUM_LENGTH {
            return Err(FinishedError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn validate(&self) -> Result<(), FinishedError> {
        if self.spare() != 0 {
            return Err(FinishedError::InvalidSpare);
        }

        for type_length_value_object in self.type_length_value_objects() {
            if type_length_value_object.is_err() {
                return Err(FinishedError::InvalidLength);
            }
        }

        match self.fault_location() {
            Ok(_) => Ok(()),
            Err(finished_error) => Err(finished_error),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[0] & 0b0000_1000) >> 3;

        spare
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn delivery_code(&self) -> DeliveryCode {
        let mut delivery_code = 0u8;

        delivery_code |= (self.buffer[0] & 0b0000_0100) >> 2;

        match DeliveryCode::try_from(delivery_code) {
            Ok(delivery_code) => delivery_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn file_status(&self) -> FileStatus {
        let mut file_status = 0u8;

        file_status |= self.buffer[0] & 0b0000_0011;

        match FileStatus::try_from(file_status) {
            Ok(file_status) => file_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn type_length_value_objects(&self) -> TypeLengthValueObjects<'a> {
        TypeLengthValueObjects::new(&self.buffer[FINISHED_MINIMUM_LENGTH..])
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn fault_location(&self) -> Result<Option<EntityIdentifier<'a>>, FinishedError> {
        if matches!(self.condition_code(), ConditionCode::NoError | ConditionCode::UnsupportedChecksumType) {
            return Ok(None);
        }

        for type_length_value_object in self.type_length_value_objects() {
            match type_length_value_object {
                Ok(type_length_value_object) if type_length_value_object.type_field() == TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER => match EntityIdentifier::new(type_length_value_object.value()) {
                    Ok(fault_location) => return Ok(Some(fault_location)),
                    Err(_) => return Err(FinishedError::InvalidFaultLocation),
                },
                Ok(_) => {},
                Err(_) => return Err(FinishedError::InvalidLength),
            }
        }

        Err(FinishedError::InvalidFaultLocation)
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished::Finished;

    const OCTETS: [u8; 7] = [0x76, 0x01, 0x01, 0xAA, 0x06, 0x01, 0x09];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let finished = Finished::new(&buffer).unwrap();

        assert_eq!(finished.buffer(), &OCTETS);
        assert_eq!(finished.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(finished.spare(), 0);
        assert_eq!(finished.delivery_code(), DeliveryCode::DataIncomplete);
        assert_eq!(finished.file_status(), FileStatus::RetainedInFilestoreSuccessfully);
        assert_eq!(finished.type_length_value_objects().count(), 2);
        assert_eq!(finished.type_length_value_objects().next().unwrap().unwrap().value(), &[0xAA]);
        assert_eq!(finished.fault_location().unwrap().unwrap().value(), 9);
        assert_eq!(finished.validate(), Ok(()));
    }

    #[test]
    fn omits_fault_location_on_completion() {
        assert!(Finished::new(&[0x02]).unwrap().fault_location().unwrap().is_none());
        assert!(Finished::new(&[0xB2]).unwrap().fault_location().unwrap().is_none());
    }

    #[test]
    fn rejects_nonconforming_fields() {
        assert_eq!(Finished::new(&[0x08]).unwrap().validate(), Err(FinishedError::InvalidSpare));
        assert_eq!(Finished::new(&[0x00, 1, 5, 0]).unwrap().validate(), Err(FinishedError::InvalidLength));
        assert_eq!(Finished::new(&[0xF0]).unwrap().validate(), Err(FinishedError::InvalidFaultLocation));
        assert_eq!(Finished::new(&[0xF0, 6, 0]).unwrap().validate(), Err(FinishedError::InvalidFaultLocation));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(Finished::new(&[0u8; 0]).err(), Some(FinishedError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = Finished::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
