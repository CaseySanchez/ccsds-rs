use crate::error_type::ErrorType;

/// Accepts one primitive, such as a request to the lower layer or an indication to the user.
pub trait Deliver<Primitive>: ErrorType {
    /// Completes when `primitive` has been accepted.
    fn deliver(&mut self, primitive: Primitive) -> impl Future<Output = Result<(), Self::Error>>;
}

#[cfg(test)]
mod test {
    use core::cell::Cell;

    use crate::deliver::Deliver;
    use crate::error_type::ErrorType;
    use crate::test_support::block_on;

    struct Counter {
        octets: usize,
        rejected: bool,
    }

    impl ErrorType for Counter {
        type Error = usize;
    }

    impl<'a> Deliver<&'a [u8]> for Counter {
        async fn deliver(&mut self, primitive: &'a [u8]) -> Result<(), Self::Error> {
            if self.rejected {
                return Err(primitive.len());
            }

            self.octets += primitive.len();

            Ok(())
        }
    }

    struct SharedCounter<'c> {
        octets: &'c Cell<usize>,
    }

    impl ErrorType for SharedCounter<'_> {
        type Error = usize;
    }

    impl<'a> Deliver<&'a [u8]> for SharedCounter<'_> {
        async fn deliver(&mut self, primitive: &'a [u8]) -> Result<(), Self::Error> {
            self.octets.set(self.octets.get() + primitive.len());

            Ok(())
        }
    }

    async fn deliver_octets<Lower>(lower: &mut Lower, data_unit: &[u8]) -> Result<(), Lower::Error>
    where
        Lower: for<'a> Deliver<&'a [u8]>,
    {
        lower.deliver(data_unit).await
    }

    #[test]
    fn delivers_primitive() {
        let mut counter = Counter { octets: 0, rejected: false };

        assert_eq!(block_on(deliver_octets(&mut counter, &[1, 2, 3])), Ok(()));
        assert_eq!(counter.octets, 3);
    }

    #[test]
    fn returns_error() {
        let mut counter = Counter { octets: 0, rejected: true };

        assert_eq!(block_on(deliver_octets(&mut counter, &[1, 2, 3])), Err(3));
        assert_eq!(counter.octets, 0);
    }

    #[test]
    fn delivers_through_non_send_implementation() {
        let octets = Cell::new(0);
        let mut shared_counter = SharedCounter { octets: &octets };

        assert_eq!(block_on(deliver_octets(&mut shared_counter, &[1, 2, 3])), Ok(()));
        assert_eq!(octets.get(), 3);
    }
}
