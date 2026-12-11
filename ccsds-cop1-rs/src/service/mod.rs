pub mod directive_request;
pub mod directive_notification;
pub mod asynchronous_notification;
pub mod request_to_transfer_frame_data_unit;
pub mod transfer_notification;
pub mod transmit_request_for_frame;
pub mod abort_request;
pub mod response;
pub mod valid_frame_arrived_indication;
pub mod frame_data_unit_arrived_indication;
pub mod communications_link_control_word_report;

/// CCSDS 232.1-B-2 - 3.1 Definitions
pub trait CommunicationsOperationProcedureParameters {
    type GlobalVirtualChannelIdentifier: Copy + core::fmt::Debug + PartialEq + Eq;
    type RequestIdentifier: Copy + core::fmt::Debug + PartialEq + Eq;
}

/// CCSDS 232.1-B-2 - 2.2 Service Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    SequenceControlledService,
    ExpeditedService,
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassFlag {
    TypeA,
    TypeB,
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCommandFlag {
    TypeD,
    TypeC,
}

/// CCSDS 232.1-B-2 - 6.3.2.2 Control Commands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCommand {
    Unlock,
    SetReceiverFrameSequenceNumber(u8),
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataField<'a> {
    FrameDataUnit(&'a [u8]),
    ControlCommand(ControlCommand),
}

#[cfg(test)]
mod test {
    use crate::service::ControlCommand;
    use crate::service::TransferFrameDataField;

    #[test]
    fn compares_transfer_frame_data_fields() {
        let frame_data_unit = [1u8];

        assert_eq!(TransferFrameDataField::FrameDataUnit(&frame_data_unit), TransferFrameDataField::FrameDataUnit(&[1]));
        assert_ne!(TransferFrameDataField::ControlCommand(ControlCommand::Unlock), TransferFrameDataField::ControlCommand(ControlCommand::SetReceiverFrameSequenceNumber(0)));
    }
}
