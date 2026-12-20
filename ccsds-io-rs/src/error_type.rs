/// Error type shared by the I/O traits of an implementation.
pub trait ErrorType {
    type Error;
}

#[cfg(test)]
mod test {
    use crate::error_type::ErrorType;

    struct Transport;

    impl ErrorType for Transport {
        type Error = u8;
    }

    fn error<T: ErrorType<Error = u8>>(error: T::Error) -> u8 {
        error
    }

    #[test]
    fn resolves_error_type() {
        assert_eq!(error::<Transport>(7), 7);
    }
}
