pub mod contact_plan;

use crate::function::PRIORITY_LEVELS;

/// CCSDS 734.3-B-1 - 2.4.2 OWLT Margin
pub const SPEED_OF_LIGHT_MILES_PER_SECOND: u64 = 186_000;

/// CCSDS 734.3-B-1 - 2.4.2 OWLT Margin
pub const MAXIMUM_RATE_OF_CHANGE_IN_DISTANCE_MILES_PER_SECOND: u64 = 125;

/// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    pub sending_node: u64,
    pub receiving_node: u64,
    pub start_time: u64,
    pub end_time: u64,
    pub data_transmission_rate: u64,
    pub maximum_transmission_volumes: [u64; PRIORITY_LEVELS],
}

impl Contact {
    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn new(sending_node: u64, receiving_node: u64, start_time: u64, end_time: u64, data_transmission_rate: u64) -> Self {
        let mut contact = Self {
            sending_node,
            receiving_node,
            start_time,
            end_time,
            data_transmission_rate,
            maximum_transmission_volumes: [0; PRIORITY_LEVELS],
        };

        contact.maximum_transmission_volumes = [contact.volume(); PRIORITY_LEVELS];

        contact
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn duration(&self) -> u64 {
        self.end_time.saturating_sub(self.start_time)
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn volume(&self) -> u64 {
        self.duration().saturating_mul(self.data_transmission_rate)
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn is_terminated(&self, now: u64) -> bool {
        self.end_time <= now
    }
}

/// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeInterval {
    pub sending_node: u64,
    pub receiving_node: u64,
    pub start_time: u64,
    pub end_time: u64,
    pub range: u64,
}

/// CCSDS 734.3-B-1 - 2.4.2 OWLT Margin
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OneWayLightTimeMargin {
    pub maximum_rate_of_change_in_distance: u64,
}

impl OneWayLightTimeMargin {
    /// CCSDS 734.3-B-1 - 2.4.2 OWLT Margin
    pub fn new(maximum_rate_of_change_in_distance: u64) -> Self {
        Self { maximum_rate_of_change_in_distance }
    }

    /// CCSDS 734.3-B-1 - 2.4.2 OWLT Margin
    pub fn margin(&self, range: u64) -> u64 {
        range.saturating_mul(self.maximum_rate_of_change_in_distance).div_ceil(SPEED_OF_LIGHT_MILES_PER_SECOND)
    }
}

impl Default for OneWayLightTimeMargin {
    fn default() -> Self {
        Self::new(MAXIMUM_RATE_OF_CHANGE_IN_DISTANCE_MILES_PER_SECOND)
    }
}

#[cfg(test)]
mod test {
    use crate::function::contact_plan::Contact;
    use crate::function::contact_plan::OneWayLightTimeMargin;

    #[test]
    fn computes_the_duration_and_volume_of_a_contact() {
        let contact = Contact::new(1, 2, 1000, 1100, 1000);

        assert_eq!(contact.duration(), 100);
        assert_eq!(contact.volume(), 100_000);
        assert_eq!(contact.maximum_transmission_volumes, [100_000; 3]);
        assert!(!contact.is_terminated(1099));
        assert!(contact.is_terminated(1100));
    }

    #[test]
    fn computes_the_one_way_light_time_margin() {
        let one_way_light_time_margin = OneWayLightTimeMargin::default();

        assert_eq!(one_way_light_time_margin.margin(0), 0);
        assert_eq!(one_way_light_time_margin.margin(120), 1);
        assert_eq!(one_way_light_time_margin.margin(1488), 1);
        assert_eq!(one_way_light_time_margin.margin(1489), 2);
    }
}
