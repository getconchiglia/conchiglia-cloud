//! The key-value store of a user: for each game, the last revisions of its save.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use anyhow::{Context as _, Result, anyhow};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};

use crate::accounts::Accounts;
use crate::protocol::to_hex;

/// How many changes are remembered: see [`Store::changes`].
const MAX_CHANGES: usize = 1000;

/// A revision of a save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub key: String,
    pub revision: u64,
    /// Unix seconds.
    pub modified: u64,
    /// Empty if this revision deletes the save. It has no data then.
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
    /// What the user calls it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

impl Save {
    pub fn is_deletion(&self) -> bool {
        self.hash.is_empty()
    }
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

pub struct Store {
    database: Database,
    changes: Mutex<Changes>,
}

/// What has changed lately. Each change has a mark, which stands for all the saves as
/// they were after it. They are not worth keeping when the server stops: devices then
/// only have to read a whole list again.
struct Changes(VecDeque<(String, String)>);

impl Changes {
    fn new() -> Result<Self> {
        Ok(Self(VecDeque::from([(new_mark()?, String::new())])))
    }

    fn mark(&self) -> &str {
        &self.0.back().expect("never empty").0
    }

    /// The save `key` has changed.
    fn add(&mut self, key: &str) -> Result<Marks> {
        let before = self.mark().to_owned();
        let mark = new_mark()?;
        self.0.push_back((mark.clone(), key.to_owned()));
        if self.0.len() > MAX_CHANGES {
            self.0.pop_front();
        }
        Ok(Marks { before, mark })
    }

    /// The saves that have changed after `mark`, or `None` if it is unknown.
    fn since(&self, mark: &str) -> Option<BTreeSet<&str>> {
        let at = self.0.iter().rposition(|(m, _)| m == mark)?;
        Some(self.0.range(at + 1..).map(|(_, key)| &**key).collect())
    }
}

fn new_mark() -> Result<String> {
    let mut random = [0; 8];
    getrandom::fill(&mut random).map_err(|e| anyhow!("no random numbers: {e}"))?;
    Ok(to_hex(&random))
}

/// The marks before and after a change.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Marks {
    pub before: String,
    pub mark: String,
}

/// The answer to what has changed since a mark.
#[derive(Debug, PartialEq)]
pub struct News {
    pub mark: String,
    /// These are all the saves, and any others are gone.
    pub all: bool,
    pub saves: Vec<Save>,
}

