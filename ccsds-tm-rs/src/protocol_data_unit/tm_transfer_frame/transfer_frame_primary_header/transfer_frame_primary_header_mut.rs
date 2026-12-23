use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::OperationalControlFieldFlag;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::master_channel_identifier::MasterChannelIdentifier;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::master_channel_identifier_mut::MasterChannelIdentifierMut;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::transfer_frame_data_field_status::TransferFrameDataFieldStatus;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::transfer_frame_data_field_status_mut::TransferFrameDataFieldStatusMut;

/// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFramePrimaryHeaderMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn master_channel_identifier(&self) -> MasterChannelIdentifier<'_> {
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
    pub fn transfer_frame_data_field_status(&self) -> TransferFrameDataFieldStatus<'_> {
        let transfer_frame_data_field_status_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
        let transfer_frame_data_field_status_end = transfer_frame_data_field_status_start + TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

        match TransferFrameDataFieldStatus::new(&self.buffer[transfer_frame_data_field_status_start..transfer_frame_data_field_status_end]) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn master_channel_identifier_mut(&mut self) -> MasterChannelIdentifierMut<'_> {
        let master_channel_identifier_start = 0usize;
        let master_channel_identifier_end = master_channel_identifier_start + MASTER_CHANNEL_IDENTIFIER_LENGTH;

        match MasterChannelIdentifierMut::new(&mut self.buffer[master_channel_identifier_start..master_channel_identifier_end]) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.3 Virtual Channel Identifier
    pub fn set_virtual_channel_identifier(&mut self, virtual_channel_identifier: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier);
        }

        self.buffer[1] &= !0b0000_1110;
        self.buffer[1] |= virtual_channel_identifier << 1;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
    pub fn set_operational_control_field_flag(&mut self, operational_control_field_flag: OperationalControlFieldFlag) {
        let operational_control_field_flag = u8::from(operational_control_field_flag);

        self.buffer[1] &= !0b0000_0001;
        self.buffer[1] |= operational_control_field_flag;
    }

    /// CCSDS 132.0-B-3 - 4.1.2.5 Master Channel Frame Count
    pub fn set_master_channel_frame_count(&mut self, master_channel_frame_count: u8) {
        self.buffer[2] = master_channel_frame_count;
    }

    /// CCSDS 132.0-B-3 - 4.1.2.6 Virtual Channel Frame Count
    pub fn set_virtual_channel_frame_count(&mut self, virtual_channel_frame_count: u8) {
        self.buffer[3] = virtual_channel_frame_count;
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn transfer_frame_data_field_status_mut(&mut self) -> TransferFrameDataFieldStatusMut<'_> {
        let transfer_frame_data_field_status_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
        let transfer_frame_data_field_status_end = transfer_frame_data_field_status_start + TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

        match TransferFrameDataFieldStatusMut::new(&mut self.buffer[transfer_frame_data_field_status_start..transfer_frame_data_field_status_end]) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn into_master_channel_identifier_mut(self) -> MasterChannelIdentifierMut<'a> {
        let master_channel_identifier_start = 0usize;
        let master_channel_identifier_end = master_channel_identifier_start + MASTER_CHANNEL_IDENTIFIER_LENGTH;

        let buffer = self.buffer;

        match MasterChannelIdentifierMut::new(&mut buffer[master_channel_identifier_start..master_channel_identifier_end]) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn into_transfer_frame_data_field_status_mut(self) -> TransferFrameDataFieldStatusMut<'a> {
        let transfer_frame_data_field_status_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
        let transfer_frame_data_field_status_end = transfer_frame_data_field_status_start + TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

        let buffer = self.buffer;

        match TransferFrameDataFieldStatusMut::new(&mut buffer[transfer_frame_data_field_status_start..transfer_frame_data_field_status_end]) {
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
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 6];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.master_channel_identifier_mut().set_spacecraft_identifier(0x2A), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(5), Ok(()));
        transfer_frame_primary_header.set_operational_control_field_flag(OperationalControlFieldFlag::Present);
        transfer_frame_primary_header.set_master_channel_frame_count(0x12);
        transfer_frame_primary_header.set_virtual_channel_frame_count(0x34);
        transfer_frame_primary_header.transfer_frame_data_field_status_mut().set_synchronization_flag(SynchronizationFlag::VirtualChannelAccessServiceDataUnit);
        assert_eq!(transfer_frame_primary_header.master_channel_identifier().spacecraft_identifier(), 0x2A);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 5);
        assert_eq!(transfer_frame_primary_header.operational_control_field_flag(), OperationalControlFieldFlag::Present);
        assert_eq!(transfer_frame_primary_header.master_channel_frame_count(), 0x12);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count(), 0x34);
        assert_eq!(transfer_frame_primary_header.transfer_frame_data_field_status().synchronization_flag(), SynchronizationFlag::VirtualChannelAccessServiceDataUnit);
        assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(buffer, [0x02, 0xAB, 0x12, 0x34, 0b0100_0000, 0x00]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 6];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(8), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier));
        assert!(matches!(TransferFramePrimaryHeaderMut::new(&mut [0u8; 5]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(transfer_frame_primary_header.buffer(), &[0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);

        transfer_frame_primary_header.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_primary_header.buffer(), &[0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_primary_header_mut() {
        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let mut master_channel_identifier = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_master_channel_identifier_mut(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(master_channel_identifier.set_spacecraft_identifier(0x2A), Ok(()));
        assert_eq!(buffer, [0x02, 0xA0, 0x00, 0x00, 0x00, 0x00]);

        let mut transfer_frame_data_field_status = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_transfer_frame_data_field_status_mut(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        transfer_frame_data_field_status.set_synchronization_flag(SynchronizationFlag::VirtualChannelAccessServiceDataUnit);

        assert_eq!(buffer, [0x02, 0xA0, 0x00, 0x00, 0b0100_0000, 0x00]);
    }
}
