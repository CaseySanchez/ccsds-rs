pub use crate::function::transaction::TransactionError;

use crate::function::transaction::Notice;

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[derive(Debug)]
pub struct NoticeOutbox<'s> {
    notices: &'s mut [Option<Notice>],
    first: usize,
    length: usize,
}

impl<'s> NoticeOutbox<'s> {
    pub fn new(notices: &'s mut [Option<Notice>]) -> Self {
        Self { notices, first: 0, length: 0 }
    }

    pub fn push(&mut self, notice: Notice) -> Result<(), TransactionError> {
        if self.length == self.notices.len() {
            return Err(TransactionError::NoticeOutboxFull);
        }

        let index = (self.first + self.length) % self.notices.len();

        self.notices[index] = Some(notice);
        self.length += 1;

        Ok(())
    }

    pub fn pop(&mut self) -> Option<Notice> {
        if self.length == 0 {
            return None;
        }

        let notice = self.notices[self.first].take();

        self.first = (self.first + 1) % self.notices.len();
        self.length -= 1;

        notice
    }

    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    pub fn clear(&mut self) {
        while self.pop().is_some() {}
    }
}

#[cfg(test)]
mod test {
    use crate::function::transaction::Notice;
    use crate::function::transaction::TransactionError;
    use crate::function::transaction::notice_outbox::NoticeOutbox;
    use crate::service::cfdp_service::TransactionIdentifier;

    fn notice(transaction_sequence_number: u64) -> Notice {
        Notice::Transaction {
            transaction_identifier: TransactionIdentifier::new(1, transaction_sequence_number),
        }
    }

    #[test]
    fn returns_notices_in_order() {
        let mut notices = [None; 2];
        let mut notice_outbox = NoticeOutbox::new(&mut notices);

        assert_eq!(notice_outbox.push(notice(1)), Ok(()));
        assert_eq!(notice_outbox.push(notice(2)), Ok(()));
        assert_eq!(notice_outbox.push(notice(3)), Err(TransactionError::NoticeOutboxFull));
        assert_eq!(notice_outbox.pop(), Some(notice(1)));
        assert_eq!(notice_outbox.push(notice(3)), Ok(()));
        assert_eq!(notice_outbox.pop(), Some(notice(2)));
        assert_eq!(notice_outbox.pop(), Some(notice(3)));
        assert_eq!(notice_outbox.pop(), None);
        assert_eq!(notice_outbox.push(notice(4)), Ok(()));

        notice_outbox.clear();

        assert_eq!(notice_outbox.pop(), None);
        assert_eq!(NoticeOutbox::new(&mut []).push(notice(1)), Err(TransactionError::NoticeOutboxFull));
    }
}
