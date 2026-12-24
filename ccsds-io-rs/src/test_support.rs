use core::pin::pin;
use core::task::Context;
use core::task::Poll;
use core::task::Waker;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;
use crate::receive::Receive;

/// Polls `future` on the current thread with a no-op waker until it completes.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingDeliverError {
    CapacityExceeded,
    Rejected,
}

/// Copies each delivered data unit into a fixed-capacity store of `LENGTH` octets and `CAPACITY` data units.
pub struct RecordingDeliver<const LENGTH: usize, const CAPACITY: usize> {
    octets: [u8; LENGTH],
    data_unit_ends: [usize; CAPACITY],
    count: usize,
    rejected: bool,
}

impl<const LENGTH: usize, const CAPACITY: usize> RecordingDeliver<LENGTH, CAPACITY> {
    pub fn new() -> Self {
        Self {
            octets: [0u8; LENGTH],
            data_unit_ends: [0usize; CAPACITY],
            count: 0,
            rejected: false,
        }
    }

    /// Makes every subsequent delivery return `RecordingDeliverError::Rejected` while `rejected` is `true`.
    pub fn set_rejected(&mut self, rejected: bool) {
        self.rejected = rejected;
    }

    /// Number of data units delivered.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Data unit delivered at `index`, or `None` when fewer were delivered.
    pub fn data_unit(&self, index: usize) -> Option<&[u8]> {
        if index >= self.count {
            return None;
        }

        let data_unit_start = match index {
            0 => 0,
            _ => self.data_unit_ends[index - 1],
        };
        let data_unit_end = self.data_unit_ends[index];

        self.octets.get(data_unit_start..data_unit_end)
    }
}

impl<const LENGTH: usize, const CAPACITY: usize> Default for RecordingDeliver<LENGTH, CAPACITY> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const LENGTH: usize, const CAPACITY: usize> ErrorType for RecordingDeliver<LENGTH, CAPACITY> {
    type Error = RecordingDeliverError;
}

impl<'a, const LENGTH: usize, const CAPACITY: usize> Deliver<&'a [u8]> for RecordingDeliver<LENGTH, CAPACITY> {
    async fn deliver(&mut self, primitive: &'a [u8]) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(RecordingDeliverError::Rejected);
        }

        if self.count >= CAPACITY {
            return Err(RecordingDeliverError::CapacityExceeded);
        }

        let data_unit_start = match self.count {
            0 => 0,
            _ => self.data_unit_ends[self.count - 1],
        };
        let data_unit_end = data_unit_start + primitive.len();

        let data_unit = match self.octets.get_mut(data_unit_start..data_unit_end) {
            Some(data_unit) => data_unit,
            None => return Err(RecordingDeliverError::CapacityExceeded),
        };

        data_unit.copy_from_slice(primitive);

        self.data_unit_ends[self.count] = data_unit_end;
        self.count += 1;

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayReceiveError {
    Exhausted,
    BufferTooShort,
    Rejected,
}

/// Copies each of a fixed sequence of data units into the buffer passed to `receive`, in order.
pub struct ReplayReceive<'d> {
    data_units: &'d [&'d [u8]],
    index: usize,
    rejected: bool,
}

impl<'d> ReplayReceive<'d> {
    pub fn new(data_units: &'d [&'d [u8]]) -> Self {
        Self {
            data_units,
            index: 0,
            rejected: false,
        }
    }

    /// Makes every subsequent reception return `ReplayReceiveError::Rejected` while `rejected` is `true`.
    pub fn set_rejected(&mut self, rejected: bool) {
        self.rejected = rejected;
    }

    /// Number of data units not yet received.
    pub fn remaining(&self) -> usize {
        self.data_units.len() - self.index
    }
}

impl ErrorType for ReplayReceive<'_> {
    type Error = ReplayReceiveError;
}

impl Receive for ReplayReceive<'_> {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        if self.rejected {
            return Err(ReplayReceiveError::Rejected);
        }

        let data_unit = match self.data_units.get(self.index) {
            Some(data_unit) => *data_unit,
            None => return Err(ReplayReceiveError::Exhausted),
        };

        let received = match buffer.get_mut(..data_unit.len()) {
            Some(received) => received,
            None => return Err(ReplayReceiveError::BufferTooShort),
        };

        received.copy_from_slice(data_unit);

        self.index += 1;

        Ok(received)
    }
}

