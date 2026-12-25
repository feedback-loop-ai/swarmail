//! A line in which each owner has one turn after the other, however much stands in it.

use std::collections::VecDeque;

/// Items in line. Those of one owner keep their order.
pub struct Turns<T>(VecDeque<(String, VecDeque<T>)>);

impl<T> Default for Turns<T> {
    fn default() -> Self {
        Self(VecDeque::new())
    }
}

impl<T> Turns<T> {
    pub fn push(&mut self, owner: &str, item: T) {
        self.lane(owner).push_back(item);
    }

    /// The next item. Its owner's next turn is after everybody else's.
    pub fn take(&mut self) -> Option<(String, T)> {
        let (owner, mut items) = self.0.pop_front()?;
        let item = items.pop_front()?;
        if !items.is_empty() {
            self.0.push_back((owner.clone(), items));
        }
        Some((owner, item))
    }

    /// Puts an item that was taken before the others of its owner.
    pub fn put_back(&mut self, owner: &str, item: T) {
        self.lane(owner).push_front(item);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn count(&self, owner: &str) -> usize {
        let lane = self.0.iter().find(|(name, _)| name == owner);
        lane.map_or(0, |(_, items)| items.len())
    }

    pub fn of(&self, owner: &str) -> impl Iterator<Item = &T> {
        let lane = self.0.iter().find(|(name, _)| name == owner);
        lane.into_iter().flat_map(|(_, items)| items)
    }

    fn lane(&mut self, owner: &str) -> &mut VecDeque<T> {
        let place = self.0.iter().position(|(name, _)| name == owner);
        let place = place.unwrap_or_else(|| {
            self.0.push_back((owner.into(), VecDeque::new()));
            self.0.len() - 1
        });
        &mut self.0[place].1
    }
}
