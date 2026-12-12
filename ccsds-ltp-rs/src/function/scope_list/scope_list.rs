use crate::function::scope_list::Scope;
use crate::function::scope_list::ScopeListError;

/// RFC 5326 - 2 Terminology
#[derive(Debug)]
pub struct ScopeList<'s> {
    pub scopes: &'s mut [Scope],
    pub length: usize,
}

impl<'s> ScopeList<'s> {
    /// RFC 5326 - 2 Terminology
    pub fn new(scopes: &'s mut [Scope]) -> Self {
        Self { scopes, length: 0 }
    }

    /// RFC 5326 - 2 Terminology
    pub fn clear(&mut self) {
        self.length = 0;
    }

    /// RFC 5326 - 2 Terminology
    pub fn iter(&self) -> impl Iterator<Item = Scope> + '_ {
        self.scopes[..self.length].iter().copied()
    }

    /// RFC 5326 - 2 Terminology
    pub fn insert(&mut self, scope: Scope) -> Result<(), ScopeListError> {
        if scope.is_empty() {
            return Ok(());
        }

        let mut first = 0;

        while first < self.length && self.scopes[first].upper_bound < scope.lower_bound {
            first += 1;
        }

        let mut last = first;

        while last < self.length && self.scopes[last].lower_bound <= scope.upper_bound {
            last += 1;
        }

        if first == last {
            if self.length >= self.scopes.len() {
                return Err(ScopeListError::CapacityExceeded);
            }

            self.scopes.copy_within(first..self.length, first + 1);
            self.scopes[first] = scope;
            self.length += 1;

            return Ok(());
        }

        let merged = Scope::new(scope.lower_bound.min(self.scopes[first].lower_bound), scope.upper_bound.max(self.scopes[last - 1].upper_bound));

        self.scopes[first] = merged;
        self.scopes.copy_within(last..self.length, first + 1);
        self.length -= last - first - 1;

        Ok(())
    }

    /// RFC 5326 - 2 Terminology
    pub fn contains(&self, scope: Scope) -> bool {
        if scope.is_empty() {
            return true;
        }

        self.iter().any(|listed| listed.lower_bound <= scope.lower_bound && scope.upper_bound <= listed.upper_bound)
    }

    /// RFC 5326 - 2 Terminology
    pub fn intersection(&self, scope: Scope) -> impl Iterator<Item = Scope> + '_ {
        self.iter()
            .map(move |listed| Scope::new(listed.lower_bound.max(scope.lower_bound), listed.upper_bound.min(scope.upper_bound)))
            .filter(|intersected| !intersected.is_empty())
    }

    /// RFC 5326 - 2 Terminology
    pub fn complement(&self, scope: Scope) -> impl Iterator<Item = Scope> + '_ {
        let mut position = scope.lower_bound;
        let mut listed = self.intersection(scope);
        let mut finished = scope.is_empty();

        core::iter::from_fn(move || {
            while !finished {
                match listed.next() {
                    Some(intersected) => {
                        let missing = Scope::new(position, intersected.lower_bound);

                        position = intersected.upper_bound;

                        if !missing.is_empty() {
                            return Some(missing);
                        }
                    },
                    None => {
                        finished = true;

                        let missing = Scope::new(position, scope.upper_bound);

                        if !missing.is_empty() {
                            return Some(missing);
                        }
                    },
                }
            }

            None
        })
    }

    /// RFC 5326 - 2 Terminology
    pub fn maximum_upper_bound(&self) -> Option<u64> {
        self.iter().last().map(|listed| listed.upper_bound)
    }
}

#[cfg(test)]
mod test {
    use crate::function::scope_list::Scope;
    use crate::function::scope_list::ScopeListError;
    use crate::function::scope_list::scope_list::ScopeList;

    #[test]
    fn merges_overlapping_and_adjacent_scopes() {
        let mut scopes = [Scope::default(); 4];
        let mut scope_list = ScopeList::new(&mut scopes);

        assert_eq!(scope_list.insert(Scope::new(10, 20)), Ok(()));
        assert_eq!(scope_list.insert(Scope::new(30, 40)), Ok(()));
        assert_eq!(scope_list.insert(Scope::new(0, 5)), Ok(()));
        assert_eq!(scope_list.insert(Scope::new(5, 5)), Ok(()));
        assert_eq!(scope_list.iter().count(), 3);
        assert_eq!(scope_list.insert(Scope::new(20, 30)), Ok(()));
        assert!(scope_list.iter().eq([Scope::new(0, 5), Scope::new(10, 40)]));
        assert_eq!(scope_list.insert(Scope::new(3, 12)), Ok(()));
        assert_eq!(scope_list.iter().next(), Some(Scope::new(0, 40)));
        assert_eq!(scope_list.length, 1);
    }

    #[test]
    fn rejects_a_scope_beyond_capacity() {
        let mut scopes = [Scope::default(); 1];
        let mut scope_list = ScopeList::new(&mut scopes);

        assert_eq!(scope_list.insert(Scope::new(0, 1)), Ok(()));
        assert_eq!(scope_list.insert(Scope::new(2, 3)), Err(ScopeListError::CapacityExceeded));
        assert_eq!(scope_list.insert(Scope::new(1, 3)), Ok(()));
    }

    #[test]
    fn computes_containment_intersection_and_complement() {
        let mut scopes = [Scope::default(); 4];
        let mut scope_list = ScopeList::new(&mut scopes);

        scope_list.insert(Scope::new(1000, 2000)).unwrap();
        scope_list.insert(Scope::new(3000, 3500)).unwrap();

        assert!(scope_list.contains(Scope::new(1000, 2000)));
        assert!(!scope_list.contains(Scope::new(1000, 3000)));
        assert!(scope_list.intersection(Scope::new(1500, 3200)).eq([Scope::new(1500, 2000), Scope::new(3000, 3200)]));
        assert!(scope_list.complement(Scope::new(0, 6000)).eq([Scope::new(0, 1000), Scope::new(2000, 3000), Scope::new(3500, 6000)]));
        assert!(scope_list.complement(Scope::new(1000, 2000)).eq([]));
        assert_eq!(scope_list.maximum_upper_bound(), Some(3500));
    }
}