#[derive(Debug, PartialEq)]
pub enum Put {
    Done(Save, Marks),
    /// It is not based on the last revision, which is this.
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
        Ok(Self {
            database,
            changes: Mutex::new(Changes::new()?),
        })
    }

    /// To be held from before a change until it is recorded, so that no list has the
    /// one without the other.
    fn lock(&self) -> MutexGuard<'_, Changes> {
        self.changes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The last revision of each save, deletions included.
    pub fn list(&self) -> Result<Vec<Save>> {
        last_revisions(&self.database.begin_read()?.open_table(ABOUT)?)
    }

    /// The last revision of the saves that have changed since `mark`, or of all if it is
    /// unknown. Those that are not here any more have the revision 0.
    pub fn changes(&self, mark: &str) -> Result<News> {
        let changes = self.lock();
        let table = self.database.begin_read()?.open_table(ABOUT)?;
        let since = changes.since(mark);
        Ok(News {
            mark: changes.mark().to_owned(),
            all: since.is_none(),
            saves: match since {
                None => last_revisions(&table)?,
                Some(keys) => keys
                    .into_iter()
                    .map(|key| {
                        let gone = || Save {
                            key: key.to_owned(),
                            ..Default::default()
                        };
                        Ok(revisions(&table, key)?.pop().unwrap_or_else(gone))
                    })
                    .collect::<Result<_>>()?,
            },
        })
    }

    /// Every revision of every save, by key, the oldest first.
    pub fn all(&self) -> Result<Vec<Save>> {
        everything(&self.database.begin_read()?.open_table(ABOUT)?)
    }

    /// Every revision of a save, the oldest first.
    pub fn history(&self, key: &str) -> Result<Vec<Save>> {
        revisions(&self.database.begin_read()?.open_table(ABOUT)?, key)
    }

    /// The save as it was compressed. `None` if there is no such revision, or if it is a
    /// deletion.
    pub fn get(&self, key: &str, revision: u64) -> Result<Option<Vec<u8>>> {
        let table = self.database.begin_read()?.open_table(DATA)?;
        Ok(table.get((key, revision))?.map(|d| d.value().to_vec()))
    }

    /// Adds `save` after the revision `base`, provided that this is the last one, or 0
    /// if there is none or it is a deletion. The oldest ones beyond the limit are removed.
    /// The number of `save` is ignored. Without a title or a name, it keeps the ones of
    /// the revision before.
    pub fn put(&self, base: u64, save: Save, data: &[u8], limits: Limits) -> Result<Put> {
        self.add(base, save, Some(data), limits)
    }

    /// Adds a deletion after the revision `base`, provided that this is the last one.
    pub fn erase(&self, base: u64, save: Save, limits: Limits) -> Result<Put> {
        let save = Save {
            hash: String::new(),
            size: 0,
            ..save
        };
        self.add(base, save, None, limits)
    }

    fn add(&self, base: u64, save: Save, data: Option<&[u8]>, limits: Limits) -> Result<Put> {
        let key = &*save.key.clone();
        let mut changes = self.lock();
        // Only one at a time can write, so nothing changes in the meantime.
        let writing = self.database.begin_write()?;
        let save = {
            let mut about = writing.open_table(ABOUT)?;
            let mut saves = writing.open_table(DATA)?;
            let history = revisions(&about, key)?;
            let last = history.last();
            let is_here = last.is_some_and(|s| !s.is_deletion());
            let number = last.map_or(0, |s| s.revision);
            if base != number && (is_here || base != 0) || !is_here && data.is_none() {
                return Ok(Put::Outdated(last.cloned()));
            }
            if !is_here && data.is_some() {
                let here = last_revisions(&about)?;
                if here.iter().filter(|s| !s.is_deletion()).count() >= limits.games {
                    return Ok(Put::Full);
                }
            }
            let excess = (history.len() + 1).saturating_sub(limits.revisions);
            let excess = excess.min(history.len());
            for old in &history[..excess] {
                about.remove((key, old.revision))?;
                saves.remove((key, old.revision))?;
            }
            let mut save = save;
            save.revision = number + 1;
            if save.title.is_empty() {
                save.title = last.map_or(String::new(), |s| s.title.clone());
            }
            if save.name.is_empty() && data.is_some() {
                save.name = last.map_or(String::new(), |s| s.name.clone());
            }
            about.insert((key, save.revision), &*serde_json::to_vec(&save)?)?;
            if let Some(data) = data {
                saves.insert((key, save.revision), data)?;
            }
            save
        };
        writing.commit()?;
        let marks = changes.add(key)?;
        Ok(Put::Done(save, marks))
    }

    /// Changes what the user calls a save. `None` if it is not here.
    pub fn rename(&self, key: &str, name: &str) -> Result<Option<Marks>> {
        let mut changes = self.lock();
        let writing = self.database.begin_write()?;
        {
            let mut about = writing.open_table(ABOUT)?;
            let last = revisions(&about, key)?.pop();
            let Some(mut save) = last.filter(|s| !s.is_deletion()) else {
                return Ok(None);
            };
            save.name = name.to_owned();
            about.insert((key, save.revision), &*serde_json::to_vec(&save)?)?;
        }
        writing.commit()?;
        changes.add(key).map(Some)
    }

    /// Makes an old revision the last one again. `None` if it is not there.
    pub fn restore(&self, key: &str, revision: u64, now: u64) -> Result<Option<Save>> {
        let history = self.history(key)?;
        let old = history.iter().find(|s| s.revision == revision);
        let (Some(old), Some(data)) = (old, self.get(key, revision)?) else {
            return Ok(None);
        };
        let last = history.last().expect("one was found");
        let save = Save {
            // Or a device with changes of its own would win over it.
            modified: now,
            // It may have got another one since.
            name: if last.is_deletion() {
                old.name.clone()
            } else {
                last.name.clone()
            },
            ..old.clone()
        };
        // One more than usual: the next upload removes what is too much.
        let limits = Limits {
            games: usize::MAX,
            revisions: usize::MAX,
        };
        Ok(match self.put(last.revision, save, &data, limits)? {
            Put::Done(save, _) => Some(save),
            _ => None,
        })
    }

    /// Removes a save with all its revisions, as if it had never been here. Returns
    /// whether there was one.
    pub fn remove(&self, key: &str) -> Result<bool> {
        let mut changes = self.lock();
        let writing = self.database.begin_write()?;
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
        if found {
            changes.add(key)?;
        }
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

fn everything(table: &impl ReadableTable<(&'static str, u64), &'static [u8]>) -> Result<Vec<Save>> {
    table
        .iter()?
        .map(|entry| Ok(serde_json::from_slice(entry?.1.value())?))
        .collect()
}

fn last_revisions(
    table: &impl ReadableTable<(&'static str, u64), &'static [u8]>,
) -> Result<Vec<Save>> {
    let mut saves: Vec<Save> = Vec::new();
    for save in everything(table)? {
        match saves.last_mut().filter(|last| last.key == save.key) {
            Some(last) => *last = save,
            None => saves.push(save),
        }
    }
    Ok(saves)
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
            hash: "x".into(),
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
            assert!(matches!(put.unwrap(), Put::Done(s, _) if s.revision == revision));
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
        assert!(matches!(put("A", 0), Put::Done(..)));
        assert!(matches!(put("A", 0), Put::Outdated(Some(s)) if s.revision == 1));
        assert!(matches!(put("B", 0), Put::Done(..)));
        assert_eq!(put("C", 0), Put::Full);
        // Those already there go on.
        assert!(matches!(put("A", 1), Put::Done(..)));
        assert_eq!(store.history("A").unwrap().len(), 2);
    }

    #[test]
    fn restores_and_removes() {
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

        assert!(store.remove("A").unwrap() && !store.remove("A").unwrap());
        assert!(store.all().unwrap().is_empty());
        assert_eq!(store.get("A", 5).unwrap(), None);
    }

    #[test]
    fn deletions_can_be_undone() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("saves.redb")).unwrap();
        let put = |key, base| store.put(base, save(key), b"x", LIMITS).unwrap();
        let erase = |base| store.erase(base, save("A"), LIMITS).unwrap();
        assert_eq!(erase(0), Put::Outdated(None));
        put("A", 0);
        store.rename("A", "First").unwrap().unwrap();
        assert!(matches!(erase(2), Put::Outdated(Some(s)) if s.revision == 1));
        assert!(matches!(erase(1), Put::Done(s, _) if s.revision == 2 && s.name.is_empty()));
        // Twice is no use, and it has no name to change.
        assert!(matches!(erase(2), Put::Outdated(Some(s)) if s.is_deletion()));
        assert_eq!(store.rename("A", "x").unwrap(), None);
        assert_eq!(store.get("A", 2).unwrap(), None);
        assert_eq!(store.restore("A", 2, 9).unwrap(), None);
        assert_eq!(store.restore("A", 1, 9).unwrap().unwrap().name, "First");

        // It makes room for another, and the save may come back.
        erase(3);
        put("B", 0);
        put("C", 0);
        assert_eq!(put("A", 4), Put::Full);
        store.remove("B").unwrap();
        assert!(matches!(put("A", 0), Put::Done(s, _) if s.revision == 5));
    }

    #[test]
    fn tells_what_has_changed() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("saves.redb");
        let store = Store::open(&path).unwrap();
        let marks = |put| match put {
            Put::Done(_, marks) => marks,
            other => panic!("{other:?}"),
        };
        let put = |key, base| marks(store.put(base, save(key), b"x", LIMITS).unwrap());
        let start = store.changes("0").unwrap();
        assert!(start.all && start.saves.is_empty());
        let first = put("A", 0);
        assert_eq!(first.before, start.mark);
        let second = put("B", 0);
        assert_eq!(second.before, first.mark);
        let news = |mark: &str| {
            let news = store.changes(mark).unwrap();
            let saves = news.saves.into_iter().map(|s| (s.key, s.revision, s.name));
            (news.all, saves.collect::<Vec<_>>())
        };
        let entry = |key: &str, revision, name: &str| (key.into(), revision, name.into());
        assert_eq!(news(&second.mark), (false, vec![]));
        assert_eq!(news(&first.mark), (false, vec![entry("B", 1, "")]));
        // Each only once, as it is in the end.
        put("A", 1);
        store.rename("A", "Second run").unwrap();
        store.remove("B").unwrap();
        let both = vec![entry("A", 2, "Second run"), entry("B", 0, "")];
        assert_eq!(news(&second.mark), (false, both));
        let all = vec![entry("A", 2, "Second run")];
        assert_eq!(news("0"), (true, all.clone()));
        put("A", 2);
        assert_eq!(news("0").1, [entry("A", 3, "Second run")]);

        for _ in 0..MAX_CHANGES {
            store.rename("A", "x").unwrap();
        }
        assert!(news(&second.mark).0, "that is too long ago");
        let mark = store.changes("0").unwrap().mark;
        assert!(!news(&mark).0);
        drop(store);
        assert!(Store::open(&path).unwrap().changes(&mark).unwrap().all);
    }
}
