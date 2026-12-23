fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_cache::Cache;
use fjell_core::{Reader, Store};
use fjell_lib::MemoryStore;
use fjell_types::{Error, Item, Key, Result};
use std::time::Duration;

struct Source {
    calls: Vec<Key>,
    db: MemoryStore,
}
impl Source {
    fn new() -> Result<Self> {
        Ok(Self {
            calls: vec![],
            db: MemoryStore::from_items(&rows())?,
        })
    }
}
impl Reader for Source {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        self.calls.push(key.clone());
        self.db.get(key)
    }
}
impl Store for Source {
    fn create(&mut self, item: &Item) -> Result<()> {
        self.db.create(item)
    }
    fn replace(&mut self, before: &Item, after: &Item) -> Result<()> {
        self.db.replace(before, after)?;
        Err(Error::Http(504))
    }
    fn remove(&mut self, item: &Item) -> Result<()> {
        self.db.remove(item)
    }
}
#[test]
fn lru_and_expiry() -> Result<()> {
    let items = rows();
    let (a, b, c) = (items[0].key(), items[1].key(), items[2].key());
    let mut cache = Cache::new(Source::new()?, Duration::from_secs(30), 2)?;
    for k in [a, b, a, c, b] {
        assert_eq!(cache.get(k)?.as_ref().map(Item::key), Some(k));
    }
    assert_eq!(
        cache.into_inner().calls.iter().collect::<Vec<_>>(),
        [a, b, c, b]
    );
    let mut short = Cache::new(Source::new()?, Duration::from_nanos(1), 1)?;
    short.get(a)?;
    std::thread::sleep(Duration::from_millis(1));
    short.get(a)?;
    assert_eq!(short.into_inner().calls.len(), 2);
    assert!(Cache::new(Source::new()?, Duration::ZERO, 1).is_err());
    assert!(Cache::new(Source::new()?, Duration::from_secs(1), 0).is_err());
    Ok(())
}
#[test]
fn invalidate_on_uncertain_writes() -> Result<()> {
    let mut cache = Cache::new(Source::new()?, Duration::from_secs(30), 2)?;
    let entry = &rows()[2];
    let key = entry.key();
    assert_eq!(cache.get(key)?.as_ref(), Some(entry));
    let edited = entry.with_field("revision", 2.into())?;
    assert!(matches!(
        cache.replace(entry, &edited),
        Err(Error::Http(504))
    ));
    assert_eq!(cache.get(key)?.as_ref(), Some(&edited));
    cache.remove(&edited)?;
    assert_eq!(cache.get(key)?, None);
    cache.create(entry)?;
    assert_eq!(cache.get(key)?.as_ref(), Some(entry));
    cache.clear();
    assert_eq!(cache.get(key)?.as_ref(), Some(entry));
    assert_eq!(cache.into_inner().calls.len(), 5);
    Ok(())
}
#[test]
fn wrong_key() -> Result<()> {
    struct Wrong;
    impl Reader for Wrong {
        fn get(&mut self, _: &Key) -> Result<Option<Item>> {
            Ok(Some(rows()[0].clone()))
        }
    }
    let mut cache = Cache::new(Wrong, Duration::from_secs(5), 1)?;
    assert!(cache.get(rows()[2].key()).is_err());
    Ok(())
}
