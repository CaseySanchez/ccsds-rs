use crate::deliver::Deliver;
use crate::error_type::ErrorType;

/// The most errors of a provider that `DeliverProviderErrors` accepts for one input, and the most failures of one expiration that `FailedExpiration` allows before another event.
pub const PROVIDER_ERRORS_MAXIMUM: usize = 8;

/// What a wrapper does with the outputs that follow an accepted error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Polling {
    Continue,
    Stop,
}

/// The error of a provider that was not accepted, or the error of the user it was delivered to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnhandledError<ProviderError, UserError> {
    ProviderError(ProviderError),
    UserError(UserError),
}

/// Decides whether an error of a provider ends the delivery of its outputs.
pub trait HandleProviderError<ProviderError, User: ErrorType> {
    fn handle(&mut self, provider_error: ProviderError, user: &mut User) -> impl Future<Output = Result<Polling, UnhandledError<ProviderError, User::Error>>>;
}

/// Returns each error to the caller of the wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReturnProviderErrors;

impl<ProviderError, User: ErrorType> HandleProviderError<ProviderError, User> for ReturnProviderErrors {
    async fn handle(&mut self, provider_error: ProviderError, _user: &mut User) -> Result<Polling, UnhandledError<ProviderError, User::Error>> {
        Err(UnhandledError::ProviderError(provider_error))
    }
}

/// Delivers each error of one input to the user, and stops the delivery of its outputs at `PROVIDER_ERRORS_MAXIMUM` errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeliverProviderErrors {
    count: usize,
}

impl DeliverProviderErrors {
    pub fn new() -> Self {
        Self { count: 0 }
    }

    /// Number of errors handled.
    pub fn count(&self) -> usize {
        self.count
    }
}

impl<ProviderError, User: Deliver<ProviderError>> HandleProviderError<ProviderError, User> for DeliverProviderErrors {
    async fn handle(&mut self, provider_error: ProviderError, user: &mut User) -> Result<Polling, UnhandledError<ProviderError, User::Error>> {
        self.count += 1;

        if let Err(user_error) = user.deliver(provider_error).await {
            return Err(UnhandledError::UserError(user_error));
        }

        if self.count < PROVIDER_ERRORS_MAXIMUM { Ok(Polling::Continue) } else { Ok(Polling::Stop) }
    }
}

/// Keeps a wrapper from repeating without end an expiration that fails and stays due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FailedExpiration<Instant> {
    expiration: Option<Instant>,
    failures: usize,
}

impl<Instant: PartialEq> FailedExpiration<Instant> {
    pub fn new() -> Self {
        Self { expiration: None, failures: 0 }
    }

    /// The expiration to wait for: `next_expiration`, or `None` once it has failed `PROVIDER_ERRORS_MAXIMUM` times since the last other event.
    pub fn awaited(&self, next_expiration: Option<Instant>) -> Option<Instant> {
        if self.failures >= PROVIDER_ERRORS_MAXIMUM && self.expiration == next_expiration { None } else { next_expiration }
    }

    /// Counts a failure of `expiration`.
    pub fn record(&mut self, expiration: Option<Instant>) {
        if self.expiration != expiration {
            self.failures = 0;
        }

        self.expiration = expiration;
        self.failures += 1;
    }

    /// Allows the expiration again after another event, which may have removed the cause of its failure.
    pub fn reset(&mut self) {
        self.expiration = None;
        self.failures = 0;
    }
}

impl<Instant: PartialEq> Default for FailedExpiration<Instant> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use crate::deliver::Deliver;
    use crate::error_type::ErrorType;
    use crate::provider_error::DeliverProviderErrors;
    use crate::provider_error::FailedExpiration;
    use crate::provider_error::HandleProviderError;
    use crate::provider_error::PROVIDER_ERRORS_MAXIMUM;
    use crate::provider_error::Polling;
    use crate::provider_error::ReturnProviderErrors;
    use crate::provider_error::UnhandledError;
    use crate::test_support::block_on;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct ProviderError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Rejected;

    struct User {
        provider_errors: usize,
        rejected: bool,
    }

    impl ErrorType for User {
        type Error = Rejected;
    }

    impl Deliver<ProviderError> for User {
        async fn deliver(&mut self, _provider_error: ProviderError) -> Result<(), Self::Error> {
            if self.rejected {
                return Err(Rejected);
            }

            self.provider_errors += 1;

            Ok(())
        }
    }

    #[test]
    fn returns_provider_errors() {
        let mut user = User { provider_errors: 0, rejected: false };

        assert_eq!(block_on(ReturnProviderErrors.handle(ProviderError, &mut user)), Err(UnhandledError::ProviderError(ProviderError)));
        assert_eq!(user.provider_errors, 0);
    }

    #[test]
    fn delivers_provider_errors_up_to_the_maximum() {
        let mut user = User { provider_errors: 0, rejected: false };
        let mut deliver_provider_errors = DeliverProviderErrors::new();

        for _ in 1..PROVIDER_ERRORS_MAXIMUM {
            assert_eq!(block_on(deliver_provider_errors.handle(ProviderError, &mut user)), Ok(Polling::Continue));
        }

        assert_eq!(block_on(deliver_provider_errors.handle(ProviderError, &mut user)), Ok(Polling::Stop));
        assert_eq!(deliver_provider_errors.count(), PROVIDER_ERRORS_MAXIMUM);
        assert_eq!(user.provider_errors, PROVIDER_ERRORS_MAXIMUM);
    }

    #[test]
    fn returns_the_user_error() {
        let mut user = User { provider_errors: 0, rejected: true };
        let mut deliver_provider_errors = DeliverProviderErrors::default();

        assert_eq!(block_on(deliver_provider_errors.handle(ProviderError, &mut user)), Err(UnhandledError::UserError(Rejected)));
        assert_eq!(deliver_provider_errors.count(), 1);
    }

    #[test]
    fn awaits_a_failed_expiration_again_only_after_a_reset() {
        let mut failed_expiration = FailedExpiration::default();

        for _ in 0..PROVIDER_ERRORS_MAXIMUM {
            assert_eq!(failed_expiration.awaited(Some(5)), Some(5));

            failed_expiration.record(Some(5));
        }

        assert_eq!(failed_expiration.awaited(Some(5)), None);
        assert_eq!(failed_expiration.awaited(Some(6)), Some(6));

        failed_expiration.reset();

        assert_eq!(failed_expiration.awaited(Some(5)), Some(5));
        assert_eq!(failed_expiration.awaited(None), None);
    }

    #[test]
    fn counts_the_failures_of_each_expiration_separately() {
        let mut failed_expiration = FailedExpiration::new();

        for expiration in 0..2 * PROVIDER_ERRORS_MAXIMUM {
            failed_expiration.record(Some(expiration));
        }

        assert_eq!(failed_expiration.awaited(Some(2 * PROVIDER_ERRORS_MAXIMUM - 1)), Some(2 * PROVIDER_ERRORS_MAXIMUM - 1));
    }
}
