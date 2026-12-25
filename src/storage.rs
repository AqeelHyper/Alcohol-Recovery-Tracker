//! The save file: one JSON document in the operating system's app-data folder.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::recovery::Drink;
use crate::units::UnitSystem;

const FILE_NAME: &str = "recovery.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub start: NaiveDate,
    pub units: UnitSystem,
    pub drinks: Vec<Drink>,
}

impl SaveData {
    pub fn next_id(&self) -> u64 {
        self.drinks
            .iter()
            .map(|drink| drink.id)
            .max()
            .map_or(1, |id| id + 1)
    }
}

#[derive(Debug, PartialEq)]
pub enum Loaded {
    /// No save file yet.
    FirstRun,
    Ready(SaveData),
    /// The file was damaged and has been kept under this path.
    Damaged {
        backup: PathBuf,
    },
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(FILE_NAME),
        }
    }

    pub fn default_location() -> Option<Self> {
        let folders = directories::ProjectDirs::from("", "", "alcohol-recovery-tracker")?;
        Some(Self::in_folder(folders.data_dir()))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Fails only if the file exists but cannot be read or backed up. The
    /// caller must not save over it in that case.
    pub fn load(&self) -> io::Result<Loaded> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Loaded::FirstRun),
            Err(error) => return Err(error),
        };
        match serde_json::from_slice(&bytes) {
            Ok(data) => Ok(Loaded::Ready(data)),
            Err(_) => {
                let backup = self.unused_backup_path();
                fs::rename(&self.path, &backup)?;
                Ok(Loaded::Damaged { backup })
            }
        }
    }

    /// Writes a temporary file first, so a crash cannot leave half a save file.
    pub fn save(&self, data: &SaveData) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = self.path.with_extension("json.tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(data)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &self.path)
    }

    fn unused_backup_path(&self) -> PathBuf {
        (1..)
            .map(|n| self.path.with_extension(format!("damaged-{n}.json")))
            .find(|path| !path.exists())
            .expect("some backup number is unused")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SaveData {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        SaveData {
            start,
            units: UnitSystem::Us,
            drinks: vec![Drink {
                id: 4,
                at: start.and_hms_opt(21, 30, 0).unwrap(),
                grams: 20.0,
            }],
        }
    }

    #[test]
    fn first_run_has_no_file() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::in_folder(folder.path());
        assert_eq!(store.load().unwrap(), Loaded::FirstRun);
    }

    #[test]
    fn saves_and_loads_in_a_new_folder() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::in_folder(&folder.path().join("new/folder"));
        store.save(&sample()).unwrap();
        store.save(&sample()).unwrap();
        assert_eq!(store.load().unwrap(), Loaded::Ready(sample()));
        let files = fs::read_dir(store.path().parent().unwrap()).unwrap();
        assert_eq!(files.count(), 1, "temporary file left behind");
    }

    #[test]
    fn damaged_files_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::in_folder(folder.path());
        let mut backups = Vec::new();
        for text in ["{ not json", "{}"] {
            fs::write(store.path(), text).unwrap();
            let Loaded::Damaged { backup } = store.load().unwrap() else {
                panic!("{text} was accepted");
            };
            assert_eq!(fs::read_to_string(&backup).unwrap(), text);
            backups.push(backup);
        }
        assert_ne!(backups[0], backups[1]);
        assert_eq!(store.load().unwrap(), Loaded::FirstRun);
    }

    #[test]
    fn unreadable_file_is_an_error_not_a_first_run() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::in_folder(folder.path());
        fs::create_dir(store.path()).unwrap();
        assert!(store.load().is_err());
    }

    #[test]
    fn ids_are_not_reused() {
        let mut data = sample();
        assert_eq!(data.next_id(), 5);
        data.drinks.clear();
        assert_eq!(data.next_id(), 1);
    }
}
