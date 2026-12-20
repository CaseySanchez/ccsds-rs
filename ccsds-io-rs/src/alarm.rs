/// Waits until an instant of the clock it is implemented for.
pub trait Alarm {
    type Instant;

    /// Completes at or after `instant`.
    fn wait_until(&mut self, instant: Self::Instant) -> impl Future<Output = ()>;
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::alarm::Alarm;
    use crate::test_support::block_on;

    struct SimulatedClock {
        now: Duration,
    }

    impl Alarm for SimulatedClock {
        type Instant = Duration;

        async fn wait_until(&mut self, instant: Self::Instant) {
            self.now = self.now.max(instant);
        }
    }

    async fn wait<EngineAlarm: Alarm<Instant = Duration>>(alarm: &mut EngineAlarm, instant: Duration) {
        alarm.wait_until(instant).await;
    }

    #[test]
    fn waits_until_instant() {
        let mut simulated_clock = SimulatedClock { now: Duration::from_secs(1) };

        block_on(wait(&mut simulated_clock, Duration::from_secs(5)));

        assert_eq!(simulated_clock.now, Duration::from_secs(5));
    }

    #[test]
    fn completes_for_past_instant() {
        let mut simulated_clock = SimulatedClock { now: Duration::from_secs(5) };

        block_on(wait(&mut simulated_clock, Duration::from_secs(1)));

        assert_eq!(simulated_clock.now, Duration::from_secs(5));
    }
}
