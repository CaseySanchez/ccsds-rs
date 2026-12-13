use ccsds_io_rs::sender::Sender;

use crate::function::ProcedureError;
use crate::function::Routing;
use crate::function::aggregate_custody_signal_generation_procedure::aggregate_custody_signal_generation_procedure::AggregateCustodySignalGenerationProcedure;
use crate::function::application_data_unit_reassembly_procedure::application_data_unit_reassembly_procedure::ApplicationDataUnitReassemblyProcedure;
use crate::function::bundle_deletion_procedure::bundle_deletion_procedure::BundleDeletionProcedure;
use crate::function::bundle_dispatching_procedure::bundle_dispatching_procedure::BundleDispatchingProcedure;
use crate::function::bundle_expiration_procedure::bundle_expiration_procedure::BundleExpirationProcedure;
use crate::function::bundle_forwarding_procedure::bundle_forwarding_procedure::BundleForwardingProcedure;
use crate::function::bundle_forwarding_procedure::bundle_forwarding_procedure::ForwardingOutcome;
use crate::function::bundle_fragmentation_procedure::bundle_fragmentation_procedure::BundleFragmentationProcedure;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::Forwarding;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::bundle_reception_procedure::bundle_reception_procedure::BundleReceptionProcedure;
use crate::function::bundle_reception_procedure::bundle_reception_procedure::ReceptionOutcome;
use crate::function::bundle_transmission_procedure::bundle_transmission_procedure::BundleTransmissionProcedure;
use crate::function::canceling_a_transmission_procedure::canceling_a_transmission_procedure::CancelingATransmissionProcedure;
use crate::function::custody_acceptance_procedure::custody_acceptance_procedure::CustodyAcceptanceProcedure;
use crate::function::custody_transfer_enhancement_procedure::custody_transfer_enhancement_procedure::CustodyTransferEnhancementProcedure;
use crate::function::custody_transfer_failure_procedure::custody_transfer_failure_procedure::CustodyTransferFailureOutcome;
use crate::function::custody_transfer_failure_procedure::custody_transfer_failure_procedure::CustodyTransferFailureProcedure;
use crate::function::custody_transfer_procedure::custody_transfer_procedure::CustodyTransferProcedure;
use crate::function::custody_transfer_success_procedure::custody_transfer_success_procedure::CustodyTransferSuccessProcedure;
use crate::function::decode_slot;
use crate::function::decode_stored_bundle;
use crate::function::forwarding_contraindicated_procedure::forwarding_contraindicated_procedure::ForwardingContraindicatedOutcome;
use crate::function::forwarding_contraindicated_procedure::forwarding_contraindicated_procedure::ForwardingContraindicatedProcedure;
use crate::function::forwarding_failed_procedure::forwarding_failed_procedure::ForwardingFailedProcedure;
use crate::function::local_bundle_delivery_procedure::local_bundle_delivery_procedure::DeliveryOutcome;
use crate::function::local_bundle_delivery_procedure::local_bundle_delivery_procedure::LocalBundleDeliveryProcedure;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::polling_procedure::polling_procedure::PollingProcedure;
use crate::function::reception_of_aggregate_custody_signals_procedure::reception_of_aggregate_custody_signals_procedure::ReceptionOfAggregateCustodySignalsProcedure;
use crate::function::reception_of_custody_signals_procedure::reception_of_custody_signals_procedure::ReceptionOfCustodySignalsProcedure;
use crate::function::registration_procedure::registration_procedure::RegistrationProcedure;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::service::bundle_protocol_agent::BundleProtocolAgentError;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
use crate::service::bundle_protocol_service::poll_request::PollRequest;
use crate::service::bundle_protocol_service::register_request::RegisterRequest;
use crate::service::bundle_protocol_service::send_request::SendRequest;
use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;

