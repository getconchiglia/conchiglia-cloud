//! The key-value store of a user: for each game, the last revisions of its save.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context as _, Result};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;

/// A revision of a save. Devices only read the first four.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub key: String,
    pub revision: u64,
    /// Unix seconds.
    pub modified: u64,
    pub hash: String,
    /// The name of the game.
    #[serde(default)]
    pub title: String,
    /// The name of the device that sent it.
    #[serde(default)]
    pub device: String,
    /// Bytes, before it was compressed.
    #[serde(default)]
    pub size: u64,
}

/// How much a user may keep.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Each save number of a game counts as one.
    pub games: usize,
    /// Revisions of each save, the current one included.
    pub revisions: usize,
}

/// What is known about each revision, as JSON. Apart from the saves, so that
/// listing does not read them.
const ABOUT: TableDefinition<(&str, u64), &[u8]> = TableDefinition::new("about");
/// The saves, compressed.
const DATA: TableDefinition<(&str, u64), &[u8]> = TableDefinition::new("data");

pub struct Store(Database);

#[derive(Debug, PartialEq)]
pub enum Put {
    Done(Save),
    /// The upload is not based on the last revision, which is this.
    Outdated(Option<Save>),
    /// There are too many games to add another.
    Full,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let database = Database::create(path)
            .with_context(|| format!("cannot open {}; is it in use?", path.display()))?;
        // Reading a table that was never written would fail.
        let writing = database.begin_write()?;
        writing.open_table(ABOUT)?;
        writing.open_table(DATA)?;
        writing.commit()?;
        Ok(Self(database))
    }

    /// The last revision of each save.
    pub fn list(&self) -> Result<Vec<Save>> {
        let mut saves: Vec<Save> = Vec::new();
        for save in self.all()? {
            match saves.last_mut().filter(|last| last.key == save.key) {
                Some(last) => *last = save,
                None => saves.push(save),
            }
        }
        Ok(saves)
    }

    /// Every revision of every save, by key, the oldest first.
    pub fn all(&self) -> Result<Vec<Save>> {
        let table = self.0.begin_read()?.open_table(ABOUT)?;
        table
            .iter()?
            .map(|entry| Ok(serde_json::from_slice(entry?.1.value())?))
            .collect()
    }

    /// Every revision of a save, the oldest first.
    pub fn history(&self, key: &str) -> Result<Vec<Save>> {
        revisions(&self.0.begin_read()?.open_table(ABOUT)?, key)
    }

    pub fn get(&self, key: &str, revision: u64) -> Result<Option<Vec<u8>>> {
        let table = self.0.begin_read()?.open_table(DATA)?;
        Ok(table.get((key, revision))?.map(|d| d.value().to_vec()))
    }

    /// Adds `save` after the revision `base`, provided that this is the last one, or 0
    /// if there is none. The oldest ones beyond the limit are removed. The number of
    /// `save` is ignored.
    pub fn put(&self, base: u64, save: Save, data: &[u8], limits: Limits) -> Result<Put> {
        let key = &*save.key.clone();
        // Only one at a time can write, so nothing changes in the meantime.
        let writing = self.0.begin_write()?;
        let result = {
            let mut about = writing.open_table(ABOUT)?;
            let mut saves = writing.open_table(DATA)?;
            let history = revisions(&about, key)?;
            let last = history.last().map_or(0, |s| s.revision);
            if last != base {
                return Ok(Put::Outdated(history.last().cloned()));
            }
            if history.is_empty() && count(&about)? >= limits.games {
                return Ok(Put::Full);
            }
            let excess = (history.len() + 1).saturating_sub(limits.revisions);
            let excess = excess.min(history.len());
            for old in &history[..excess] {
                about.remove((key, old.revision))?;
                saves.remove((key, old.revision))?;
            }
            let mut save = save;
            save.revision = last + 1;
            if save.title.is_empty() {
                save.title = history.last().map_or(String::new(), |s| s.title.clone());
            }
            about.insert((key, save.revision), &*serde_json::to_vec(&save)?)?;
            saves.insert((key, save.revision), data)?;
            Put::Done(save)
        };
        writing.commit()?;
        Ok(result)
    }

    /// Makes an old revision the last one again. `None` if it is not there.
    pub fn restore(&self, key: &str, revision: u64, now: u64) -> Result<Option<Save>> {
        let history = self.history(key)?;
        let old = history.iter().find(|s| s.revision == revision);
        let (Some(old), Some(data)) = (old, self.get(key, revision)?) else {
            return Ok(None);
        };
        let save = Save {
            // Or a device with changes of its own would win over it.
            modified: now,
            ..old.clone()
        };
        let last = history.last().map_or(0, |s| s.revision);
        // One more than usual: the next upload removes what is too much.
        let limits = Limits {
            games: usize::MAX,
            revisions: usize::MAX,
        };
        Ok(match self.put(last, save, &data, limits)? {
            Put::Done(save) => Some(save),
            _ => None,
        })
    }

    /// Removes a save with all its revisions. Returns whether there was one.
    pub fn delete(&self, key: &str) -> Result<bool> {
        let writing = self.0.begin_write()?;
        let found = {
            let mut about = writing.open_table(ABOUT)?;
            let mut saves = writing.open_table(DATA)?;
            let history = revisions(&about, key)?;
            for save in &history {
                about.remove((key, save.revision))?;
                saves.remove((key, save.revision))?;
            }
            !history.is_empty()
        };
        writing.commit()?;
        Ok(found)
    }
}

