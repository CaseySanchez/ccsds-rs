use embassy_net::IpEndpoint;
use embassy_net::udp::RecvError;
use embassy_net::udp::SendError;
use embassy_net::udp::UdpSocket;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;
use crate::receive::Receive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpLinkError {
    SendError(SendError),
    RecvError(RecvError),
}

/// Delivers each data unit as one UDP datagram to a remote endpoint through an embassy-net socket, and receives each datagram from any endpoint as one data unit. Dropping the `receive` future before it completes loses no datagram.
pub struct UdpLink<'s> {
    socket: UdpSocket<'s>,
    remote_endpoint: IpEndpoint,
}

impl<'s> UdpLink<'s> {
    /// Sends through `socket`, which the caller has bound, to `remote_endpoint`.
    pub fn new(socket: UdpSocket<'s>, remote_endpoint: IpEndpoint) -> Self {
        Self { socket, remote_endpoint }
    }

    pub fn socket(&self) -> &UdpSocket<'s> {
        &self.socket
    }

    pub fn socket_mut(&mut self) -> &mut UdpSocket<'s> {
        &mut self.socket
    }

    pub fn remote_endpoint(&self) -> IpEndpoint {
        self.remote_endpoint
    }
}

impl ErrorType for UdpLink<'_> {
    type Error = UdpLinkError;
}

impl<'r, DataUnit: AsRef<[u8]> + ?Sized> Deliver<&'r DataUnit> for UdpLink<'_> {
    async fn deliver(&mut self, primitive: &'r DataUnit) -> Result<(), Self::Error> {
        if let Err(send_error) = self.socket.send_to(primitive.as_ref(), self.remote_endpoint).await {
            return Err(UdpLinkError::SendError(send_error));
        }

        Ok(())
    }
}

