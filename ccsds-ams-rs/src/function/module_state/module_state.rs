pub use crate::function::module_state::ModuleStateError;
pub use crate::function::module_state::NotedAssertion;
pub use crate::function::module_state::NotedModule;
pub use crate::function::module_state::PendingQuery;

use crate::function::module_state::NUMBER_OF_DELIVERY_VECTORS;

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
pub struct ModuleState<'s, Address> {
    pub unit_number: u16,
    pub module_number: u8,
    pub role_number: u8,
    pub noted_modules: &'s mut [Option<NotedModule<Address>>],
    pub noted_subscriptions: &'s mut [Option<NotedAssertion>],
    pub noted_invitations: &'s mut [Option<NotedAssertion>],
    pub pending_queries: &'s mut [Option<PendingQuery>],
}

impl<'s, Address> ModuleState<'s, Address> {
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub fn new(unit_number: u16, module_number: u8, role_number: u8, noted_modules: &'s mut [Option<NotedModule<Address>>], noted_subscriptions: &'s mut [Option<NotedAssertion>], noted_invitations: &'s mut [Option<NotedAssertion>], pending_queries: &'s mut [Option<PendingQuery>]) -> Self {
        Self {
            unit_number,
            module_number,
            role_number,
            noted_modules,
            noted_subscriptions,
            noted_invitations,
            pending_queries,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    pub fn note_module(&mut self, noted_module: NotedModule<Address>) -> Result<usize, ModuleStateError> {
        let index = match self.noted_module_index(noted_module.unit_number, noted_module.module_number) {
            Some(index) => Some(index),
            None => self.noted_modules.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.noted_modules[index] = Some(noted_module);

                Ok(index)
            },
            None => Err(ModuleStateError::PoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
    pub fn note_subscription(&mut self, noted_subscription: NotedAssertion) -> Result<(), ModuleStateError> {
        if usize::from(noted_subscription.delivery_vector_number) >= NUMBER_OF_DELIVERY_VECTORS {
            return Err(ModuleStateError::InvalidDeliveryVectorNumber);
        }

        let index = match self.noted_subscriptions.iter().position(|entry| is_same_assertion(entry, &noted_subscription)) {
            Some(index) => Some(index),
            None => self.noted_subscriptions.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.noted_subscriptions[index] = Some(noted_subscription);

                Ok(())
            },
            None => Err(ModuleStateError::PoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.12 Invitation Assertion
    pub fn note_invitation(&mut self, noted_invitation: NotedAssertion) -> Result<(), ModuleStateError> {
        if usize::from(noted_invitation.delivery_vector_number) >= NUMBER_OF_DELIVERY_VECTORS {
            return Err(ModuleStateError::InvalidDeliveryVectorNumber);
        }

        let index = match self.noted_invitations.iter().position(|entry| is_same_assertion(entry, &noted_invitation)) {
            Some(index) => Some(index),
            None => self.noted_invitations.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.noted_invitations[index] = Some(noted_invitation);

                Ok(())
            },
            None => Err(ModuleStateError::PoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn note_pending_query(&mut self, pending_query: PendingQuery) -> Result<(), ModuleStateError> {
        match self.pending_queries.iter_mut().find(|entry| entry.is_none()) {
            Some(entry) => {
                *entry = Some(pending_query);

                Ok(())
            },
            None => Err(ModuleStateError::PoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn forget_pending_query(&mut self, context: u32) -> Option<PendingQuery> {
        for entry in self.pending_queries.iter_mut() {
            if let Some(pending_query) = entry
                && pending_query.context == context
            {
                return entry.take();
            }
        }

        None
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn is_pending_query(&self, context: u32) -> bool {
        self.pending_queries.iter().flatten().any(|pending_query| pending_query.context == context)
    }

    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub fn noted_module_index(&self, unit_number: u16, module_number: u8) -> Option<usize> {
        self.noted_modules.iter().position(|entry| match entry {
            Some(noted_module) => noted_module.unit_number == unit_number && noted_module.module_number == module_number,
            None => false,
        })
    }

    /// CCSDS 735.1-B-1 - 4.2.6 Unregistration
    pub fn forget_module(&mut self, unit_number: u16, module_number: u8) -> Option<NotedModule<Address>> {
        match self.noted_module_index(unit_number, module_number) {
            Some(index) => self.noted_modules[index].take(),
            None => None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.11 Subscription Cancellation
    pub fn forget_subscription(&mut self, noted_subscription: &NotedAssertion) -> Option<NotedAssertion> {
        match self.noted_subscriptions.iter().position(|entry| is_same_assertion(entry, noted_subscription)) {
            Some(index) => self.noted_subscriptions[index].take(),
            None => None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    pub fn forget_invitation(&mut self, noted_invitation: &NotedAssertion) -> Option<NotedAssertion> {
        match self.noted_invitations.iter().position(|entry| is_same_assertion(entry, noted_invitation)) {
            Some(index) => self.noted_invitations[index].take(),
            None => None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.11 Subscription Cancellation
    pub fn is_noted_subscription(&self, noted_subscription: &NotedAssertion) -> bool {
        self.noted_subscriptions.iter().any(|entry| is_same_assertion(entry, noted_subscription))
    }

    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    pub fn is_noted_invitation(&self, noted_invitation: &NotedAssertion) -> bool {
        self.noted_invitations.iter().any(|entry| is_same_assertion(entry, noted_invitation))
    }

    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub fn noted_module(&self, index: usize) -> Option<&NotedModule<Address>> {
        match self.noted_modules.get(index) {
            Some(entry) => entry.as_ref(),
            None => None,
        }
    }
}

fn is_same_assertion(entry: &Option<NotedAssertion>, noted_assertion: &NotedAssertion) -> bool {
    match entry {
        Some(entry) => entry.asserting_unit_number == noted_assertion.asserting_unit_number && entry.asserting_module_number == noted_assertion.asserting_module_number && entry.subject_number == noted_assertion.subject_number && entry.continuum_number == noted_assertion.continuum_number && entry.unit_number == noted_assertion.unit_number && entry.role_number == noted_assertion.role_number,
        None => false,
    }
}

#[cfg(test)]
mod test {
    use crate::function::module_state::ModuleStateError;
    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::NotedModule;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;

    const ASSERTION: NotedAssertion = NotedAssertion {
        asserting_unit_number: 0,
        asserting_module_number: 2,
        subject_number: 5,
        continuum_number: 0,
        unit_number: 0,
        role_number: 0,
        delivery_vector_number: 1,
        priority: 8,
        flow_label: 0,
    };

    #[test]
    fn notes_and_finds_entries() {
        let mut noted_modules: [Option<NotedModule<u32>>; 1] = [None];
        let mut noted_subscriptions = [None; 1];
        let mut noted_invitations = [None; 1];
        let mut pending_queries = [None; 1];
        let mut module_state = ModuleState::new(0, 1, 2, &mut noted_modules, &mut noted_subscriptions, &mut noted_invitations, &mut pending_queries);
        let noted_module = NotedModule {
            unit_number: 3,
            module_number: 4,
            role_number: 5,
            meta_ams_address: None,
            best_fit_delivery_points: [None; 16],
        };

        assert_eq!(module_state.note_module(noted_module.clone()), Ok(0));
        assert_eq!(module_state.note_module(noted_module.clone()), Ok(0));
        assert_eq!(module_state.note_module(NotedModule { module_number: 6, ..noted_module.clone() }), Err(ModuleStateError::PoolFull));
        assert_eq!(module_state.noted_module_index(3, 4), Some(0));
        assert_eq!(module_state.noted_module_index(3, 5), None);
        assert_eq!(module_state.noted_module(0).unwrap().role_number, 5);
        assert_eq!(module_state.note_subscription(ASSERTION), Ok(()));
        assert_eq!(module_state.note_subscription(NotedAssertion { priority: 3, ..ASSERTION }), Ok(()));
        assert_eq!(module_state.note_subscription(NotedAssertion { subject_number: 6, ..ASSERTION }), Err(ModuleStateError::PoolFull));
        assert!(module_state.is_noted_subscription(&ASSERTION));
        assert!(!module_state.is_noted_subscription(&NotedAssertion { role_number: 1, ..ASSERTION }));
        assert_eq!(module_state.note_invitation(NotedAssertion { delivery_vector_number: 16, ..ASSERTION }), Err(ModuleStateError::InvalidDeliveryVectorNumber));
        assert_eq!(module_state.note_invitation(ASSERTION), Ok(()));
        assert_eq!(module_state.note_pending_query(PendingQuery { context: 7, deadline: None }), Ok(()));
        assert!(module_state.is_pending_query(7));
        assert_eq!(module_state.note_pending_query(PendingQuery { context: 8, deadline: None }), Err(ModuleStateError::PoolFull));
        assert_eq!(module_state.forget_pending_query(7), Some(PendingQuery { context: 7, deadline: None }));
        assert!(!module_state.is_pending_query(7));
        assert_eq!(module_state.forget_pending_query(7), None);
        assert!(module_state.is_noted_invitation(&ASSERTION));
        assert_eq!(module_state.forget_invitation(&ASSERTION), Some(ASSERTION));
        assert_eq!(module_state.forget_invitation(&ASSERTION), None);
        assert_eq!(module_state.forget_subscription(&ASSERTION), Some(NotedAssertion { priority: 3, ..ASSERTION }));
        assert_eq!(module_state.forget_module(3, 4), Some(noted_module));
        assert_eq!(module_state.forget_module(3, 4), None);
    }
}
