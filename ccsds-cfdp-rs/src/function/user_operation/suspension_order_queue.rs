use crate::function::user_operation::UserOperationError;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::resume_request::ResumeRequest;
use crate::service::cfdp_service::suspend_request::SuspendRequest;

/// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuspensionOrderOrigin {
    LocalUser,
    RemoteUser(u64),
    Fault,
}

/// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuspensionOrder {
    pub transaction_identifier: TransactionIdentifier,
    pub origin: SuspensionOrderOrigin,
}

/// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
#[derive(Debug)]
pub struct SuspensionOrderQueue<'s> {
    suspension_orders: &'s mut [Option<SuspensionOrder>],
}

impl<'s> SuspensionOrderQueue<'s> {
    /// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
    pub fn new(suspension_orders: &'s mut [Option<SuspensionOrder>]) -> Self {
        Self { suspension_orders }
    }

    /// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
    pub fn is_suspended(&self, transaction_identifier: TransactionIdentifier) -> bool {
        self.suspension_orders.iter().flatten().any(|suspension_order| suspension_order.transaction_identifier == transaction_identifier)
    }

    /// Records a suspension order, and returns the Suspend.request to submit when it is the first for the transaction.
    pub fn suspend(&mut self, suspension_order: SuspensionOrder) -> Result<Option<SuspendRequest>, UserOperationError> {
        if self.suspension_orders.contains(&Some(suspension_order)) {
            return Ok(None);
        }

        let suspended = self.is_suspended(suspension_order.transaction_identifier);

        match self.suspension_orders.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(suspension_order),
            None => return Err(UserOperationError::SuspensionOrderPoolFull),
        }

        if suspended { Ok(None) } else { Ok(Some(SuspendRequest::new(suspension_order.transaction_identifier))) }
    }

    /// Reverses a suspension order, and returns the Resume.request to submit when none remains for the transaction.
    pub fn resume(&mut self, suspension_order: SuspensionOrder) -> Option<ResumeRequest> {
        match self.suspension_orders.iter_mut().find(|slot| **slot == Some(suspension_order)) {
            Some(slot) => *slot = None,
            None => return None,
        }

        if self.is_suspended(suspension_order.transaction_identifier) {
            return None;
        }

        Some(ResumeRequest::new(suspension_order.transaction_identifier))
    }

    /// Discards every suspension order of a transaction that has finished.
    pub fn discard(&mut self, transaction_identifier: TransactionIdentifier) {
        for slot in self.suspension_orders.iter_mut() {
            if slot.is_some_and(|suspension_order| suspension_order.transaction_identifier == transaction_identifier) {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::UserOperationError;
    use crate::function::user_operation::suspension_order_queue::SuspensionOrder;
    use crate::function::user_operation::suspension_order_queue::SuspensionOrderOrigin;
    use crate::function::user_operation::suspension_order_queue::SuspensionOrderQueue;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::resume_request::ResumeRequest;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;

    const ORIGINATING: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 300,
    };
    const OTHER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 2,
        transaction_sequence_number: 5,
    };

    #[test]
    fn resumes_when_every_order_is_reversed() {
        let mut suspension_orders = [None; 2];
        let mut suspension_order_queue = SuspensionOrderQueue::new(&mut suspension_orders);
        let remote = SuspensionOrder {
            transaction_identifier: ORIGINATING,
            origin: SuspensionOrderOrigin::RemoteUser(3),
        };
        let fault = SuspensionOrder {
            transaction_identifier: ORIGINATING,
            origin: SuspensionOrderOrigin::Fault,
        };
        let local = SuspensionOrder {
            transaction_identifier: ORIGINATING,
            origin: SuspensionOrderOrigin::LocalUser,
        };

        assert_eq!(suspension_order_queue.suspend(remote), Ok(Some(SuspendRequest::new(ORIGINATING))));
        assert_eq!(suspension_order_queue.suspend(remote), Ok(None));
        assert_eq!(suspension_order_queue.suspend(fault), Ok(None));
        assert_eq!(suspension_order_queue.suspend(local), Err(UserOperationError::SuspensionOrderPoolFull));
        assert_eq!(suspension_order_queue.resume(local), None);
        assert_eq!(suspension_order_queue.resume(remote), None);
        assert!(suspension_order_queue.is_suspended(ORIGINATING));
        assert_eq!(suspension_order_queue.resume(fault), Some(ResumeRequest::new(ORIGINATING)));
        assert!(!suspension_order_queue.is_suspended(ORIGINATING));
    }

    #[test]
    fn discards_the_orders_of_a_finished_transaction() {
        let mut suspension_orders = [None; 2];
        let mut suspension_order_queue = SuspensionOrderQueue::new(&mut suspension_orders);

        for transaction_identifier in [ORIGINATING, OTHER] {
            assert!(
                suspension_order_queue
                    .suspend(SuspensionOrder {
                        transaction_identifier,
                        origin: SuspensionOrderOrigin::Fault,
                    })
                    .is_ok()
            );
        }

        suspension_order_queue.discard(ORIGINATING);

        assert!(!suspension_order_queue.is_suspended(ORIGINATING));
        assert!(suspension_order_queue.is_suspended(OTHER));
    }
}
