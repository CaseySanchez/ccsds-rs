use core::convert::Infallible;

use embassy_sync::blocking_mutex::raw::RawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::channel::Receiver;
use embassy_sync::channel::Sender;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;
use crate::receive::Receive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelDeliverError<ConversionError = Infallible> {
    /// The data unit could not be converted into a channel element.
    ConversionError(ConversionError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelReceiveError {
    /// The caller-supplied buffer is shorter than the received data unit, which is discarded.
    BufferTooShort,
}

/// Delivers each data unit into an embassy-sync channel of `Element`, converting it with `TryFrom<&[u8]>` and waiting while the channel is full.
pub struct ChannelDeliver<'c, Mutex: RawMutex, Element, const DEPTH: usize> {
    sender: Sender<'c, Mutex, Element, DEPTH>,
}

impl<'c, Mutex: RawMutex, Element, const DEPTH: usize> ChannelDeliver<'c, Mutex, Element, DEPTH> {
    pub fn new(channel: &'c Channel<Mutex, Element, DEPTH>) -> Self {
        Self { sender: channel.sender() }
    }

    pub fn sender(&self) -> Sender<'c, Mutex, Element, DEPTH> {
        self.sender
    }
}

impl<Mutex: RawMutex, Element, ConversionError, const DEPTH: usize> ErrorType for ChannelDeliver<'_, Mutex, Element, DEPTH>
where
    Element: for<'s> TryFrom<&'s [u8], Error = ConversionError>,
{
    type Error = ChannelDeliverError<ConversionError>;
}

impl<'r, DataUnit, Mutex: RawMutex, Element, ConversionError, const DEPTH: usize> Deliver<&'r DataUnit> for ChannelDeliver<'_, Mutex, Element, DEPTH>
where
    DataUnit: AsRef<[u8]> + ?Sized,
    Element: for<'s> TryFrom<&'s [u8], Error = ConversionError>,
{
    /// Completes when the data unit is in the channel. Dropping the future before it completes leaves the data unit undelivered.
    async fn deliver(&mut self, primitive: &'r DataUnit) -> Result<(), Self::Error> {
        let element = match Element::try_from(primitive.as_ref()) {
            Ok(element) => element,
            Err(conversion_error) => return Err(ChannelDeliverError::ConversionError(conversion_error)),
        };

        self.sender.send(element).await;

        Ok(())
    }
}

/// Receives each data unit from an embassy-sync channel of `Element`, copying its octets into the caller-supplied buffer. Dropping the future before it completes loses no data unit.
pub struct ChannelReceive<'c, Mutex: RawMutex, Element, const DEPTH: usize> {
    receiver: Receiver<'c, Mutex, Element, DEPTH>,
}

impl<'c, Mutex: RawMutex, Element, const DEPTH: usize> ChannelReceive<'c, Mutex, Element, DEPTH> {
    pub fn new(channel: &'c Channel<Mutex, Element, DEPTH>) -> Self {
        Self { receiver: channel.receiver() }
    }

    pub fn receiver(&self) -> Receiver<'c, Mutex, Element, DEPTH> {
        self.receiver
    }
}

impl<Mutex: RawMutex, Element: AsRef<[u8]>, const DEPTH: usize> ErrorType for ChannelReceive<'_, Mutex, Element, DEPTH> {
    type Error = ChannelReceiveError;
}

impl<Mutex: RawMutex, Element: AsRef<[u8]>, const DEPTH: usize> Receive for ChannelReceive<'_, Mutex, Element, DEPTH> {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let element = self.receiver.receive().await;
        let data_unit = element.as_ref();

        let destination = match buffer.get_mut(..data_unit.len()) {
            Some(destination) => destination,
            None => return Err(ChannelReceiveError::BufferTooShort),
        };

        destination.copy_from_slice(data_unit);

        Ok(destination)
    }
}

#[cfg(test)]
mod test {
    use embassy_sync::blocking_mutex::raw::NoopRawMutex;
    use embassy_sync::channel::Channel;

    use crate::deliver::Deliver;
    use crate::embassy::channel::ChannelDeliver;
    use crate::embassy::channel::ChannelDeliverError;
    use crate::embassy::channel::ChannelReceive;
    use crate::embassy::channel::ChannelReceiveError;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::test_support::block_on;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct DataUnitTooLong;

    /// A data unit of at most 4 octets.
    struct Element {
        octets: [u8; 4],
        length: usize,
    }

    impl TryFrom<&[u8]> for Element {
        type Error = DataUnitTooLong;

        fn try_from(data_unit: &[u8]) -> Result<Self, Self::Error> {
            let mut octets = [0u8; 4];

            let destination = match octets.get_mut(..data_unit.len()) {
                Some(destination) => destination,
                None => return Err(DataUnitTooLong),
            };

            destination.copy_from_slice(data_unit);

            Ok(Self { octets, length: data_unit.len() })
        }
    }

    impl AsRef<[u8]> for Element {
        fn as_ref(&self) -> &[u8] {
            match self.octets.get(..self.length) {
                Some(data_unit) => data_unit,
                None => unreachable!(),
            }
        }
    }

    type TestChannel = Channel<NoopRawMutex, Element, 2>;

    #[test]
    fn delivers_and_receives_in_order() {
        let channel = TestChannel::new();
        let mut channel_deliver = ChannelDeliver::new(&channel);
        let mut channel_receive = ChannelReceive::new(&channel);
        let mut buffer = [0u8; 8];

        assert_eq!(block_on(channel_deliver.deliver(&[1, 2][..])), Ok(()));
        assert_eq!(block_on(channel_deliver.deliver(&[3, 4, 5, 6])), Ok(()));
        assert_eq!(channel_deliver.sender().len(), 2);
        assert_eq!(block_on(channel_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[1, 2][..]));
        assert_eq!(block_on(channel_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&[3, 4, 5, 6][..]));
        assert!(channel_receive.receiver().is_empty());
    }

    #[test]
    fn rejects_data_unit_that_does_not_convert() {
        let channel = TestChannel::new();
        let mut channel_deliver = ChannelDeliver::new(&channel);

        assert_eq!(block_on(channel_deliver.deliver(&[1, 2, 3, 4, 5][..])), Err(ChannelDeliverError::ConversionError(DataUnitTooLong)));
        assert!(channel.is_empty());
    }

    #[test]
    fn rejects_buffer_too_short() {
        let channel = TestChannel::new();
        let mut channel_deliver = ChannelDeliver::new(&channel);
        let mut channel_receive = ChannelReceive::new(&channel);
        let mut buffer = [0u8; 2];

        assert_eq!(block_on(channel_deliver.deliver(&[1, 2, 3][..])), Ok(()));
        assert_eq!(block_on(channel_receive.receive(&mut buffer)), Err(ChannelReceiveError::BufferTooShort));
        assert!(channel.is_empty());
    }
}
