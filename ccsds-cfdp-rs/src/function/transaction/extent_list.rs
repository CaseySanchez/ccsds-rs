pub use crate::function::transaction::TransactionError;

use crate::function::transaction::Extent;

/// CCSDS 727.0-B-5 - 4.6.4.3.1 Acknowledged Mode Procedures at the Receiving Entity
#[derive(Debug)]
pub struct ExtentList<'s> {
    extents: &'s mut [Extent],
    length: usize,
}

impl<'s> ExtentList<'s> {
    pub fn new(extents: &'s mut [Extent]) -> Self {
        Self { extents, length: 0 }
    }

    /// Returns the extents in ascending order, none of which overlaps or adjoins another.
    pub fn extents(&self) -> &[Extent] {
        &self.extents[..self.length]
    }

    pub fn clear(&mut self) {
        self.length = 0;
    }

    /// Adds an extent, merging every extent that it overlaps or adjoins.
    pub fn add(&mut self, extent: Extent) -> Result<(), TransactionError> {
        if extent.start >= extent.end {
            return Ok(());
        }

        let first = self.extents().partition_point(|existing| existing.end < extent.start);
        let last = self.extents().partition_point(|existing| existing.start <= extent.end);

        if first == last {
            if self.length == self.extents.len() {
                return Err(TransactionError::ExtentListFull);
            }

            self.extents.copy_within(first..self.length, first + 1);
            self.extents[first] = extent;
            self.length += 1;

            return Ok(());
        }

        let merged = Extent::new(extent.start.min(self.extents[first].start), extent.end.max(self.extents[last - 1].end));

        self.extents[first] = merged;
        self.extents.copy_within(last..self.length, first + 1);
        self.length -= last - first - 1;

        Ok(())
    }

    /// Removes the first `length` octets of the first extent.
    pub fn remove_first(&mut self, length: u64) {
        let first = match self.extents().first() {
            Some(first) => *first,
            None => return,
        };

        let start = first.start.saturating_add(length);

        if start < first.end {
            self.extents[0].start = start;

            return;
        }

        self.extents.copy_within(1..self.length, 0);
        self.length -= 1;
    }

    /// Returns the first gap within `scope`.
    pub fn next_gap(&self, scope: Extent) -> Option<Extent> {
        let mut start = scope.start;

        for extent in self.extents() {
            if extent.start > start {
                let end = extent.start.min(scope.end);

                if start < end {
                    return Some(Extent::new(start, end));
                }

                return None;
            }

            start = start.max(extent.end);
        }

        if start < scope.end {
            return Some(Extent::new(start, scope.end));
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::function::transaction::Extent;
    use crate::function::transaction::TransactionError;
    use crate::function::transaction::extent_list::ExtentList;

    #[test]
    fn merges_overlapping_and_adjoining_extents() {
        let mut extents = [Extent::default(); 3];
        let mut extent_list = ExtentList::new(&mut extents);

        for (start, end) in [(10, 20), (30, 40), (0, 5)] {
            assert_eq!(extent_list.add(Extent::new(start, end)), Ok(()));
        }

        assert_eq!(extent_list.extents(), &[Extent::new(0, 5), Extent::new(10, 20), Extent::new(30, 40)]);
        assert_eq!(extent_list.add(Extent::new(50, 60)), Err(TransactionError::ExtentListFull));
        assert_eq!(extent_list.add(Extent::new(5, 10)), Ok(()));
        assert_eq!(extent_list.extents(), &[Extent::new(0, 20), Extent::new(30, 40)]);
        assert_eq!(extent_list.add(Extent::new(12, 35)), Ok(()));
        assert_eq!(extent_list.extents(), &[Extent::new(0, 40)]);
        assert_eq!(extent_list.add(Extent::new(7, 7)), Ok(()));
        assert_eq!(extent_list.extents(), &[Extent::new(0, 40)]);

        extent_list.clear();

        assert!(extent_list.extents().is_empty());
    }

    #[test]
    fn finds_gaps_within_scope() {
        let mut extents = [Extent::default(); 2];
        let mut extent_list = ExtentList::new(&mut extents);

        assert_eq!(extent_list.next_gap(Extent::new(0, 0)), None);
        assert_eq!(extent_list.next_gap(Extent::new(0, 9)), Some(Extent::new(0, 9)));

        assert_eq!(extent_list.add(Extent::new(2, 4)), Ok(()));
        assert_eq!(extent_list.add(Extent::new(6, 8)), Ok(()));

        assert_eq!(extent_list.next_gap(Extent::new(0, 9)), Some(Extent::new(0, 2)));
        assert_eq!(extent_list.next_gap(Extent::new(2, 9)), Some(Extent::new(4, 6)));
        assert_eq!(extent_list.next_gap(Extent::new(5, 9)), Some(Extent::new(5, 6)));
        assert_eq!(extent_list.next_gap(Extent::new(6, 9)), Some(Extent::new(8, 9)));
        assert_eq!(extent_list.next_gap(Extent::new(6, 8)), None);
        assert_eq!(extent_list.next_gap(Extent::new(2, 4)), None);
    }

    #[test]
    fn removes_leading_octets() {
        let mut extents = [Extent::default(); 2];
        let mut extent_list = ExtentList::new(&mut extents);

        extent_list.remove_first(1);

        assert_eq!(extent_list.add(Extent::new(2, 4)), Ok(()));
        assert_eq!(extent_list.add(Extent::new(6, 8)), Ok(()));

        extent_list.remove_first(1);

        assert_eq!(extent_list.extents(), &[Extent::new(3, 4), Extent::new(6, 8)]);

        extent_list.remove_first(5);

        assert_eq!(extent_list.extents(), &[Extent::new(6, 8)]);
    }
}
