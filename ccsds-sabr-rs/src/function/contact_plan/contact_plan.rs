use crate::function::ContactGraphRoutingError;
use crate::function::contact_plan::Contact;
use crate::function::contact_plan::RangeInterval;

/// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
#[derive(Debug, PartialEq, Eq)]
pub struct ContactPlan<'a> {
    pub contacts: &'a mut [Option<Contact>],
    pub range_intervals: &'a mut [Option<RangeInterval>],
    pub version: u64,
}

impl<'a> ContactPlan<'a> {
    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn new(contacts: &'a mut [Option<Contact>], range_intervals: &'a mut [Option<RangeInterval>]) -> Self {
        Self { contacts, range_intervals, version: 0 }
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn add_contact(&mut self, contact: Contact) -> Result<usize, ContactGraphRoutingError> {
        match self.contacts.iter().position(|slot| slot.is_none()) {
            Some(index) => {
                self.contacts[index] = Some(contact);
                self.version = self.version.wrapping_add(1);

                Ok(index)
            },
            None => Err(ContactGraphRoutingError::ContactPoolFull),
        }
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn remove_contact(&mut self, index: usize) -> Option<Contact> {
        let contact = match self.contacts.get_mut(index) {
            Some(slot) => slot.take(),
            None => None,
        };

        if contact.is_some() {
            self.version = self.version.wrapping_add(1);
        }

        contact
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn add_range_interval(&mut self, range_interval: RangeInterval) -> Result<usize, ContactGraphRoutingError> {
        match self.range_intervals.iter().position(|slot| slot.is_none()) {
            Some(index) => {
                self.range_intervals[index] = Some(range_interval);
                self.version = self.version.wrapping_add(1);

                Ok(index)
            },
            None => Err(ContactGraphRoutingError::RangeIntervalPoolFull),
        }
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn remove_range_interval(&mut self, index: usize) -> Option<RangeInterval> {
        let range_interval = match self.range_intervals.get_mut(index) {
            Some(slot) => slot.take(),
            None => None,
        };

        if range_interval.is_some() {
            self.version = self.version.wrapping_add(1);
        }

        range_interval
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn contact(&self, index: usize) -> Option<Contact> {
        match self.contacts.get(index) {
            Some(slot) => *slot,
            None => None,
        }
    }

    /// CCSDS 734.3-B-1 - 2.3.1 Contact Plans
    pub fn range(&self, sending_node: u64, receiving_node: u64, time: u64) -> Option<u64> {
        self.range_intervals
            .iter()
            .flatten()
            .find(|range_interval| {
                let nodes_match = (range_interval.sending_node == sending_node && range_interval.receiving_node == receiving_node)
                    || (range_interval.sending_node == receiving_node && range_interval.receiving_node == sending_node);

                nodes_match && range_interval.start_time <= time && time < range_interval.end_time
            })
            .map(|range_interval| range_interval.range)
    }

    /// CCSDS 734.3-B-1 - 3.2.2 Contact Plan Check
    pub fn identifies_transmission_to(&self, destination_node: u64) -> bool {
        self.contacts.iter().flatten().any(|contact| contact.receiving_node == destination_node)
    }

    /// CCSDS 734.3-B-1 - 3.2.3 Route Pruning
    pub fn prune(&mut self, now: u64) {
        for slot in self.contacts.iter_mut() {
            if slot.is_some_and(|contact| contact.end_time < now) {
                *slot = None;
                self.version = self.version.wrapping_add(1);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::ContactGraphRoutingError;
    use crate::function::contact_plan::Contact;
    use crate::function::contact_plan::RangeInterval;
    use crate::function::contact_plan::contact_plan::ContactPlan;

    #[test]
    fn adds_and_removes_contacts() {
        let mut contacts = [None; 1];
        let mut range_intervals = [None; 1];
        let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let contact = Contact::new(1, 2, 1000, 1100, 1000);

        assert_eq!(contact_plan.add_contact(contact), Ok(0));
        assert_eq!(contact_plan.add_contact(contact), Err(ContactGraphRoutingError::ContactPoolFull));
        assert_eq!(contact_plan.version, 1);
        assert_eq!(contact_plan.contact(0), Some(contact));
        assert_eq!(contact_plan.remove_contact(0), Some(contact));
        assert_eq!(contact_plan.remove_contact(0), None);
        assert_eq!(contact_plan.version, 2);
    }

    #[test]
    fn finds_the_range_between_two_nodes() {
        let mut contacts = [None; 1];
        let mut range_intervals = [None; 1];
        let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let range_interval = RangeInterval {
            sending_node: 1,
            receiving_node: 2,
            start_time: 1000,
            end_time: 1100,
            range: 30,
        };

        assert_eq!(contact_plan.add_range_interval(range_interval), Ok(0));
        assert_eq!(contact_plan.add_range_interval(range_interval), Err(ContactGraphRoutingError::RangeIntervalPoolFull));
        assert_eq!(contact_plan.range(1, 2, 1000), Some(30));
        assert_eq!(contact_plan.range(2, 1, 1099), Some(30));
        assert_eq!(contact_plan.range(1, 2, 1100), None);
        assert_eq!(contact_plan.range(1, 3, 1000), None);
        assert_eq!(contact_plan.remove_range_interval(0), Some(range_interval));
        assert_eq!(contact_plan.range(1, 2, 1000), None);
    }

    #[test]
    fn checks_for_transmission_to_a_destination() {
        let mut contacts = [None; 1];
        let mut range_intervals = [None; 1];
        let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

        contact_plan.add_contact(Contact::new(1, 2, 1000, 1100, 1000)).unwrap();

        assert!(contact_plan.identifies_transmission_to(2));
        assert!(!contact_plan.identifies_transmission_to(3));
    }

    #[test]
    fn deletes_contacts_whose_end_time_is_in_the_past() {
        let mut contacts = [None; 2];
        let mut range_intervals = [None; 1];
        let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

        contact_plan.add_contact(Contact::new(1, 2, 1000, 1100, 1000)).unwrap();
        contact_plan.add_contact(Contact::new(1, 2, 1200, 1300, 1000)).unwrap();
        contact_plan.prune(1100);

        assert_eq!(contact_plan.version, 2);

        contact_plan.prune(1101);

        assert_eq!(contact_plan.contact(0), None);
        assert!(contact_plan.contact(1).is_some());
        assert_eq!(contact_plan.version, 3);
    }
}
