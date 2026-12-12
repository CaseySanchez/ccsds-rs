/// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub left_edge: u64,
    pub length: u64,
}

impl Fill {
    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn new(left_edge: u64, length: u64) -> Self {
        Self { left_edge, length }
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn right_edge(&self) -> Option<u64> {
        match self.length.checked_sub(1) {
            Some(span) => self.left_edge.checked_add(span),
            None => None,
        }
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn contains(&self, custody_identifier: u64) -> bool {
        match self.right_edge() {
            Some(right_edge) => self.left_edge <= custody_identifier && custody_identifier <= right_edge,
            None => false,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::fill::Fill;

    #[test]
    fn computes_the_right_edge() {
        assert_eq!(Fill::new(10, 1).right_edge(), Some(10));
        assert_eq!(Fill::new(10, 5).right_edge(), Some(14));
        assert_eq!(Fill::new(10, 0).right_edge(), None);
        assert_eq!(Fill::new(u64::MAX, 2).right_edge(), None);
    }

    #[test]
    fn contains_each_custody_identifier_in_the_fill() {
        let fill = Fill::new(10, 3);

        assert!(!fill.contains(9));
        assert!(fill.contains(10));
        assert!(fill.contains(12));
        assert!(!fill.contains(13));
    }
}