/// RFC 5050 - 5 Bundle Processing
pub struct BundleProtocolAgent<'s, Mib, AgentClock, Route: Routing, ConvergenceLayer, User> {
    pub management_information_base: Mib,
    pub clock: AgentClock,
    pub routing: Route,
    pub state: BundleProtocolAgentState<'s, Route::Neighbor>,
    pub convergence_layer: ConvergenceLayer,
    pub user: User,
    pub registration_procedure: RegistrationProcedure,
    pub bundle_transmission_procedure: BundleTransmissionProcedure,
    pub bundle_dispatching_procedure: BundleDispatchingProcedure,
    pub bundle_forwarding_procedure: BundleForwardingProcedure,
    pub forwarding_contraindicated_procedure: ForwardingContraindicatedProcedure,
    pub forwarding_failed_procedure: ForwardingFailedProcedure,
    pub bundle_expiration_procedure: BundleExpirationProcedure,
    pub bundle_reception_procedure: BundleReceptionProcedure,
    pub local_bundle_delivery_procedure: LocalBundleDeliveryProcedure,
    pub bundle_fragmentation_procedure: BundleFragmentationProcedure,
    pub application_data_unit_reassembly_procedure: ApplicationDataUnitReassemblyProcedure,
    pub custody_transfer_procedure: CustodyTransferProcedure,
    pub custody_acceptance_procedure: CustodyAcceptanceProcedure,
    pub custody_transfer_success_procedure: CustodyTransferSuccessProcedure,
    pub custody_transfer_failure_procedure: CustodyTransferFailureProcedure,
    pub bundle_deletion_procedure: BundleDeletionProcedure,
    pub canceling_a_transmission_procedure: CancelingATransmissionProcedure,
    pub polling_procedure: PollingProcedure,
    pub reception_of_custody_signals_procedure: ReceptionOfCustodySignalsProcedure,
    pub custody_transfer_enhancement_procedure: CustodyTransferEnhancementProcedure,
    pub aggregate_custody_signal_generation_procedure: AggregateCustodySignalGenerationProcedure,
    pub reception_of_aggregate_custody_signals_procedure: ReceptionOfAggregateCustodySignalsProcedure,
}

impl<'s, Mib, AgentClock, Route: Routing, ConvergenceLayer, User> BundleProtocolAgent<'s, Mib, AgentClock, Route, ConvergenceLayer, User> {
    /// RFC 5050 - 5 Bundle Processing
    pub fn new(management_information_base: Mib, clock: AgentClock, routing: Route, state: BundleProtocolAgentState<'s, Route::Neighbor>, convergence_layer: ConvergenceLayer, user: User) -> Self {
        Self {
            management_information_base,
            clock,
            routing,
            state,
            convergence_layer,
            user,
            registration_procedure: RegistrationProcedure::new(),
            bundle_transmission_procedure: BundleTransmissionProcedure::new(),
            bundle_dispatching_procedure: BundleDispatchingProcedure::new(),
            bundle_forwarding_procedure: BundleForwardingProcedure::new(),
            forwarding_contraindicated_procedure: ForwardingContraindicatedProcedure::new(),
            forwarding_failed_procedure: ForwardingFailedProcedure::new(),
            bundle_expiration_procedure: BundleExpirationProcedure::new(),
            bundle_reception_procedure: BundleReceptionProcedure::new(),
            local_bundle_delivery_procedure: LocalBundleDeliveryProcedure::new(),
            bundle_fragmentation_procedure: BundleFragmentationProcedure::new(),
            application_data_unit_reassembly_procedure: ApplicationDataUnitReassemblyProcedure::new(),
            custody_transfer_procedure: CustodyTransferProcedure::new(),
            custody_acceptance_procedure: CustodyAcceptanceProcedure::new(),
            custody_transfer_success_procedure: CustodyTransferSuccessProcedure::new(),
            custody_transfer_failure_procedure: CustodyTransferFailureProcedure::new(),
            bundle_deletion_procedure: BundleDeletionProcedure::new(),
            canceling_a_transmission_procedure: CancelingATransmissionProcedure::new(),
            polling_procedure: PollingProcedure::new(),
            reception_of_custody_signals_procedure: ReceptionOfCustodySignalsProcedure::new(),
            custody_transfer_enhancement_procedure: CustodyTransferEnhancementProcedure::new(),
            aggregate_custody_signal_generation_procedure: AggregateCustodySignalGenerationProcedure::new(),
            reception_of_aggregate_custody_signals_procedure: ReceptionOfAggregateCustodySignalsProcedure::new(),
        }
    }
}

