/// CCSDS 232.1-B-2 - 5.1.4 Wait_Queue
#[derive(Debug, PartialEq, Eq)]
pub struct WaitQueue<'b, RequestIdentifier> {
    pub buffer: &'b mut [u8],
    pub frame_data_unit_length: usize,
    pub request_identifier: Option<RequestIdentifier>,
}

impl<'b, RequestIdentifier> WaitQueue<'b, RequestIdentifier> {
    /// CCSDS 232.1-B-2 - 5.1.4 Wait_Queue
    pub fn new(buffer: &'b mut [u8]) -> Self {
        Self {
            buffer,
            frame_data_unit_length: 0,
            request_identifier: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.request_identifier.is_none()
    }

    /// CCSDS 232.1-B-2 - 5.1.4 Wait_Queue
    pub fn frame_data_unit(&self) -> &[u8] {
        match self.buffer.get(..self.frame_data_unit_length) {
            Some(frame_data_unit) => frame_data_unit,
            None => &[],
        }
    }

    /// Holds a copy of `frame_data_unit`, or returns `false` when the buffer is too small.
    pub fn add(&mut self, request_identifier: RequestIdentifier, frame_data_unit: &[u8]) -> bool {
        match self.buffer.get_mut(..frame_data_unit.len()) {
            Some(buffer) => buffer.copy_from_slice(frame_data_unit),
            None => return false,
        }

        self.frame_data_unit_length = frame_data_unit.len();
        self.request_identifier = Some(request_identifier);

        true
    }
}

#[cfg(test)]
mod test {
    use crate::function::frame_operation_procedure::wait_queue::WaitQueue;

    #[test]
    fn holds_one_frame_data_unit() {
        let mut buffer = [0u8; 3];
        let mut wait_queue = WaitQueue::new(&mut buffer);

        assert!(wait_queue.is_empty());
        assert!(!wait_queue.add(1u8, &[1, 2, 3, 4]));
        assert!(wait_queue.is_empty());
        assert!(wait_queue.add(1u8, &[1, 2]));
        assert!(!wait_queue.is_empty());
        assert_eq!(wait_queue.frame_data_unit(), &[1, 2]);
        assert_eq!(wait_queue.request_identifier, Some(1));
    }
}
