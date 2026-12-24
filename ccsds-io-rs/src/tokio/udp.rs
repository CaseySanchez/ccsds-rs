use std::io::ErrorKind;
use std::net::SocketAddr;

use tokio::net::UdpSocket;

use crate::deliver::Deliver;
use crate::error_type::ErrorType;
use crate::receive::Receive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpLinkError {
    /// The host reported an error.
    Io(ErrorKind),
}

/// Delivers each data unit as one UDP datagram to a remote address, and receives each datagram from any address as one data unit. Dropping the `receive` future before it completes loses no datagram.
#[derive(Debug)]
pub struct UdpLink {
    socket: UdpSocket,
    remote_address: SocketAddr,
}

impl UdpLink {
    /// Binds a socket to `local_address` that sends to `remote_address`.
    pub async fn bind(local_address: SocketAddr, remote_address: SocketAddr) -> Result<Self, UdpLinkError> {
        match UdpSocket::bind(local_address).await {
            Ok(socket) => Ok(Self { socket, remote_address }),
            Err(error) => Err(UdpLinkError::Io(error.kind())),
        }
    }

    /// Sends through `socket` to `remote_address`.
    pub fn new(socket: UdpSocket, remote_address: SocketAddr) -> Self {
        Self { socket, remote_address }
    }

    pub fn socket(&self) -> &UdpSocket {
        &self.socket
    }

    pub fn remote_address(&self) -> SocketAddr {
        self.remote_address
    }
}

impl ErrorType for UdpLink {
    type Error = UdpLinkError;
}

impl<'r, DataUnit: AsRef<[u8]> + ?Sized> Deliver<&'r DataUnit> for UdpLink {
    async fn deliver(&mut self, primitive: &'r DataUnit) -> Result<(), Self::Error> {
        if let Err(error) = self.socket.send_to(primitive.as_ref(), self.remote_address).await {
            return Err(UdpLinkError::Io(error.kind()));
        }

        Ok(())
    }
}

impl Receive for UdpLink {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let length = match self.socket.recv_from(buffer).await {
            Ok((length, _)) => length,
            Err(error) => return Err(UdpLinkError::Io(error.kind())),
        };

        match buffer.get_mut(..length) {
            Some(data_unit) => Ok(data_unit),
            None => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use std::io::ErrorKind;
    use std::net::SocketAddr;

    use tokio::net::UdpSocket;

    use crate::deliver::Deliver;
    use crate::receive::Receive;
    use crate::receive::ReceivedOctets;
    use crate::tokio::udp::UdpLink;
    use crate::tokio::udp::UdpLinkError;

    fn loopback() -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], 0))
    }

    async fn socket() -> (UdpSocket, SocketAddr) {
        let socket = match UdpSocket::bind(loopback()).await {
            Ok(socket) => socket,
            Err(error) => panic!("bind failed: {:?}", error),
        };

        match socket.local_addr() {
            Ok(local_address) => (socket, local_address),
            Err(error) => panic!("no local address: {:?}", error),
        }
    }

    #[tokio::test]
    async fn delivers_and_receives_datagrams() {
        let (first_socket, first_address) = socket().await;
        let (second_socket, second_address) = socket().await;
        let mut first = UdpLink::new(first_socket, second_address);
        let mut second = UdpLink::new(second_socket, first_address);
        let mut buffer = [0u8; 16];

        assert_eq!(first.remote_address(), second_address);
        assert_eq!(second.socket().local_addr().ok(), Some(second_address));
        assert_eq!(first.deliver(&[0x18, 0x06, 0xC0, 0x00][..]).await, Ok(()));
        assert_eq!(second.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[0x18, 0x06, 0xC0, 0x00][..]));
        assert_eq!(second.deliver(&[0x08, 0x00]).await, Ok(()));
        assert_eq!(first.receive(&mut buffer).await.map(ReceivedOctets::into_octets), Ok(&[0x08, 0x00][..]));
    }

    #[tokio::test]
    async fn binds_to_local_address() {
        let udp_link = match UdpLink::bind(loopback(), loopback()).await {
            Ok(udp_link) => udp_link,
            Err(udp_link_error) => panic!("bind failed: {:?}", udp_link_error),
        };

        assert_ne!(udp_link.socket().local_addr().map(|local_address| local_address.port()).ok(), Some(0));
    }

    #[tokio::test]
    async fn reports_host_errors() {
        let (_occupied, occupied_address) = socket().await;

        assert!(matches!(UdpLink::bind(occupied_address, loopback()).await, Err(UdpLinkError::Io(ErrorKind::AddrInUse))));
    }
}