impl<'s, Mib, AgentClock, Route, ConvergenceLayer, User, UserError, ConvergenceLayerError> BundleProtocolAgent<'s, Mib, AgentClock, Route, ConvergenceLayer, User>
where
    Mib: ManagementInformationBase,
    AgentClock: Clock,
    Route: Routing,
    ConvergenceLayer: for<'p> Sender<ConvergenceLayerRequest<'p, Route::Neighbor>, Error = ConvergenceLayerError>,
    User: Sender<LocalBundleIdentifierIndication, Error = UserError> + for<'p> Sender<BundleDeliveryIndication<'p>, Error = UserError>,
{
    /// CCSDS 734.2-B-1 - 4.4.1 Register.request
    pub async fn register_request(&mut self, register_request: &RegisterRequest) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        match self.registration_procedure.register(&mut self.state, register_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.2 Deregister.request
    pub async fn deregister_request(&mut self, deregister_request: &DeregisterRequest) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        match self.registration_procedure.deregister(&mut self.state, deregister_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
    pub async fn change_registration_state_request(&mut self, change_registration_state_request: &ChangeRegistrationStateRequest) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        if let Err(error) = self.registration_procedure.change_registration_state(&mut self.state, change_registration_state_request) {
            return Err(BundleProtocolAgentError::ProcedureError(error));
        }

        self.process().await
    }

    /// CCSDS 734.2-B-1 - 4.4.4 Send.request
    pub async fn send_request(&mut self, send_request: &SendRequest<'_>) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let now = self.clock.now();
        let local_bundle_identifier = match self.bundle_transmission_procedure.transmit(&self.management_information_base, &mut self.state, send_request, now) {
            Ok((_, local_bundle_identifier)) => local_bundle_identifier,
            Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
        };

        if let Err(error) = self.user.send(&LocalBundleIdentifierIndication::new(local_bundle_identifier)).await {
            return Err(BundleProtocolAgentError::UserError(error));
        }

        self.process().await
    }

    /// CCSDS 734.2-B-1 - 4.4.5 Cancel.request
    pub async fn cancel_request(&mut self, cancel_request: &CancelRequest) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let now = self.clock.now();

        while let Some(index) = self.canceling_a_transmission_procedure.cancel(&self.state, cancel_request.local_bundle_identifier) {
            if let Err(error) = self.bundle_deletion_procedure.delete(&self.management_information_base, &mut self.state, index, StatusReportReasonCode::TransmissionCanceled, now) {
                return Err(BundleProtocolAgentError::ProcedureError(error));
            }

            if let Some(stored_bundle) = self.state.stored_bundles.get_mut(index)
                && let Some(bundle_state) = &mut stored_bundle.state
            {
                bundle_state.local_bundle_identifier = None;
            }
        }

        self.process().await
    }

    /// CCSDS 734.2-B-1 - 4.4.6 Poll.request
    pub async fn poll_request(&mut self, poll_request: &PollRequest) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let index = match self.polling_procedure.poll(&self.state, &poll_request.destination_communications_endpoint_identifier) {
            Ok(index) => index,
            Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
        };

        if let Some(index) = index
            && let Err(error) = self.deliver(index).await
        {
            return Err(error);
        }

        self.process().await
    }

    /// RFC 5050 - 7.2 Summary of Convergence Layer Services
    pub async fn bundle_indication(&mut self, bundle: &[u8]) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let now = self.clock.now();

        match self.bundle_reception_procedure.receive(&self.management_information_base, &mut self.state, bundle, now) {
            Ok(ReceptionOutcome::Delete { index, reason_code }) => {
                if let Err(error) = self.bundle_deletion_procedure.delete(&self.management_information_base, &mut self.state, index, reason_code, now) {
                    return Err(BundleProtocolAgentError::ProcedureError(error));
                }
            },
            Ok(_) => {},
            Err(ProcedureError::BundlePoolFull) => {},
            Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
        }

        self.process().await
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub async fn poll(&mut self) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let now = self.clock.now();

        while let Some(index) = self.bundle_expiration_procedure.expire(&self.state, now) {
            if let Err(error) = self.bundle_deletion_procedure.delete(&self.management_information_base, &mut self.state, index, StatusReportReasonCode::LifetimeExpired, now) {
                return Err(BundleProtocolAgentError::ProcedureError(error));
            }
        }

        while let Some(index) = self.state.stored_bundles.iter().position(|stored_bundle| match &stored_bundle.state {
            Some(bundle_state) => bundle_state.retention_constraints.custody_accepted && bundle_state.custody_transfer_timer.is_some_and(|custody_transfer_timer| custody_transfer_timer <= now.seconds),
            None => false,
        }) {
            match self.custody_transfer_failure_procedure.fail(&self.management_information_base, &mut self.state, index, None) {
                Ok(CustodyTransferFailureOutcome::Reforward) => {
                    if let Err(error) = self.forward(index, now) {
                        return Err(BundleProtocolAgentError::ProcedureError(error));
                    }
                },
                Ok(CustodyTransferFailureOutcome::Released) => {},
                Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
            }
        }

        loop {
            match self.aggregate_custody_signal_generation_procedure.generate(&self.management_information_base, &mut self.state, now) {
                Ok(Some(_)) => {},
                Ok(None) => {
                    if self.state.pending_aggregate_custody_signals.iter().all(|pending| match pending.status {
                        Some(status) => status.aggregate_custody_signal_generation_deadline > now.seconds,
                        None => true,
                    }) {
                        break;
                    }
                },
                Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
            }
        }

        for index in 0..self.state.stored_bundles.len() {
            let contraindicated = match &self.state.stored_bundles[index].state {
                Some(bundle_state) => bundle_state.forwarding == Forwarding::Contraindicated,
                None => false,
            };

            if contraindicated && let Err(error) = self.forward(index, now) {
                return Err(BundleProtocolAgentError::ProcedureError(error));
            }
        }

        self.process().await
    }

    async fn process(&mut self) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        loop {
            let now = self.clock.now();

            if let Some(index) = self.find(|bundle_state| bundle_state.retention_constraints.dispatch_pending) {
                if let Err(error) = self.dispatch(index, now) {
                    return Err(BundleProtocolAgentError::ProcedureError(error));
                }

                continue;
            }

            if let Some(index) = self.find(|bundle_state| bundle_state.forwarding == Forwarding::Pending) {
                if let Err(error) = self.forward(index, now) {
                    return Err(BundleProtocolAgentError::ProcedureError(error));
                }

                continue;
            }

            if let Some(index) = self.next_queued_bundle() {
                if let Err(error) = self.transmit(index, now).await {
                    return Err(error);
                }

                continue;
            }

            let pending_delivery = (0..self.state.stored_bundles.len())
                .filter(|index| match &self.state.stored_bundles[*index].state {
                    Some(bundle_state) => bundle_state.delivery == Delivery::Pending,
                    None => false,
                })
                .min_by_key(|index| match &self.state.stored_bundles[*index].state {
                    Some(bundle_state) => bundle_state.reception_number,
                    None => u64::MAX,
                });

            if let Some(index) = pending_delivery {
                if let Err(error) = self.deliver(index).await {
                    return Err(error);
                }

                continue;
            }

            return Ok(());
        }
    }

    fn find(&self, predicate: impl Fn(&BundleState<Route::Neighbor>) -> bool) -> Option<usize> {
        self.state.stored_bundles.iter().position(|stored_bundle| match &stored_bundle.state {
            Some(bundle_state) => predicate(bundle_state),
            None => false,
        })
    }

    fn dispatch(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<(), ProcedureError> {
        let dispatching_outcome = match self.bundle_dispatching_procedure.dispatch(&self.management_information_base, &mut self.state, index) {
            Ok(dispatching_outcome) => dispatching_outcome,
            Err(error) => return Err(error),
        };

        if dispatching_outcome.forward
            && let Err(error) = self.forward(index, now)
        {
            return Err(error);
        }

        if dispatching_outcome.deliver {
            let mut index = index;

            loop {
                let delivery_outcome = match self.local_bundle_delivery_procedure.deliver(&self.management_information_base, &mut self.state, index) {
                    Ok(delivery_outcome) => delivery_outcome,
                    Err(ProcedureError::UnknownBundle) => return Ok(()),
                    Err(error) => return Err(error),
                };

                match delivery_outcome {
                    DeliveryOutcome::Reassemble => match self.application_data_unit_reassembly_procedure.reassemble(&mut self.state, index) {
                        Ok(Some(reassembled)) => index = reassembled,
                        Ok(None) => return Ok(()),
                        Err(error) => return Err(error),
                    },
                    DeliveryOutcome::CustodySignal => return self.receive_custody_signal(index, now),
                    DeliveryOutcome::AggregateCustodySignal => return self.receive_aggregate_custody_signal(index, now),
                    _ => return Ok(()),
                }
            }
        }

        Ok(())
    }

    fn receive_custody_signal(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<(), ProcedureError> {
        let custody_signal_outcome = match self.reception_of_custody_signals_procedure.receive(&mut self.state, index) {
            Ok(custody_signal_outcome) => custody_signal_outcome,
            Err(error) => return Err(error),
        };

        let subject = match custody_signal_outcome.index {
            Some(subject) => subject,
            None => return Ok(()),
        };

        if custody_signal_outcome.custody_transfer_succeeded {
            return self.custody_transfer_success_procedure.succeed(&mut self.state, subject);
        }

        match self.custody_transfer_failure_procedure.fail(&self.management_information_base, &mut self.state, subject, Some(custody_signal_outcome.reason_code)) {
            Ok(CustodyTransferFailureOutcome::Reforward) => self.forward(subject, now),
            Ok(CustodyTransferFailureOutcome::Released) => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn receive_aggregate_custody_signal(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<(), ProcedureError> {
        let aggregate_custody_signal_outcome = match self.reception_of_aggregate_custody_signals_procedure.receive(&self.state, index) {
            Ok(aggregate_custody_signal_outcome) => aggregate_custody_signal_outcome,
            Err(error) => return Err(error),
        };

        let mut start = 0;

        loop {
            let subject = match self.reception_of_aggregate_custody_signals_procedure.subject(&self.state, index, start) {
                Ok(Some(subject)) => subject,
                Ok(None) => break,
                Err(error) => return Err(error),
            };

            start = subject + 1;

            if aggregate_custody_signal_outcome.custody_transfer_succeeded {
                if let Err(error) = self.custody_transfer_success_procedure.succeed(&mut self.state, subject) {
                    return Err(error);
                }

                continue;
            }

            match self.custody_transfer_failure_procedure.fail(&self.management_information_base, &mut self.state, subject, Some(aggregate_custody_signal_outcome.reason_code)) {
                Ok(CustodyTransferFailureOutcome::Reforward) => {
                    if let Err(error) = self.forward(subject, now) {
                        return Err(error);
                    }
                },
                Ok(CustodyTransferFailureOutcome::Released) => {},
                Err(error) => return Err(error),
            }
        }

        self.reception_of_aggregate_custody_signals_procedure.received(&mut self.state, index)
    }

    fn forward(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<(), ProcedureError> {
        let forwarding_outcome = match self.bundle_forwarding_procedure.forward(&self.management_information_base, &mut self.routing, &mut self.state, index, now) {
            Ok(forwarding_outcome) => forwarding_outcome,
            Err(error) => return Err(error),
        };

        match forwarding_outcome {
            ForwardingOutcome::Forward { custody_transfer_requested, .. } => {
                let mut index = index;

                if custody_transfer_requested {
                    index = match self.transfer_custody(index, now) {
                        Ok(index) => index,
                        Err(error) => return Err(error),
                    };
                }

                let mut copy_index = 0;

                while let Some(neighbor) = self.routing.additional_neighbor(copy_index) {
                    if let Err(error) = self.bundle_forwarding_procedure.copy(&mut self.state, index, neighbor) {
                        return Err(error);
                    }

                    copy_index += 1;
                }

                Ok(())
            },
            ForwardingOutcome::Fragment { maximum_bundle_length } => match self.bundle_fragmentation_procedure.fragment(&mut self.state, index, maximum_bundle_length) {
                Ok((first, second)) => {
                    if let Err(error) = self.forward(first, now) {
                        return Err(error);
                    }

                    self.forward(second, now)
                },
                Err(ProcedureError::BundleCannotBeFragmented) => self.contraindicate(index, StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute, false, now),
                Err(error) => Err(error),
            },
            ForwardingOutcome::Contraindicated { reason_code, declare_failure } => self.contraindicate(index, reason_code, declare_failure, now),
        }
    }

    fn contraindicate(&mut self, index: usize, reason_code: StatusReportReasonCode, declare_failure: bool, now: DelayTolerantNetworkingTime) -> Result<(), ProcedureError> {
        match self.forwarding_contraindicated_procedure.contraindicate(&mut self.state, index, declare_failure) {
            Ok(ForwardingContraindicatedOutcome::ForwardingFailed) => {
                let forwarding_failed_outcome = match self.forwarding_failed_procedure.fail(&self.management_information_base, &mut self.state, index, reason_code, now) {
                    Ok(forwarding_failed_outcome) => forwarding_failed_outcome,
                    Err(error) => return Err(error),
                };

                if forwarding_failed_outcome.delete
                    && let Err(error) = self.bundle_deletion_procedure.delete(&self.management_information_base, &mut self.state, index, reason_code, now)
                {
                    return Err(error);
                }

                Ok(())
            },
            Ok(ForwardingContraindicatedOutcome::Waiting { custody_transfer_requested }) => {
                if custody_transfer_requested {
                    return match self.transfer_custody(index, now) {
                        Ok(_) => Ok(()),
                        Err(error) => Err(error),
                    };
                }

                Ok(())
            },
            Err(error) => Err(error),
        }
    }

    fn transfer_custody(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<usize, ProcedureError> {
        match self.custody_transfer_procedure.decide(&self.management_information_base, &self.state, index) {
            Ok(true) => {
                let custody_acceptance_outcome = match self.custody_acceptance_procedure.accept(&self.management_information_base, &mut self.state, index, now) {
                    Ok(custody_acceptance_outcome) => custody_acceptance_outcome,
                    Err(error) => return Err(error),
                };

                if !self.management_information_base.aggregate_custody_signals_enabled() {
                    return Ok(custody_acceptance_outcome.index);
                }

                self.custody_transfer_enhancement_procedure.enhance(&self.management_information_base, &mut self.state, custody_acceptance_outcome.index)
            },
            Ok(false) => Ok(index),
            Err(error) => Err(error),
        }
    }

    fn next_queued_bundle(&self) -> Option<usize> {
        let extended_class_of_service_block_type_code = self.management_information_base.extended_class_of_service_block_type_code();

        (0..self.state.stored_bundles.len())
            .filter_map(|index| {
                let reception_number = match &self.state.stored_bundles[index].state {
                    Some(bundle_state) => match bundle_state.forwarding {
                        Forwarding::Queued { .. } => bundle_state.reception_number,
                        _ => return None,
                    },
                    None => return None,
                };

                let bundle = match decode_slot(self.state.stored_bundles, index) {
                    Ok(bundle) => bundle,
                    Err(_) => return None,
                };

                let extended_class_of_service = bundle.extended_class_of_service_block(extended_class_of_service_block_type_code).unwrap_or_default();

                let (class_of_service, ordinal) = match extended_class_of_service {
                    Some(extended_class_of_service) if extended_class_of_service.critical() => (2, 254),
                    _ => match bundle.primary_bundle_block.bundle_processing_control_flags.priority() {
                        Priority::Expedited => (2, extended_class_of_service.map_or(0, |extended_class_of_service| extended_class_of_service.ordinal)),
                        Priority::Normal => (1, 0),
                        _ => (0, 0),
                    },
                };

                Some((index, class_of_service, ordinal, reception_number))
            })
            .max_by_key(|(_, class_of_service, ordinal, reception_number)| (*class_of_service, *ordinal, core::cmp::Reverse(*reception_number)))
            .map(|(index, _, _, _)| index)
    }

    async fn transmit(&mut self, index: usize, now: DelayTolerantNetworkingTime) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let neighbor = match &self.state.stored_bundles[index].state {
            Some(bundle_state) => match bundle_state.forwarding {
                Forwarding::Queued { neighbor, .. } => neighbor,
                _ => return Ok(()),
            },
            None => return Ok(()),
        };

        let convergence_layer_request = ConvergenceLayerRequest {
            neighbor,
            bundle: self.state.stored_bundles[index].bytes(),
        };

        if let Err(error) = self.convergence_layer.send(&convergence_layer_request).await {
            return Err(BundleProtocolAgentError::ConvergenceLayerError(error));
        }

        if let Ok(bundle) = decode_stored_bundle(&self.state, index) {
            let extended_class_of_service = bundle.extended_class_of_service_block(self.management_information_base.extended_class_of_service_block_type_code()).unwrap_or_default();

            self.routing.transmitted(neighbor, &bundle, extended_class_of_service.as_ref(), self.state.stored_bundles[index].length);
        }

        match self.bundle_forwarding_procedure.conclude(&self.management_information_base, &mut self.state, index, now) {
            Ok(_) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    async fn deliver(&mut self, index: usize) -> Result<(), BundleProtocolAgentError<UserError, ConvergenceLayerError>> {
        let now = self.clock.now();

        {
            let bundle_delivery_indication = match self.local_bundle_delivery_procedure.indication(&self.state, index, now) {
                Ok(bundle_delivery_indication) => bundle_delivery_indication,
                Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
            };

            if let Err(error) = self.user.send(&bundle_delivery_indication).await {
                return Err(BundleProtocolAgentError::UserError(error));
            }
        }

        match self.local_bundle_delivery_procedure.delivered(&self.management_information_base, &mut self.state, index, now) {
            Ok(_) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }
}

impl<'s, 'p, Mib, AgentClock, Route, ConvergenceLayer, User, UserError, ConvergenceLayerError> Sender<ConvergenceLayerIndication<'p>> for BundleProtocolAgent<'s, Mib, AgentClock, Route, ConvergenceLayer, User>
where
    Mib: ManagementInformationBase,
    AgentClock: Clock,
    Route: Routing,
    ConvergenceLayer: for<'q> Sender<ConvergenceLayerRequest<'q, Route::Neighbor>, Error = ConvergenceLayerError>,
    User: Sender<LocalBundleIdentifierIndication, Error = UserError> + for<'q> Sender<BundleDeliveryIndication<'q>, Error = UserError>,
{
    type Error = BundleProtocolAgentError<UserError, ConvergenceLayerError>;

    /// RFC 5050 - 7.2 Summary of Convergence Layer Services
    async fn send(&mut self, convergence_layer_indication: &ConvergenceLayerIndication<'p>) -> Result<(), Self::Error> {
        self.bundle_indication(convergence_layer_indication.bundle).await
    }
}

impl<'s, 'p, Mib, AgentClock, Route, ConvergenceLayer, User, UserError, ConvergenceLayerError> Sender<SendRequest<'p>> for BundleProtocolAgent<'s, Mib, AgentClock, Route, ConvergenceLayer, User>
where
    Mib: ManagementInformationBase,
    AgentClock: Clock,
    Route: Routing,
    ConvergenceLayer: for<'q> Sender<ConvergenceLayerRequest<'q, Route::Neighbor>, Error = ConvergenceLayerError>,
    User: Sender<LocalBundleIdentifierIndication, Error = UserError> + for<'q> Sender<BundleDeliveryIndication<'q>, Error = UserError>,
{
    type Error = BundleProtocolAgentError<UserError, ConvergenceLayerError>;

    /// CCSDS 734.2-B-1 - 4.4.4 Send.request
    async fn send(&mut self, send_request: &SendRequest<'p>) -> Result<(), Self::Error> {
        self.send_request(send_request).await
    }
}