#[cfg(test)]
mod test {
    use crate::deliver::Deliver;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::test_support::RecordingDeliver;
    use crate::test_support::RecordingDeliverError;
    use crate::test_support::ReplayReceive;
    use crate::test_support::ReplayReceiveError;
    use crate::test_support::block_on;

    #[test]
    fn block_on_returns_output() {
        assert_eq!(block_on(async { 5 }), 5);
    }

    #[test]
    fn recording_deliver_records_data_units() {
        let mut recording_deliver = RecordingDeliver::<8, 2>::new();

        assert_eq!(block_on(recording_deliver.deliver(&[1, 2, 3][..])), Ok(()));
        assert_eq!(block_on(recording_deliver.deliver(&[4, 5][..])), Ok(()));
        assert_eq!(recording_deliver.count(), 2);
        assert_eq!(recording_deliver.data_unit(0), Some(&[1, 2, 3][..]));
        assert_eq!(recording_deliver.data_unit(1), Some(&[4, 5][..]));
        assert_eq!(recording_deliver.data_unit(2), None);
    }

    #[test]
    fn recording_deliver_records_empty_data_unit() {
        let mut recording_deliver = RecordingDeliver::<4, 1>::default();

        assert_eq!(block_on(recording_deliver.deliver(&[][..])), Ok(()));
        assert_eq!(recording_deliver.data_unit(0), Some(&[][..]));
    }

    #[test]
    fn recording_deliver_rejects_beyond_capacity() {
        let mut recording_deliver = RecordingDeliver::<8, 1>::new();

        assert_eq!(block_on(recording_deliver.deliver(&[1][..])), Ok(()));
        assert_eq!(block_on(recording_deliver.deliver(&[2][..])), Err(RecordingDeliverError::CapacityExceeded));
        assert_eq!(recording_deliver.count(), 1);
    }

    #[test]
    fn recording_deliver_rejects_beyond_length() {
        let mut recording_deliver = RecordingDeliver::<2, 2>::new();

        assert_eq!(block_on(recording_deliver.deliver(&[1, 2, 3][..])), Err(RecordingDeliverError::CapacityExceeded));
        assert_eq!(recording_deliver.count(), 0);
    }

    #[test]
    fn recording_deliver_injects_rejection() {
        let mut recording_deliver = RecordingDeliver::<8, 2>::new();

        recording_deliver.set_rejected(true);

        assert_eq!(block_on(recording_deliver.deliver(&[1][..])), Err(RecordingDeliverError::Rejected));

        recording_deliver.set_rejected(false);

        assert_eq!(block_on(recording_deliver.deliver(&[1][..])), Ok(()));
        assert_eq!(recording_deliver.count(), 1);
    }

    #[test]
    fn replay_receive_replays_data_units() {
        let data_units: [&[u8]; 2] = [&[1, 2, 3], &[4]];
        let mut replay_receive = ReplayReceive::new(&data_units);
        let mut buffer = [0u8; 4];

        assert_eq!(replay_receive.remaining(), 2);
        assert_eq!(block_on(replay_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[1, 2, 3][..]));
        assert_eq!(block_on(replay_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[4][..]));
        assert_eq!(replay_receive.remaining(), 0);
        assert_eq!(block_on(replay_receive.receive(&mut buffer)), Err(ReplayReceiveError::Exhausted));
    }

    #[test]
    fn replay_receive_rejects_short_buffer() {
        let data_units: [&[u8]; 1] = [&[1, 2, 3]];
        let mut replay_receive = ReplayReceive::new(&data_units);
        let mut buffer = [0u8; 2];

        assert_eq!(block_on(replay_receive.receive(&mut buffer)), Err(ReplayReceiveError::BufferTooShort));
        assert_eq!(replay_receive.remaining(), 1);
    }

    #[test]
    fn replay_receive_injects_rejection() {
        let data_units: [&[u8]; 1] = [&[1]];
        let mut replay_receive = ReplayReceive::new(&data_units);
        let mut buffer = [0u8; 1];

        replay_receive.set_rejected(true);

        assert_eq!(block_on(replay_receive.receive(&mut buffer)), Err(ReplayReceiveError::Rejected));

        replay_receive.set_rejected(false);

        assert_eq!(block_on(replay_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[1][..]));
    }
}
