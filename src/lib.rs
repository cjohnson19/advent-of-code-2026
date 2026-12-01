use std::{collections::HashMap, hash::Hash};

pub mod template;

// Use this file to add helper functions and additional modules.

/// Returns a hashmap of the items along with the number of times it occurs in
/// the iterator
///
/// ```
/// # use advent_of_code::Counter;
///
/// let c = vec![1, 2, 2].into_iter().counter();
/// assert_eq!(c.get(&1), Some(&1));
/// assert_eq!(c.get(&2), Some(&2));
/// assert_eq!(c.get(&300), None);
/// ```
pub trait Counter: IntoIterator {
    fn counter(self) -> HashMap<Self::Item, usize>;
}

impl<I> Counter for I
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    fn counter(self) -> HashMap<Self::Item, usize> {
        self.into_iter().fold(HashMap::new(), |mut counts, item| {
            *counts.entry(item).or_insert(0) += 1;
            counts
        })
    }
}
