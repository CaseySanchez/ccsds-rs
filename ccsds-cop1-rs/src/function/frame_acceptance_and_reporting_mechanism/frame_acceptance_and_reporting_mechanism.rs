pub use crate::function::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanismError;
pub use crate::function::frame_acceptance_and_reporting_mechanism::State;

use crate::function::frame_acceptance_and_reporting_mechanism::FARM_B_COUNTER_REPORTED_BITS;
use crate::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
use crate::service::BypassFlag;
use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::ControlCommand;
use crate::service::ControlCommandFlag;
use crate::service::TransferFrameDataField;
use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use crate::service::frame_data_unit_arrived_indication::FrameDataUnitArrivedIndication;
use crate::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

/// CCSDS 232.1-B-2 - 6 Frame Acceptance and Reporting Mechanism-1 (FARM-1)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameAcceptanceAndReportingMechanism<Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub managed_parameters: FrameAcceptanceAndReportingMechanismManagedParameters,
    pub state: State,
    pub lockout_flag: bool,
    pub wait_flag: bool,
    pub retransmit_flag: bool,
    pub receiver_frame_sequence_number: u8,
    pub farm_b_counter: u8,
}

impl<Parameters: CommunicationsOperationProcedureParameters> FrameAcceptanceAndReportingMechanism<Parameters> {
    /// CCSDS 232.1-B-2 - 6.1 FARM-1 Variables
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, managed_parameters: FrameAcceptanceAndReportingMechanismManagedParameters) -> Result<Self, FrameAcceptanceAndReportingMechanismError> {
        if let Err(managed_parameters_error) = managed_parameters.validate() {
            return Err(FrameAcceptanceAndReportingMechanismError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self {
            global_virtual_channel_identifier,
            managed_parameters,
            state: State::Open,
            lockout_flag: false,
            wait_flag: false,
            retransmit_flag: false,
            receiver_frame_sequence_number: 0,
            farm_b_counter: 0,
        })
    }

    /// CCSDS 232.1-B-2 - 6.3.2.3 Buffer Release Signal
    pub fn buffer_release_signal(&mut self) {
        match self.state {
            State::Open => {},
            State::Wait => {
                self.wait_flag = false;
                self.state = State::Open;
            },
            State::Lockout => self.wait_flag = false,
        }
    }

    /// CCSDS 232.1-B-2 - 6.2.4 'Report'
    pub fn report(&self) -> CommunicationsLinkControlWordReport {
        let farm_b_counter = self.farm_b_counter & FARM_B_COUNTER_REPORTED_BITS;

        CommunicationsLinkControlWordReport {
            lockout_flag: self.lockout_flag,
            wait_flag: self.wait_flag,
            retransmit_flag: self.retransmit_flag,
            farm_b_counter,
            report_value: self.receiver_frame_sequence_number,
        }
    }

    /// CCSDS 232.1-B-2 - 6.3.3 FARM-1 State Transitions
    pub fn accept<'a>(&mut self, valid_frame_arrived_indication: &ValidFrameArrivedIndication<'a, Parameters>, buffer_available: bool) -> Option<FrameDataUnitArrivedIndication<'a, Parameters>> {
        let frame_data_unit = match self.accept_frame_data_unit(valid_frame_arrived_indication, buffer_available) {
            Some(frame_data_unit) => frame_data_unit,
            None => return None,
        };

        Some(FrameDataUnitArrivedIndication::new(self.global_virtual_channel_identifier, frame_data_unit))
    }

    /// CCSDS 232.1-B-2 - 6.2.2 'Accept'
    fn accept_frame_data_unit<'a>(&mut self, valid_frame_arrived_indication: &ValidFrameArrivedIndication<'a, Parameters>, buffer_available: bool) -> Option<&'a [u8]> {
        match (valid_frame_arrived_indication.bypass_flag, valid_frame_arrived_indication.control_command_flag, valid_frame_arrived_indication.transfer_frame_data_field) {
            (BypassFlag::TypeA, ControlCommandFlag::TypeD, TransferFrameDataField::FrameDataUnit(frame_data_unit)) => self.type_ad_frame_arrived(valid_frame_arrived_indication.frame_sequence_number, frame_data_unit, buffer_available),
            (BypassFlag::TypeB, ControlCommandFlag::TypeD, TransferFrameDataField::FrameDataUnit(frame_data_unit)) => {
                self.farm_b_counter = self.farm_b_counter.wrapping_add(1);

                Some(frame_data_unit)
            },
            (BypassFlag::TypeB, ControlCommandFlag::TypeC, TransferFrameDataField::ControlCommand(ControlCommand::Unlock)) => {
                self.farm_b_counter = self.farm_b_counter.wrapping_add(1);
                self.retransmit_flag = false;
                self.wait_flag = false;
                self.lockout_flag = false;
                self.state = State::Open;

                None
            },
            (BypassFlag::TypeB, ControlCommandFlag::TypeC, TransferFrameDataField::ControlCommand(ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number))) => {
                self.farm_b_counter = self.farm_b_counter.wrapping_add(1);

                if self.state != State::Lockout {
                    self.retransmit_flag = false;
                    self.wait_flag = false;
                    self.receiver_frame_sequence_number = receiver_frame_sequence_number;
                    self.state = State::Open;
                }

                None
            },
            _ => None,
        }
    }

    /// CCSDS 232.1-B-2 - 6.3.3 FARM-1 State Transitions
    fn type_ad_frame_arrived<'a>(&mut self, frame_sequence_number: u8, frame_data_unit: &'a [u8], buffer_available: bool) -> Option<&'a [u8]> {
        let positive_offset = frame_sequence_number.wrapping_sub(self.receiver_frame_sequence_number);

        if positive_offset == 0 {
            if self.state != State::Open {
                return None;
            }

            if !buffer_available {
                self.retransmit_flag = true;
                self.wait_flag = true;
                self.state = State::Wait;

                return None;
            }

            self.receiver_frame_sequence_number = self.receiver_frame_sequence_number.wrapping_add(1);
            self.retransmit_flag = false;

            return Some(frame_data_unit);
        }

        let positive_offset = u16::from(positive_offset);

        if positive_offset < self.managed_parameters.farm_positive_window_width {
            if self.state == State::Open {
                self.retransmit_flag = true;
            }

            return None;
        }

        let negative_offset = self.receiver_frame_sequence_number.wrapping_sub(frame_sequence_number);

        if negative_offset <= self.managed_parameters.farm_negative_window_width {
            return None;
        }

        if self.state != State::Lockout {
            self.lockout_flag = true;
            self.state = State::Lockout;
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::function::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanismError;
    use crate::function::frame_acceptance_and_reporting_mechanism::State;
    use crate::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
    use crate::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::TypeAdFrameRetransmission;
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::BypassFlag;
    use crate::service::ControlCommand;
    use crate::service::ControlCommandFlag;
    use crate::service::TransferFrameDataField;
    use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
    use crate::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

    const FRAME_DATA_UNIT: [u8; 1] = [9];

    fn managed_parameters() -> FrameAcceptanceAndReportingMechanismManagedParameters {
        FrameAcceptanceAndReportingMechanismManagedParameters {
            type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
            farm_sliding_window_width: 10,
            farm_positive_window_width: 5,
            farm_negative_window_width: 5,
            communications_link_control_word_reporting_period: 1_000_000,
        }
    }

    fn frame_acceptance_and_reporting_mechanism() -> FrameAcceptanceAndReportingMechanism<TestParameters> {
        match FrameAcceptanceAndReportingMechanism::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, managed_parameters()) {
            Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
            Err(error) => panic!("{error:?}"),
        }
    }

    fn type_ad_frame(frame_sequence_number: u8) -> ValidFrameArrivedIndication<'static, TestParameters> {
        ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeA, ControlCommandFlag::TypeD, frame_sequence_number, TransferFrameDataField::FrameDataUnit(&FRAME_DATA_UNIT))
    }

    fn type_bd_frame() -> ValidFrameArrivedIndication<'static, TestParameters> {
        ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeB, ControlCommandFlag::TypeD, 0, TransferFrameDataField::FrameDataUnit(&FRAME_DATA_UNIT))
    }

    fn type_bc_frame(control_command: ControlCommand) -> ValidFrameArrivedIndication<'static, TestParameters> {
        ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeB, ControlCommandFlag::TypeC, 0, TransferFrameDataField::ControlCommand(control_command))
    }

    fn arrive(frame_acceptance_and_reporting_mechanism: &mut FrameAcceptanceAndReportingMechanism<TestParameters>, valid_frame_arrived_indication: &ValidFrameArrivedIndication<'static, TestParameters>, buffer_available: bool) -> bool {
        frame_acceptance_and_reporting_mechanism.accept(valid_frame_arrived_indication, buffer_available).is_some()
    }

    #[test]
    fn validates_managed_parameters() {
        let mut managed_parameters = managed_parameters();

        managed_parameters.farm_sliding_window_width = 3;

        assert_eq!(FrameAcceptanceAndReportingMechanism::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, managed_parameters).err(), Some(FrameAcceptanceAndReportingMechanismError::ManagedParametersError(ManagedParametersError::InvalidFarmSlidingWindowWidth)));
    }

    #[test]
    fn accepts_in_sequence_type_ad_frames() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        match frame_acceptance_and_reporting_mechanism.accept(&type_ad_frame(0), true) {
            Some(frame_data_unit_arrived_indication) => assert_eq!(frame_data_unit_arrived_indication.frame_data_unit, &FRAME_DATA_UNIT),
            None => panic!("frame data unit not accepted"),
        }

        assert_eq!(frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 1);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(0), true));
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
        assert!(!frame_acceptance_and_reporting_mechanism.retransmit_flag);
    }

    #[test]
    fn waits_when_no_buffer_is_available() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        frame_acceptance_and_reporting_mechanism.buffer_release_signal();

        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(0), false));
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Wait);
        assert!(frame_acceptance_and_reporting_mechanism.wait_flag);
        assert!(frame_acceptance_and_reporting_mechanism.retransmit_flag);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(0), true));

        frame_acceptance_and_reporting_mechanism.buffer_release_signal();

        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
        assert!(!frame_acceptance_and_reporting_mechanism.wait_flag);
        assert!(arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(0), true));
        assert!(!frame_acceptance_and_reporting_mechanism.retransmit_flag);
    }

    #[test]
    fn discards_frames_inside_sliding_window() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number = 2;

        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(6), true));
        assert!(frame_acceptance_and_reporting_mechanism.retransmit_flag);
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);

        frame_acceptance_and_reporting_mechanism.retransmit_flag = false;

        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(253), true));
        assert!(!frame_acceptance_and_reporting_mechanism.retransmit_flag);
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
    }

    #[test]
    fn locks_out_on_frames_outside_sliding_window() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number = 2;

        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(7), true));
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Lockout);
        assert!(frame_acceptance_and_reporting_mechanism.lockout_flag);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(2), true));

        frame_acceptance_and_reporting_mechanism.wait_flag = true;
        frame_acceptance_and_reporting_mechanism.buffer_release_signal();

        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Lockout);
        assert!(!frame_acceptance_and_reporting_mechanism.wait_flag);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_bc_frame(ControlCommand::SetReceiverFrameSequenceNumber(9)), true));
        assert_eq!(frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 2);
        assert_eq!(frame_acceptance_and_reporting_mechanism.farm_b_counter, 1);
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_bc_frame(ControlCommand::Unlock), true));
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
        assert!(!frame_acceptance_and_reporting_mechanism.lockout_flag);
        assert_eq!(frame_acceptance_and_reporting_mechanism.farm_b_counter, 2);
    }

    #[test]
    fn sets_receiver_frame_sequence_number() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_ad_frame(0), false));
        assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &type_bc_frame(ControlCommand::SetReceiverFrameSequenceNumber(9)), true));
        assert_eq!(frame_acceptance_and_reporting_mechanism.state, State::Open);
        assert_eq!(frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 9);
        assert!(!frame_acceptance_and_reporting_mechanism.retransmit_flag);
        assert!(!frame_acceptance_and_reporting_mechanism.wait_flag);
    }

    #[test]
    fn accepts_type_bd_frames_in_every_state() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        for state in [State::Open, State::Wait, State::Lockout] {
            frame_acceptance_and_reporting_mechanism.state = state;

            assert!(arrive(&mut frame_acceptance_and_reporting_mechanism, &type_bd_frame(), false));
        }

        assert_eq!(frame_acceptance_and_reporting_mechanism.farm_b_counter, 3);
    }

    #[test]
    fn discards_invalid_frames() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();
        let reserved = ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeA, ControlCommandFlag::TypeC, 0, TransferFrameDataField::FrameDataUnit(&FRAME_DATA_UNIT));
        let type_bc_frame_data_unit = ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeB, ControlCommandFlag::TypeC, 0, TransferFrameDataField::FrameDataUnit(&FRAME_DATA_UNIT));
        let type_ad_control_command = ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeA, ControlCommandFlag::TypeD, 0, TransferFrameDataField::ControlCommand(ControlCommand::Unlock));

        for valid_frame_arrived_indication in [reserved, type_bc_frame_data_unit, type_ad_control_command] {
            assert!(!arrive(&mut frame_acceptance_and_reporting_mechanism, &valid_frame_arrived_indication, true));
        }

        assert_eq!(frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 0);
        assert_eq!(frame_acceptance_and_reporting_mechanism.farm_b_counter, 0);
    }

    #[test]
    fn reports_status() {
        let mut frame_acceptance_and_reporting_mechanism = frame_acceptance_and_reporting_mechanism();

        frame_acceptance_and_reporting_mechanism.lockout_flag = true;
        frame_acceptance_and_reporting_mechanism.retransmit_flag = true;
        frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number = 17;
        frame_acceptance_and_reporting_mechanism.farm_b_counter = 6;

        assert_eq!(frame_acceptance_and_reporting_mechanism.report(), CommunicationsLinkControlWordReport {
            lockout_flag: true,
            wait_flag: false,
            retransmit_flag: true,
            farm_b_counter: 2,
            report_value: 17,
        });
    }
}
