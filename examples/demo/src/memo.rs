use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::num::NonZeroUsize;

/// Remembers the value a loader gave for each of the keys used most
/// recently, up to a capacity.
pub struct Memo<K, V> {
    capacity: NonZeroUsize,
    values: HashMap<K, V>,
    /// The remembered keys, from the one used longest ago to the newest.
    recency: VecDeque<K>,
}

impl<K: Clone + Eq + Hash, V: Clone> Memo<K, V> {
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            values: HashMap::new(),
            recency: VecDeque::new(),
        }
    }

    /// The value for `key`: the remembered one, or else the one `load`
    /// gives, which the memo then remembers in place of the key used longest
    /// ago.
    pub fn get(&mut self, key: K, load: impl FnOnce(&K) -> V) -> V {
        if let Some(value) = self.values.get(&key) {
            let value = value.clone();
            self.touch(&key);
            return value;
        }

        let value = load(&key);
        if self.values.len() == self.capacity.get()
            && let Some(oldest) = self.recency.pop_front()
        {
            self.values.remove(&oldest);
        }
        self.values.insert(key.clone(), value.clone());
        self.recency.push_back(key);

        value
    }

    /// Forgets `key`. Returns whether the memo remembered it.
    pub fn forget(&mut self, key: &K) -> bool {
        self.recency.retain(|remembered| remembered != key);

        self.values.remove(key).is_some()
    }

    /// How many keys the memo remembers.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    fn touch(&mut self, key: &K) {
        self.recency.retain(|remembered| remembered != key);
        self.recency.push_back(key.clone());
    }
}
