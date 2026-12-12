/// CCSDS 354.0-M-1 - 4.3.6.3.2 Signaling of Zeroize Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroizeRequest;

/// CCSDS 354.0-M-1 - 4.3.6.3.4 Signaling of Zeroize Response
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZeroizeReport {
    Successful,
    Unsuccessful,
}

#[cfg(test)]
mod test {
    use crate::service::zeroize::ZeroizeReport;
    use crate::service::zeroize::ZeroizeRequest;

    #[test]
    fn compares_zeroize_signals() {
        assert_eq!(ZeroizeRequest, ZeroizeRequest);
        assert_ne!(ZeroizeReport::Successful, ZeroizeReport::Unsuccessful);
    }
}
