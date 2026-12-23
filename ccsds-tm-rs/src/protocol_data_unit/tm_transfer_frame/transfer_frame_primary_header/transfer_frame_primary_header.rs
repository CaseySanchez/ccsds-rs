use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::master_channel_identifier::MasterChannelIdentifier;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::transfer_frame_data_field_status::TransferFrameDataFieldStatus;

/// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFramePrimaryHeader<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn validate(&self) -> Result<(), TransferFramePrimaryHeaderError> {
        if let Err(master_channel_identifier_error) = self.master_channel_identifier().validate() {
            return Err(TransferFramePrimaryHeaderError::MasterChannelIdentifierError(master_channel_identifier_error));
        }

        if let Err(transfer_frame_data_field_status_error) = self.transfer_frame_data_field_status().validate() {
            return Err(TransferFramePrimaryHeaderError::TransferFrameDataFieldStatusError(transfer_frame_data_field_status_error));
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn master_channel_identifier(&self) -> MasterChannelIdentifier<'a> {
        let master_channel_identifier_start = 0usize;
        let master_channel_identifier_end = master_channel_identifier_start + MASTER_CHANNEL_IDENTIFIER_LENGTH;

        match MasterChannelIdentifier::new(&self.buffer[master_channel_identifier_start..master_channel_identifier_end]) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.3 Virtual Channel Identifier
    pub fn virtual_channel_identifier(&self) -> u8 {
        let mut virtual_channel_identifier = 0u8;

        virtual_channel_identifier |= (self.buffer[1] & 0b0000_1110) >> 1;

        virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
    pub fn operational_control_field_flag(&self) -> OperationalControlFieldFlag {
        let mut operational_control_field_flag = 0u8;

        operational_control_field_flag |= self.buffer[1] & 0b0000_0001;

        match OperationalControlFieldFlag::try_from(operational_control_field_flag) {
            Ok(operational_control_field_flag) => operational_control_field_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.5 Master Channel Frame Count
    pub fn master_channel_frame_count(&self) -> u8 {
        let mut master_channel_frame_count = 0u8;

        master_channel_frame_count |= self.buffer[2];

        master_channel_frame_count
    }

    /// CCSDS 132.0-B-3 - 4.1.2.6 Virtual Channel Frame Count
    pub fn virtual_channel_frame_count(&self) -> u8 {
        let mut virtual_channel_frame_count = 0u8;

        virtual_channel_frame_count |= self.buffer[3];

        virtual_channel_frame_count
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn transfer_frame_data_field_status(&self) -> TransferFrameDataFieldStatus<'a> {
        let transfer_frame_data_field_status_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
        let transfer_frame_data_field_status_end = transfer_frame_data_field_status_start + TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

        match TransferFrameDataFieldStatus::new(&self.buffer[transfer_frame_data_field_status_start..transfer_frame_data_field_status_end]) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn into_master_channel_identifier(self) -> MasterChannelIdentifier<'a> {
        let master_channel_identifier_start = 0usize;
        let master_channel_identifier_end = master_channel_identifier_start + MASTER_CHANNEL_IDENTIFIER_LENGTH;

        match MasterChannelIdentifier::new(&self.buffer[master_channel_identifier_start..master_channel_identifier_end]) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn into_transfer_frame_data_field_status(self) -> TransferFrameDataFieldStatus<'a> {
        let transfer_frame_data_field_status_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
        let transfer_frame_data_field_status_end = transfer_frame_data_field_status_start + TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

        match TransferFrameDataFieldStatus::new(&self.buffer[transfer_frame_data_field_status_start..transfer_frame_data_field_status_end]) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

    #[test]
    fn decodes_fields() {
        let buffer = [0x02, 0xAB, 0x12, 0x34, 0b0101_1000, 0x00];

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.master_channel_identifier().transfer_frame_version_number(), 0);
        assert_eq!(transfer_frame_primary_header.master_channel_identifier().spacecraft_identifier(), 0x2A);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 5);
        assert_eq!(transfer_frame_primary_header.operational_control_field_flag(), OperationalControlFieldFlag::Present);
        assert_eq!(transfer_frame_primary_header.master_channel_frame_count(), 0x12);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count(), 0x34);
        assert_eq!(transfer_frame_primary_header.transfer_frame_data_field_status().synchronization_flag(), SynchronizationFlag::VirtualChannelAccessServiceDataUnit);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFramePrimaryHeader::new(&[0u8; 5]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
        assert!(matches!(TransferFramePrimaryHeader::new(&[0u8; 7]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x00, 0x10, 0x00, 0x00, 0b0001_1000, 0x00], Ok(())),
            ([0x40, 0x10, 0x00, 0x00, 0b0001_1000, 0x00], Err(TransferFramePrimaryHeaderError::MasterChannelIdentifierError(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber))),
            ([0x00, 0x10, 0x00, 0x00, 0b0000_0000, 0x00], Err(TransferFramePrimaryHeaderError::TransferFrameDataFieldStatusError(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier))),
        ];

        for (buffer, expected) in cases {
            match TransferFramePrimaryHeader::new(&buffer) {
                Ok(transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.validate(), expected),
                Err(_) => panic!("invalid transfer frame primary header"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let octets = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.buffer(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_primary_header() {
        let buffer = [0x02, 0xAB, 0x12, 0x34, 0b0101_1000, 0x00];

        let master_channel_identifier = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_master_channel_identifier(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        let transfer_frame_data_field_status = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_transfer_frame_data_field_status(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(master_channel_identifier.buffer(), &[0x02, 0xAB]);
        assert_eq!(transfer_frame_data_field_status.buffer(), &[0b0101_1000, 0x00]);
    }
}