/// The open stores. Each file can only be opened once.
pub struct Stores {
    data: PathBuf,
    open: Mutex<HashMap<String, Arc<Store>>>,
}

impl Stores {
    pub fn new(data: PathBuf) -> Self {
        Self {
            data,
            open: Mutex::default(),
        }
    }

    /// The user has to exist.
    pub fn of(&self, user: &str) -> Result<Arc<Store>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(store) = open.get(user) {
            return Ok(store.clone());
        }
        let store = Arc::new(Store::open(&self.data.join(user).join("saves.redb"))?);
        open.insert(user.to_owned(), store.clone());
        Ok(store)
    }

    /// Removes a user with all the saves.
    pub fn remove(&self, accounts: &Accounts, user: &str) -> Result<()> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.remove(user);
        accounts.remove(user)
    }
}

/// How many saves there are, whatever their revisions.
fn count(table: &impl ReadableTable<(&'static str, u64), &'static [u8]>) -> Result<usize> {
    let mut count = 0;
    let mut last = String::new();
    for entry in table.iter()? {
        let key = entry?.0;
        if key.value().0 != last {
            last = key.value().0.to_owned();
            count += 1;
        }
    }
    Ok(count)
}

fn revisions(
    table: &impl ReadableTable<(&'static str, u64), &'static [u8]>,
    key: &str,
) -> Result<Vec<Save>> {
    table
        .range((key, 0)..=(key, u64::MAX))?
        .map(|entry| Ok(serde_json::from_slice(entry?.1.value())?))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        games: 2,
        revisions: 3,
    };

    fn save(key: &str) -> Save {
        Save {
            key: key.into(),
            modified: 5,
            title: "Game".into(),
            ..Default::default()
        }
    }

    #[test]
    fn keeps_the_last_revisions() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("saves.redb");
        let store = Store::open(&path).unwrap();
        assert!(store.list().unwrap().is_empty());
        for revision in 1..=12 {
            let put = store.put(revision - 1, save("A"), &[revision as u8], LIMITS);
            assert!(matches!(put.unwrap(), Put::Done(s) if s.revision == revision));
        }
        store.put(0, save("A.1"), b"other", LIMITS).unwrap();
        let kept: Vec<_> = store.history("A").unwrap();
        let kept: Vec<_> = kept.iter().map(|s| s.revision).collect();
        assert_eq!(kept, (10..=12).collect::<Vec<_>>());
        assert_eq!(store.get("A", 9).unwrap(), None);
        assert_eq!(store.get("A", 10).unwrap(), Some(vec![10]));

        drop(store);
        let list = Store::open(&path).unwrap().list().unwrap();
        let list: Vec<_> = list.iter().map(|s| (&*s.key, s.revision)).collect();
        assert_eq!(list, [("A", 12), ("A.1", 1)]);
    }

    #[test]
    fn refuses_what_is_outdated_or_too_much() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("saves.redb")).unwrap();
        let put = |key, base| store.put(base, save(key), b"x", LIMITS).unwrap();
        assert_eq!(put("A", 1), Put::Outdated(None));
        assert!(matches!(put("A", 0), Put::Done(_)));
        assert!(matches!(put("A", 0), Put::Outdated(Some(s)) if s.revision == 1));
        assert!(matches!(put("B", 0), Put::Done(_)));
        assert_eq!(put("C", 0), Put::Full);
        // Those already there go on.
        assert!(matches!(put("A", 1), Put::Done(_)));
        assert_eq!(store.history("A").unwrap().len(), 2);
    }

    #[test]
    fn restores_and_deletes() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("saves.redb")).unwrap();
        for revision in 0..3 {
            let nameless = Save {
                title: String::new(),
                ..save("A")
            };
            let save = if revision == 0 { save("A") } else { nameless };
            store
                .put(revision, save, &[revision as u8], LIMITS)
                .unwrap();
        }
        assert_eq!(store.restore("A", 9, 50).unwrap(), None);
        let restored = store.restore("A", 1, 50).unwrap().unwrap();
        assert_eq!((restored.revision, restored.modified), (4, 50));
        assert_eq!(restored.title, "Game");
        assert_eq!(store.get("A", 4).unwrap(), Some(vec![0]));
        store.put(4, save("A"), b"x", LIMITS).unwrap();
        assert_eq!(store.history("A").unwrap().len(), 3);

        assert!(store.delete("A").unwrap() && !store.delete("A").unwrap());
        assert!(store.all().unwrap().is_empty());
        assert_eq!(store.get("A", 5).unwrap(), None);
    }
}
