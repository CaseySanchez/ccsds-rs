pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FINISHED_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER;

/// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
pub struct FinishedMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FinishedMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FinishedError> {
        if buffer.len() < FINISHED_MINIMUM_LENGTH {
            return Err(FinishedError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_condition_code(&mut self, condition_code: ConditionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(condition_code) << 4);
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
    pub fn set_delivery_code(&mut self, delivery_code: DeliveryCode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1011) | (u8::from(delivery_code) << 2);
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
    pub fn set_file_status(&mut self, file_status: FileStatus) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1100) | u8::from(file_status);
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn type_length_value_objects(&self) -> TypeLengthValueObjects<'_> {
        TypeLengthValueObjects::new(&self.buffer[FINISHED_MINIMUM_LENGTH..])
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn type_length_value_objects_mut(&mut self) -> TypeLengthValueObjectsMut<'_> {
        TypeLengthValueObjectsMut::new(&mut self.buffer[FINISHED_MINIMUM_LENGTH..])
    }

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    pub fn fault_location(&self) -> Result<Option<EntityIdentifier<'_>>, FinishedError> {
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
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished_mut::FinishedMut;

    const OCTETS: [u8; 7] = [0x76, 0x01, 0x01, 0xAA, 0x06, 0x01, 0x09];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let finished = FinishedMut::new(&mut buffer).unwrap();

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
        assert!(FinishedMut::new(&mut [0x02]).unwrap().fault_location().unwrap().is_none());
        assert!(FinishedMut::new(&mut [0xB2]).unwrap().fault_location().unwrap().is_none());
    }

    #[test]
    fn rejects_nonconforming_fields() {
        assert_eq!(FinishedMut::new(&mut [0x08]).unwrap().validate(), Err(FinishedError::InvalidSpare));
        assert_eq!(FinishedMut::new(&mut [0x00, 1, 5, 0]).unwrap().validate(), Err(FinishedError::InvalidLength));
        assert_eq!(FinishedMut::new(&mut [0xF0]).unwrap().validate(), Err(FinishedError::InvalidFaultLocation));
        assert_eq!(FinishedMut::new(&mut [0xF0, 6, 0]).unwrap().validate(), Err(FinishedError::InvalidFaultLocation));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FinishedMut::new(&mut [0u8; 0]).err(), Some(FinishedError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 7];
        let mut finished = FinishedMut::new(&mut buffer).unwrap();

        finished.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(finished.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 7];
        let mut finished = FinishedMut::new(&mut buffer).unwrap();

        finished.set_condition_code(ConditionCode::NakLimitReached);
        finished.set_delivery_code(DeliveryCode::DataIncomplete);
        finished.set_file_status(FileStatus::RetainedInFilestoreSuccessfully);

        let mut type_length_value_objects = finished.type_length_value_objects_mut();

        assert!(type_length_value_objects.push(1, &[0xAA]).is_ok());
        assert!(type_length_value_objects.push(6, &[9]).is_ok());
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = FinishedMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
