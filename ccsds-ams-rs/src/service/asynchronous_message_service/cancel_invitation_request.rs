pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use crate::service::asynchronous_message_service::validate_continuum_number;

/// CCSDS 735.1-B-1 - 3.1.6 CANCEL_INVITATION.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelInvitationRequest {
    pub subject_number: i16,
    pub continuum_number_of_invitees: u16,
    pub unit_number_of_invitees: u16,
    pub role_number_of_invitees: u8,
}

impl CancelInvitationRequest {
    /// CCSDS 735.1-B-1 - 3.1.6.2 Semantics
    pub fn new(subject_number: i16, continuum_number_of_invitees: u16, unit_number_of_invitees: u16, role_number_of_invitees: u8) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_invitees) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            subject_number,
            continuum_number_of_invitees,
            unit_number_of_invitees,
            role_number_of_invitees,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;

    #[test]
    fn accepts_valid_parameters() {
        let cancel_invitation_request = CancelInvitationRequest::new(-5, 0x0102, 0x0102, 3).unwrap();

        assert_eq!(cancel_invitation_request.subject_number, -5);
        assert_eq!(cancel_invitation_request.continuum_number_of_invitees, 0x0102);
        assert_eq!(cancel_invitation_request.unit_number_of_invitees, 0x0102);
        assert_eq!(cancel_invitation_request.role_number_of_invitees, 3);
    }

    #[test]
    fn rejects_invalid_continuum_number_of_invitees() {
        assert_eq!(CancelInvitationRequest::new(-5, 0x8000, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }
}
