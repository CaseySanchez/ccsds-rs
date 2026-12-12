pub mod scope_list;

/// RFC 5326 - 2 Terminology
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scope {
    pub lower_bound: u64,
    pub upper_bound: u64,
}

impl Scope {
    /// RFC 5326 - 2 Terminology
    pub fn new(lower_bound: u64, upper_bound: u64) -> Self {
        Self { lower_bound, upper_bound }
    }

    /// RFC 5326 - 2 Terminology
    pub fn is_empty(&self) -> bool {
        self.lower_bound >= self.upper_bound
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeListError {
    CapacityExceeded,
}
