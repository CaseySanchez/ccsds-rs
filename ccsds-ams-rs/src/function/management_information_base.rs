/// CCSDS 735.1-B-1 - 8.1 Module MIB
pub trait ModuleManagementInformationBase {
    type Error;

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn local_continuum_number(&self) -> u16;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn unit_contains(&self, containing_unit_number: u16, contained_unit_number: u16) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn is_authorized_sender(&self, subject_number: i16, role_number: Option<u8>) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn is_authorized_receiver(&self, subject_number: i16, role_number: Option<u8>) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn encode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error>;
}
