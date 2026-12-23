//! A scoped read-through cache with bounded capacity, expiry and write invalidation.
#![forbid(unsafe_code)]

use fjell_core::{Reader, Store};
use fjell_types::{Item, Key, Result, check};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
pub struct Cache<R> {
    reader: R,
    capacity: usize,
    ttl: Duration,
    entries: VecDeque<(Instant, Item)>,
}
impl<R: Reader> Cache<R> {
    pub fn new(reader: R, ttl: Duration, capacity: usize) -> Result<Self> {
        check(!ttl.is_zero() && capacity > 0, "invalid cache bounds")?;
        Ok(Self {
            reader,
            capacity,
            ttl,
            entries: VecDeque::new(),
        })
    }
    pub fn invalidate(&mut self, key: &Key) {
        self.entries.retain(|(_, item)| item.key() != key);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn into_inner(self) -> R {
        self.reader
    }
}
impl<R: Reader> Reader for Cache<R> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        if let Some((i, _)) = self
            .entries
            .iter()
            .enumerate()
            .find(|(_, (_, item))| item.key() == key)
            && let Some((at, item)) = self.entries.remove(i)
            && at.elapsed() < self.ttl
        {
            self.entries.push_back((at, item.clone()));
            return Ok(Some(item));
        }
        let item = self.reader.get(key)?;
        if let Some(row) = &item {
            check(row.key() == key, "unexpected identity")?;
            if self.entries.len() == self.capacity {
                self.entries.pop_front();
            }
            self.entries.push_back((Instant::now(), row.clone()));
        }
        Ok(item)
    }
}

/// A writable backing store enables mutation forwarding. Invalidate even after
/// an error because the outcome of a failed network operation can be unknown.
impl<S: Store> Store for Cache<S> {
    fn create(&mut self, item: &Item) -> Result<()> {
        self.invalidate(item.key());
        self.reader.create(item)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        self.invalidate(expected.key());
        self.reader.replace(expected, replacement)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        self.invalidate(expected.key());
        self.reader.remove(expected)
    }
}