impl Receive for UdpLink<'_> {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let length = match self.socket.recv_from(buffer).await {
            Ok((length, _)) => length,
            Err(recv_error) => return Err(UdpLinkError::RecvError(recv_error)),
        };

        match buffer.get_mut(..length) {
            Some(data_unit) => Ok(data_unit),
            None => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use core::pin::pin;
    use core::task::Context;
    use std::collections::VecDeque;
    use std::vec::Vec;

    use embassy_net::Config;
    use embassy_net::IpEndpoint;
    use embassy_net::Ipv4Address;
    use embassy_net::Ipv4Cidr;
    use embassy_net::Stack;
    use embassy_net::StackResources;
    use embassy_net::StaticConfigV4;
    use embassy_net::udp::PacketMetadata;
    use embassy_net::udp::RecvError;
    use embassy_net::udp::UdpSocket;
    use embassy_net_driver::Capabilities;
    use embassy_net_driver::Driver;
    use embassy_net_driver::HardwareAddress;
    use embassy_net_driver::LinkState;
    use embassy_net_driver::RxToken;
    use embassy_net_driver::TxToken;

    use crate::deliver::Deliver;
    use crate::embassy::udp::UdpLink;
    use crate::embassy::udp::UdpLinkError;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::select::Selected2;
    use crate::select::select2;
    use crate::test_support::block_on;

    const ADDRESS: Ipv4Address = Ipv4Address::new(10, 0, 0, 1);

    /// Returns every transmitted IP packet to the interface.
    struct LoopbackDriver {
        packets: VecDeque<Vec<u8>>,
    }

    struct LoopbackRxToken {
        packet: Vec<u8>,
    }

    struct LoopbackTxToken<'d> {
        packets: &'d mut VecDeque<Vec<u8>>,
    }

    impl RxToken for LoopbackRxToken {
        fn consume<R, F>(mut self, f: F) -> R
        where
            F: FnOnce(&mut [u8]) -> R,
        {
            f(&mut self.packet)
        }
    }

    impl TxToken for LoopbackTxToken<'_> {
        fn consume<R, F>(self, len: usize, f: F) -> R
        where
            F: FnOnce(&mut [u8]) -> R,
        {
            let mut packet = std::vec![0u8; len];
            let result = f(&mut packet);

            self.packets.push_back(packet);

            result
        }
    }

    impl Driver for LoopbackDriver {
        type RxToken<'a> = LoopbackRxToken where Self: 'a;
        type TxToken<'a> = LoopbackTxToken<'a> where Self: 'a;

        fn receive(&mut self, _context: &mut Context) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
            match self.packets.pop_front() {
                Some(packet) => Some((LoopbackRxToken { packet }, LoopbackTxToken { packets: &mut self.packets })),
                None => None,
            }
        }

        fn transmit(&mut self, _context: &mut Context) -> Option<Self::TxToken<'_>> {
            Some(LoopbackTxToken { packets: &mut self.packets })
        }

        fn link_state(&mut self, _context: &mut Context) -> LinkState {
            LinkState::Up
        }

        fn capabilities(&self) -> Capabilities {
            let mut capabilities = Capabilities::default();

            capabilities.max_transmission_unit = 1500;

            capabilities
        }

        fn hardware_address(&self) -> HardwareAddress {
            HardwareAddress::Ip
        }
    }

    fn config() -> Config {
        Config::ipv4_static(StaticConfigV4 {
            address: Ipv4Cidr::new(ADDRESS, 24),
            gateway: None,
            dns_servers: heapless::Vec::new(),
        })
    }

    struct SocketBuffers {
        rx_meta: [PacketMetadata; 4],
        rx_buffer: [u8; 256],
        tx_meta: [PacketMetadata; 4],
        tx_buffer: [u8; 256],
    }

    impl SocketBuffers {
        fn new() -> Self {
            Self {
                rx_meta: [PacketMetadata::EMPTY; 4],
                rx_buffer: [0u8; 256],
                tx_meta: [PacketMetadata::EMPTY; 4],
                tx_buffer: [0u8; 256],
            }
        }

        fn socket<'s>(&'s mut self, stack: Stack<'s>, port: u16) -> UdpSocket<'s> {
            let mut socket = UdpSocket::new(stack, &mut self.rx_meta, &mut self.rx_buffer, &mut self.tx_meta, &mut self.tx_buffer);

            if let Err(bind_error) = socket.bind(port) {
                panic!("bind failed: {:?}", bind_error);
            }

            socket
        }
    }

    #[test]
    fn delivers_and_receives_datagrams() {
        let mut resources = StackResources::<2>::new();
        let (stack, mut runner) = embassy_net::new(LoopbackDriver { packets: VecDeque::new() }, config(), &mut resources, 0);
        let mut first_buffers = SocketBuffers::new();
        let mut second_buffers = SocketBuffers::new();
        let mut first = UdpLink::new(first_buffers.socket(stack, 1000), IpEndpoint::new(ADDRESS.into(), 2000));
        let mut second = UdpLink::new(second_buffers.socket(stack, 2000), IpEndpoint::new(ADDRESS.into(), 1000));

        assert_eq!(first.remote_endpoint(), IpEndpoint::new(ADDRESS.into(), 2000));
        assert_eq!(second.socket().endpoint().port, 2000);
        assert!(first.socket_mut().is_open());

        let exchange = async {
            let mut buffer = [0u8; 16];
            let mut short_buffer = [0u8; 2];

            assert_eq!(first.deliver(&[0x18, 0x06, 0xC0, 0x00][..]).await, Ok(()));
            assert_eq!(second.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[0x18, 0x06, 0xC0, 0x00][..]));
            assert_eq!(second.deliver(&[0x08, 0x00]).await, Ok(()));
            assert_eq!(first.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[0x08, 0x00][..]));
            assert_eq!(first.deliver(&[0x01, 0x02, 0x03]).await, Ok(()));
            assert_eq!(second.receive(&mut short_buffer).await, Err(UdpLinkError::RecvError(RecvError::Truncated)));
        };

        let run = runner.run();

        match block_on(select2(pin!(run), pin!(exchange))) {
            Selected2::First(never) => never,
            Selected2::Second(()) => {},
        }
    }
}
