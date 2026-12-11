use crate::service::ControlCommand;

/// CCSDS 232.1-B-2 - 5.1.7 Sent_Queue
#[derive(Debug, PartialEq, Eq)]
pub struct SentQueueEntry<'b, RequestIdentifier> {
    pub buffer: &'b mut [u8],
    pub frame_data_unit_length: usize,
    pub frame_sequence_number: u8,
    pub control_command: Option<ControlCommand>,
    pub request_identifier: Option<RequestIdentifier>,
    pub to_be_retransmitted_flag: bool,
}

impl<'b, RequestIdentifier> SentQueueEntry<'b, RequestIdentifier> {
    /// CCSDS 232.1-B-2 - 5.1.7 Sent_Queue
    pub fn new(buffer: &'b mut [u8]) -> Self {
        Self {
            buffer,
            frame_data_unit_length: 0,
            frame_sequence_number: 0,
            control_command: None,
            request_identifier: None,
            to_be_retransmitted_flag: false,
        }
    }

    /// CCSDS 232.1-B-2 - 5.1.7 Sent_Queue
    pub fn frame_data_unit(&self) -> &[u8] {
        match self.buffer.get(..self.frame_data_unit_length) {
            Some(frame_data_unit) => frame_data_unit,
            None => &[],
        }
    }
}

/// CCSDS 232.1-B-2 - 5.1.7 Sent_Queue
#[derive(Debug, PartialEq, Eq)]
pub struct SentQueue<'q, 'b, RequestIdentifier> {
    pub entries: &'q mut [SentQueueEntry<'b, RequestIdentifier>],
    pub start: usize,
    pub length: usize,
}

impl<'q, 'b, RequestIdentifier> SentQueue<'q, 'b, RequestIdentifier> {
    /// CCSDS 232.1-B-2 - 5.1.7 Sent_Queue
    pub fn new(entries: &'q mut [SentQueueEntry<'b, RequestIdentifier>]) -> Self {
        Self {
            entries,
            start: 0,
            length: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    pub fn is_full(&self) -> bool {
        self.length >= self.entries.len()
    }

    fn physical_index(&self, index: usize) -> Option<usize> {
        if index >= self.length {
            return None;
        }

        let offset_index = self.start + index;

        offset_index.checked_rem(self.entries.len())
    }

    pub fn get(&self, index: usize) -> Option<&SentQueueEntry<'b, RequestIdentifier>> {
        match self.physical_index(index) {
            Some(physical_index) => self.entries.get(physical_index),
            None => None,
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut SentQueueEntry<'b, RequestIdentifier>> {
        match self.physical_index(index) {
            Some(physical_index) => self.entries.get_mut(physical_index),
            None => None,
        }
    }

    /// Appends an entry and returns its index, or `None` when the queue is full.
    pub fn push_back(&mut self) -> Option<usize> {
        if self.is_full() {
            return None;
        }

        self.length += 1;

        Some(self.length - 1)
    }

    /// Removes the first entry and returns it.
    pub fn pop_front(&mut self) -> Option<&SentQueueEntry<'b, RequestIdentifier>> {
        let physical_index = match self.physical_index(0) {
            Some(physical_index) => physical_index,
            None => return None,
        };

        let next_start = physical_index + 1;

        self.start = next_start.checked_rem(self.entries.len()).unwrap_or_default();
        self.length -= 1;

        self.entries.get(physical_index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::frame_operation_procedure::sent_queue::SentQueue;
    use crate::function::frame_operation_procedure::sent_queue::SentQueueEntry;

    #[test]
    fn returns_frame_data_unit() {
        let mut buffer = [1u8, 2, 3, 4];
        let mut entry = SentQueueEntry::<u8>::new(&mut buffer);

        assert_eq!(entry.frame_data_unit(), &[] as &[u8]);

        entry.frame_data_unit_length = 2;

        assert_eq!(entry.frame_data_unit(), &[1, 2]);

        entry.frame_data_unit_length = 5;

        assert_eq!(entry.frame_data_unit(), &[] as &[u8]);
    }

    #[test]
    fn queues_in_order() {
        let mut buffers = [[0u8; 2]; 2];
        let mut entries = buffers.each_mut().map(|buffer| SentQueueEntry::<u8>::new(buffer));
        let mut sent_queue = SentQueue::new(&mut entries);

        assert!(sent_queue.is_empty());
        assert_eq!(sent_queue.pop_front(), None);

        for index in 0..3u8 {
            let queue_index = match sent_queue.push_back() {
                Some(queue_index) => queue_index,
                None => panic!("full"),
            };

            if let Some(entry) = sent_queue.get_mut(queue_index) {
                entry.frame_sequence_number = index;
            }

            if let Some(entry) = sent_queue.get_mut(queue_index) {
                entry.request_identifier = Some(index);
            }

            assert_eq!(sent_queue.len(), 1);
            assert_eq!(sent_queue.pop_front().map(|entry| entry.frame_sequence_number), Some(index));
        }

        assert_eq!(sent_queue.push_back(), Some(0));
        assert_eq!(sent_queue.push_back(), Some(1));
        assert!(sent_queue.is_full());
        assert_eq!(sent_queue.push_back(), None);
        assert_eq!(sent_queue.get(2), None);
    }

    #[test]
    fn rejects_empty_pool() {
        let mut entries: [SentQueueEntry<'_, u8>; 0] = [];
        let mut sent_queue = SentQueue::new(&mut entries);

        assert!(sent_queue.is_full());
        assert_eq!(sent_queue.push_back(), None);
        assert_eq!(sent_queue.get(0), None);
        assert_eq!(sent_queue.pop_front(), None);
    }
}
