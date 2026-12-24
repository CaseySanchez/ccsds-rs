use core::convert::Infallible;

use tokio::sync::mpsc::Receiver;
use tokio::sync::mpsc::Sender;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;
use crate::receive::Receive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelDeliverError<ConversionError = Infallible> {
    /// The data unit could not be converted into a channel element.
    ConversionError(ConversionError),
    /// The receiving end of the channel was dropped.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelReceiveError {
    /// The caller-supplied buffer is shorter than the received data unit, which is discarded.
    BufferTooShort,
    /// Every sending end of the channel was dropped and the channel is empty.
    Closed,
}

/// Delivers each data unit into a bounded tokio channel of `Element`, converting it with `TryFrom<&[u8]>` and waiting while the channel is full.
pub struct ChannelDeliver<Element> {
    sender: Sender<Element>,
}

impl<Element> ChannelDeliver<Element> {
    /// Delivers through `sender`, a sender created with `tokio::sync::mpsc::channel`.
    pub fn new(sender: Sender<Element>) -> Self {
        Self { sender }
    }

    pub fn sender(&self) -> &Sender<Element> {
        &self.sender
    }
}

impl<Element, ConversionError> ErrorType for ChannelDeliver<Element>
where
    Element: for<'s> TryFrom<&'s [u8], Error = ConversionError>,
{
    type Error = ChannelDeliverError<ConversionError>;
}

impl<'r, DataUnit, Element, ConversionError> Deliver<&'r DataUnit> for ChannelDeliver<Element>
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

        if self.sender.send(element).await.is_err() {
            return Err(ChannelDeliverError::Closed);
        }

        Ok(())
    }
}

/// Receives each data unit from a bounded tokio channel of `Element`, copying its octets into the caller-supplied buffer. Dropping the future before it completes loses no data unit.
pub struct ChannelReceive<Element> {
    receiver: Receiver<Element>,
}

impl<Element> ChannelReceive<Element> {
    /// Receives through `receiver`, a receiver created with `tokio::sync::mpsc::channel`.
    pub fn new(receiver: Receiver<Element>) -> Self {
        Self { receiver }
    }

    pub fn receiver(&self) -> &Receiver<Element> {
        &self.receiver
    }
}

impl<Element: AsRef<[u8]>> ErrorType for ChannelReceive<Element> {
    type Error = ChannelReceiveError;
}

impl<Element: AsRef<[u8]>> Receive for ChannelReceive<Element> {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let element = match self.receiver.recv().await {
            Some(element) => element,
            None => return Err(ChannelReceiveError::Closed),
        };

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
    use std::vec::Vec;

    use tokio::sync::mpsc::channel;

    use crate::deliver::Deliver;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::tokio::channel::ChannelDeliver;
    use crate::tokio::channel::ChannelDeliverError;
    use crate::tokio::channel::ChannelReceive;
    use crate::tokio::channel::ChannelReceiveError;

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

    #[tokio::test]
    async fn delivers_and_receives_in_order() {
        let (sender, receiver) = channel::<Vec<u8>>(2);
        let mut channel_deliver = ChannelDeliver::new(sender);
        let mut channel_receive = ChannelReceive::new(receiver);
        let mut buffer = [0u8; 8];

        assert_eq!(channel_deliver.deliver(&[1, 2][..]).await, Ok(()));
        assert_eq!(channel_deliver.deliver(&[3, 4, 5, 6]).await, Ok(()));
        assert_eq!(channel_deliver.sender().capacity(), 0);
        assert_eq!(channel_receive.receiver().len(), 2);
        assert_eq!(channel_receive.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[1, 2][..]));
        assert_eq!(channel_receive.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[3, 4, 5, 6][..]));
        assert!(channel_receive.receiver().is_empty());
    }

    #[tokio::test]
    async fn rejects_data_unit_that_does_not_convert() {
        let (sender, receiver) = channel::<Element>(2);
        let mut channel_deliver = ChannelDeliver::new(sender);
        let channel_receive = ChannelReceive::new(receiver);

        assert_eq!(channel_deliver.deliver(&[1, 2, 3, 4, 5][..]).await, Err(ChannelDeliverError::ConversionError(DataUnitTooLong)));
        assert!(channel_receive.receiver().is_empty());
    }

    #[tokio::test]
    async fn rejects_buffer_too_short() {
        let (sender, receiver) = channel::<Vec<u8>>(2);
        let mut channel_deliver = ChannelDeliver::new(sender);
        let mut channel_receive = ChannelReceive::new(receiver);
        let mut buffer = [0u8; 2];

        assert_eq!(channel_deliver.deliver(&[1, 2, 3][..]).await, Ok(()));
        assert_eq!(channel_receive.receive(&mut buffer).await, Err(ChannelReceiveError::BufferTooShort));
        assert!(channel_receive.receiver().is_empty());
    }

    #[tokio::test]
    async fn reports_closed_channel() {
        let (sender, receiver) = channel::<Vec<u8>>(2);
        let mut channel_deliver = ChannelDeliver::new(sender);
        let mut channel_receive = ChannelReceive::new(receiver);
        let mut buffer = [0u8; 4];

        assert_eq!(channel_deliver.deliver(&[1][..]).await, Ok(()));

        drop(channel_deliver);

        assert_eq!(channel_receive.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[1][..]));
        assert_eq!(channel_receive.receive(&mut buffer).await, Err(ChannelReceiveError::Closed));

        let (sender, receiver) = channel::<Vec<u8>>(2);
        let mut channel_deliver = ChannelDeliver::new(sender);

        drop(receiver);

        assert_eq!(channel_deliver.deliver(&[1][..]).await, Err(ChannelDeliverError::Closed));
    }
}
