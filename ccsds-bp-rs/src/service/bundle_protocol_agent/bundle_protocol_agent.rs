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
use crate::service::bundle_protocol_agent::BundleProtocolAgentOutput;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
use crate::service::bundle_protocol_service::poll_request::PollRequest;
use crate::service::bundle_protocol_service::register_request::RegisterRequest;
use crate::service::bundle_protocol_service::send_request::SendRequest;

/// RFC 5050 - 5 Bundle Processing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingOutput<Neighbor> {
    ConvergenceLayerRequest { index: usize, neighbor: Neighbor, now: DelayTolerantNetworkingTime },
    BundleDeliveryIndication { index: usize, now: DelayTolerantNetworkingTime },
}

/// RFC 5050 - 5 Bundle Processing
pub struct BundleProtocolAgent<'s, Mib, AgentClock, Route: Routing> {
    pub management_information_base: Mib,
    pub clock: AgentClock,
    pub routing: Route,
    pub state: BundleProtocolAgentState<'s, Route::Neighbor>,
    pending_output: Option<PendingOutput<Route::Neighbor>>,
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

impl<'s, Mib, AgentClock, Route: Routing> BundleProtocolAgent<'s, Mib, AgentClock, Route> {
    /// RFC 5050 - 5 Bundle Processing
    pub fn new(management_information_base: Mib, clock: AgentClock, routing: Route, state: BundleProtocolAgentState<'s, Route::Neighbor>) -> Self {
        Self {
            management_information_base,
            clock,
            routing,
            state,
            pending_output: None,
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

impl<'s, Mib, AgentClock, Route> BundleProtocolAgent<'s, Mib, AgentClock, Route>
where
    Mib: ManagementInformationBase,
    AgentClock: Clock,
    Route: Routing,
{
    /// CCSDS 734.2-B-1 - 4.4.1 Register.request
    pub fn register_request(&mut self, register_request: RegisterRequest) -> Result<(), BundleProtocolAgentError> {
        match self.registration_procedure.register(&mut self.state, &register_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.2 Deregister.request
    pub fn deregister_request(&mut self, deregister_request: DeregisterRequest) -> Result<(), BundleProtocolAgentError> {
        match self.registration_procedure.deregister(&mut self.state, &deregister_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
    pub fn change_registration_state_request(&mut self, change_registration_state_request: ChangeRegistrationStateRequest) -> Result<(), BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

        match self.registration_procedure.change_registration_state(&mut self.state, &change_registration_state_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.4 Send.request
    pub fn send_request<ApplicationDataUnit: AsRef<[u8]>>(&mut self, send_request: SendRequest<'_, ApplicationDataUnit>) -> Result<LocalBundleIdentifierIndication, BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

        let now = self.clock.now();

        match self.bundle_transmission_procedure.transmit(&self.management_information_base, &mut self.state, &send_request, now) {
            Ok((_, local_bundle_identifier)) => Ok(LocalBundleIdentifierIndication::new(local_bundle_identifier)),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.5 Cancel.request
    pub fn cancel_request(&mut self, cancel_request: CancelRequest) -> Result<(), BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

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

        Ok(())
    }

    /// CCSDS 734.2-B-1 - 4.4.6 Poll.request
    pub fn poll_request(&mut self, poll_request: PollRequest) -> Result<(), BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

        let index = match self.polling_procedure.poll(&self.state, &poll_request.destination_communications_endpoint_identifier) {
            Ok(Some(index)) => index,
            Ok(None) => return Ok(()),
            Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
        };

        match self.state.bundle_state_mut(index) {
            Ok(bundle_state) => {
                bundle_state.delivery = Delivery::Pending;

                Ok(())
            },
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// RFC 5050 - 7.2 Summary of Convergence Layer Services
    pub fn receive(&mut self, bundle: &[u8]) -> Result<(), BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

        let now = self.clock.now();

        match self.bundle_reception_procedure.receive(&self.management_information_base, &mut self.state, bundle, now) {
            Ok(ReceptionOutcome::Delete { index, reason_code }) => {
                if let Err(error) = self.bundle_deletion_procedure.delete(&self.management_information_base, &mut self.state, index, reason_code, now) {
                    return Err(BundleProtocolAgentError::ProcedureError(error));
                }

                Ok(())
            },
            Ok(_) | Err(ProcedureError::BundlePoolFull) => Ok(()),
            Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
        }
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub fn expire_timers(&mut self) -> Result<(), BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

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

        Ok(())
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub fn next_expiration(&self) -> Option<DelayTolerantNetworkingTime> {
        let bundle_expiration = self.bundle_expiration_procedure.next_expiration(&self.state);
        let custody_transfer_timers = self.state.stored_bundles.iter().filter_map(|stored_bundle| match &stored_bundle.state {
            Some(bundle_state) if bundle_state.retention_constraints.custody_accepted => bundle_state.custody_transfer_timer,
            _ => None,
        });
        let aggregate_custody_signal_generation_deadlines = self.state.pending_aggregate_custody_signals.iter().filter_map(|pending| pending.status.map(|status| status.aggregate_custody_signal_generation_deadline));

        bundle_expiration.into_iter().chain(custody_transfer_timers).chain(aggregate_custody_signal_generation_deadlines).min().map(|seconds| DelayTolerantNetworkingTime { seconds, nanoseconds: 0 })
    }

    /// RFC 5050 - 5 Bundle Processing
    pub fn poll(&mut self) -> Result<Option<BundleProtocolAgentOutput<'_, Route::Neighbor>>, BundleProtocolAgentError> {
        if let Err(error) = self.conclude() {
            return Err(error);
        }

        let pending_output = match self.process() {
            Ok(Some(pending_output)) => pending_output,
            Ok(None) => return Ok(None),
            Err(error) => return Err(BundleProtocolAgentError::ProcedureError(error)),
        };

        match pending_output {
            PendingOutput::ConvergenceLayerRequest { index, neighbor, .. } => {
                self.pending_output = Some(pending_output);

                Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(ConvergenceLayerRequest {
                    neighbor,
                    bundle: self.state.stored_bundles[index].bytes(),
                })))
            },
            PendingOutput::BundleDeliveryIndication { index, now } => match self.local_bundle_delivery_procedure.indication(&self.state, index, now) {
                Ok(bundle_delivery_indication) => {
                    self.pending_output = Some(pending_output);

                    Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication)))
                },
                Err(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
            },
        }
    }

    /// RFC 5050 - 5.4 Bundle Forwarding
    fn conclude(&mut self) -> Result<(), BundleProtocolAgentError> {
        let result = match self.pending_output.take() {
            Some(PendingOutput::ConvergenceLayerRequest { index, neighbor, now }) => {
                if let Ok(bundle) = decode_stored_bundle(&self.state, index) {
                    let extended_class_of_service = bundle.extended_class_of_service_block(self.management_information_base.extended_class_of_service_block_type_code()).unwrap_or_default();

                    self.routing.transmitted(neighbor, &bundle, extended_class_of_service.as_ref(), self.state.stored_bundles[index].length);
                }

                self.bundle_forwarding_procedure.conclude(&self.management_information_base, &mut self.state, index, now).err()
            },
            Some(PendingOutput::BundleDeliveryIndication { index, now }) => self.local_bundle_delivery_procedure.delivered(&self.management_information_base, &mut self.state, index, now).err(),
            None => None,
        };

        match result {
            Some(error) => Err(BundleProtocolAgentError::ProcedureError(error)),
            None => Ok(()),
        }
    }

    /// RFC 5050 - 5 Bundle Processing
    fn process(&mut self) -> Result<Option<PendingOutput<Route::Neighbor>>, ProcedureError> {
        loop {
            let now = self.clock.now();

            if let Some(index) = self.find(|bundle_state| bundle_state.retention_constraints.dispatch_pending) {
                if let Err(error) = self.dispatch(index, now) {
                    return Err(error);
                }

                continue;
            }

            if let Some(index) = self.find(|bundle_state| bundle_state.forwarding == Forwarding::Pending) {
                if let Err(error) = self.forward(index, now) {
                    return Err(error);
                }

                continue;
            }

            if let Some((index, neighbor)) = self.next_queued_bundle() {
                return Ok(Some(PendingOutput::ConvergenceLayerRequest { index, neighbor, now }));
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

            return Ok(pending_delivery.map(|index| PendingOutput::BundleDeliveryIndication { index, now }));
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

    fn next_queued_bundle(&self) -> Option<(usize, Route::Neighbor)> {
        let extended_class_of_service_block_type_code = self.management_information_base.extended_class_of_service_block_type_code();

        (0..self.state.stored_bundles.len())
            .filter_map(|index| {
                let (neighbor, reception_number) = match &self.state.stored_bundles[index].state {
                    Some(bundle_state) => match bundle_state.forwarding {
                        Forwarding::Queued { neighbor, .. } => (neighbor, bundle_state.reception_number),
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

                Some((index, neighbor, class_of_service, ordinal, reception_number))
            })
            .max_by_key(|(_, _, class_of_service, ordinal, reception_number)| (*class_of_service, *ordinal, core::cmp::Reverse(*reception_number)))
            .map(|(index, neighbor, _, _, _)| (index, neighbor))
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignalStatus;
    use crate::function::test::SINGLETON;
    use crate::function::test::forward_to;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentError;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentOutput;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
    use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
    use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
    use crate::service::bundle_protocol_service::poll_request::PollRequest;
    use crate::service::bundle_protocol_service::register_request::RegisterRequest;
    use crate::service::test::activate;
    use crate::service::test::agents;
    use crate::service::test::destination;
    use crate::service::test::send_request;

    #[test]
    fn returns_the_local_bundle_identifier() {
        agents!(sender, receiver, forward_to(2));

        assert_eq!(sender.agent.send_request(send_request(SINGLETON, 100, b"first")), Ok(LocalBundleIdentifierIndication::new(0)));
        assert_eq!(sender.agent.send_request(send_request(SINGLETON, 100, b"second")), Ok(LocalBundleIdentifierIndication::new(1)));
        assert_eq!(stored_bundle_count(&sender.agent.state), 2);
        assert_eq!(receiver.agent.poll(), Ok(None));
    }

    #[test]
    fn concludes_forwarding_after_the_bundle_is_returned() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();

        match sender.agent.poll() {
            Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request))) => {
                assert_eq!(convergence_layer_request.neighbor, 2);
                receiver.agent.receive(convergence_layer_request.bundle).unwrap();
            },
            output => panic!("{output:?}"),
        }

        assert_eq!(stored_bundle_count(&sender.agent.state), 1);
        assert_eq!(sender.agent.poll(), Ok(None));
        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(stored_bundle_count(&receiver.agent.state), 1);
    }

    #[test]
    fn concludes_the_previous_output_before_the_next_input() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();

        assert!(matches!(sender.agent.poll(), Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(_)))));

        sender.agent.expire_timers().unwrap();

        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(receiver.agent.poll(), Ok(None));
    }

    #[test]
    fn delivers_a_polled_bundle_to_a_passive_registration() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.drain();
        receiver.agent.receive(&sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]]).unwrap();

        assert_eq!(receiver.agent.poll(), Ok(None));

        receiver.agent.poll_request(PollRequest::new(destination())).unwrap();

        match receiver.agent.poll() {
            Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication))) => assert_eq!(bundle_delivery_indication.application_data_unit, b"hello"),
            output => panic!("{output:?}"),
        }

        assert_eq!(receiver.agent.poll(), Ok(None));
        assert_eq!(stored_bundle_count(&receiver.agent.state), 0);

        receiver.agent.poll_request(PollRequest::new(destination())).unwrap();

        assert_eq!(receiver.agent.poll(), Ok(None));
    }

    #[test]
    fn registers_and_deregisters() {
        agents!(sender, receiver, forward_to(2));

        receiver.agent.deregister_request(DeregisterRequest::new(destination())).unwrap();

        assert_eq!(receiver.agent.change_registration_state_request(activate()), Err(BundleProtocolAgentError::ProcedureError(ProcedureError::NotRegistered)));

        receiver.agent.register_request(RegisterRequest::new(DeliveryFailureAction::Abandon, destination())).unwrap();

        assert_eq!(receiver.agent.change_registration_state_request(activate()), Ok(()));
        assert_eq!(sender.agent.poll(), Ok(None));
    }

    #[test]
    fn cancels_a_bundle_not_yet_forwarded() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.agent.cancel_request(CancelRequest::new(0)).unwrap();

        assert_eq!(sender.agent.poll(), Ok(None));
        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(receiver.agent.poll(), Ok(None));
    }

    #[test]
    fn reports_next_expiration() {
        agents!(sender, receiver, forward_to(2));

        assert_eq!(sender.agent.next_expiration(), None);

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();

        assert_eq!(sender.agent.next_expiration(), Some(time(111)));

        if let Some(bundle_state) = &mut sender.agent.state.stored_bundles[0].state {
            bundle_state.retention_constraints.custody_accepted = true;
            bundle_state.custody_transfer_timer = Some(50);
        }

        assert_eq!(sender.agent.next_expiration(), Some(time(50)));

        sender.agent.state.pending_aggregate_custody_signals[1].status = Some(PendingAggregateCustodySignalStatus {
            custody_transfer_succeeded: true,
            reason_code: CustodySignalReasonCode::NoAdditionalInformation,
            aggregate_custody_signal_generation_deadline: 30,
        });

        assert_eq!(sender.agent.next_expiration(), Some(time(30)));
        assert_eq!(receiver.agent.next_expiration(), None);
    }
}
