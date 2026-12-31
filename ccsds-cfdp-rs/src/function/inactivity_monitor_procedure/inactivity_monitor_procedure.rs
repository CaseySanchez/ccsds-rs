use core::time::Duration;

use crate::function::transaction::Timer;

/// CCSDS 727.0-B-5 - 4.10 Inactivity Monitor Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InactivityMonitorProcedure;

impl InactivityMonitorProcedure {
    /// CCSDS 727.0-B-5 - 4.10.1 Inactivity Monitor Procedures
    pub fn monitor(&self, inactivity_timer: &mut Option<Timer>, now: Duration, transaction_inactivity_limit: Duration, inhibited: bool) {
        let mut timer = Timer::start(now, transaction_inactivity_limit);

        if inhibited {
            timer.suspend(now);
        }

        *inactivity_timer = Some(timer);
    }

    /// CCSDS 727.0-B-5 - 4.10.1 Inactivity Monitor Procedures
    pub fn expire(&self, inactivity_timer: &mut Option<Timer>, now: Duration) -> bool {
        if inactivity_timer.is_some_and(|inactivity_timer| inactivity_timer.is_expired(now)) {
            *inactivity_timer = None;

            return true;
        }

        false
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::inactivity_monitor_procedure::inactivity_monitor_procedure::InactivityMonitorProcedure;

    #[test]
    fn detects_inactivity_once() {
        let mut inactivity_timer = None;

        InactivityMonitorProcedure.monitor(&mut inactivity_timer, Duration::ZERO, Duration::from_secs(5), false);

        assert!(!InactivityMonitorProcedure.expire(&mut inactivity_timer, Duration::from_secs(4)));
        assert!(InactivityMonitorProcedure.expire(&mut inactivity_timer, Duration::from_secs(5)));
        assert!(!InactivityMonitorProcedure.expire(&mut inactivity_timer, Duration::from_secs(5)));
    }

    #[test]
    fn does_not_run_while_inhibited() {
        let mut inactivity_timer = None;

        InactivityMonitorProcedure.monitor(&mut inactivity_timer, Duration::ZERO, Duration::from_secs(5), true);

        assert!(!InactivityMonitorProcedure.expire(&mut inactivity_timer, Duration::from_secs(50)));
    }
}
