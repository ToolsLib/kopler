use crate::store::{Result, Store};
use crate::vault;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const LOCATION_FILE: &str = "data-location.json";
const DATABASE_FILES: [&str; 6] = [
    "kopler.sqlite3",
    "kopler.sqlite3-wal",
    "kopler.sqlite3-shm",
    "kopler.sqlite3-journal",
    vault::KEYS,
    vault::PENDING,
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    directory: PathBuf,
}

pub struct ResolvedLocation {
    pub directory: PathBuf,
    pub error: Option<String>,
}

pub fn resolve(default: &Path, override_path: Option<PathBuf>) -> ResolvedLocation {
    if let Some(directory) = override_path {
        return ResolvedLocation {
            directory,
            error: None,
        };
    }
    let mut location = ResolvedLocation {
        directory: default.to_path_buf(),
        error: None,
    };
    let bytes = match fs::read(default.join(LOCATION_FILE)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return location,
        Err(_) => {
            location.error = Some(
                "Could not read the saved data location. Your data has not been opened or changed."
                    .into(),
            );
            return location;
        }
    };
    match serde_json::from_slice::<Selection>(&bytes) {
        Ok(selection) if selection.directory.is_absolute() => {
            location.directory = selection.directory;
            let database_ready = fs::metadata(location.directory.join(DATABASE_FILES[0]))
                .map(|file| file.is_file() && file.len() > 0).unwrap_or(false);
            if !location.directory.is_dir() || !database_ready {
                location.error = Some(format!("Your data folder is unavailable: {}. Reconnect the drive or restore this folder, then reload Kopler. No other data location has been opened.", location.directory.display()));
            }
        }
        _ => location.error = Some("The saved data location is invalid. Check data-location.json in the default Kopler data folder. Your data has not been opened or changed.".into()),
    }
    location
}

// The caller holds the Store lock and has flushed pending frontend writes.
// Only the locator is replaced. The original database is retained as a backup.
pub fn migrate(store: &Store, default: &Path, destination: &Path) -> Result<()> {
    if !destination.is_absolute() {
        return Err("Choose an absolute folder path.".into());
    }
    let target = fs::canonicalize(destination).map_err(|_| "Choose an accessible local folder.")?;
    if !target.is_dir() {
        return Err("Choose a folder for your data.".into());
    }
    let source = fs::canonicalize(&store.directory)
        .map_err(|_| "The current data folder is unavailable.")?;
    if target == source {
        return Err("Kopler already saves data in this folder.".into());
    }
    for name in DATABASE_FILES {
        match fs::symlink_metadata(target.join(name)) {
            Ok(_) => return Err("This folder already contains Kopler data. Choose another folder; nothing was overwritten.".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
            Err(_) => return Err("Could not check the selected folder. Your current location is unchanged.".into()),
        }
    }
    fs::create_dir_all(default)
        .map_err(|_| "Could not access the default Kopler configuration folder.")?;
    let temporary = default.join(format!(".data-location-{}.tmp", uuid::Uuid::new_v4()));
    let database = target.join(DATABASE_FILES[0]);
    let mut created = false;
    let mut keys_created = false;
    let result = (|| -> Result<()> {
        let mut configuration = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|_| {
                "Could not save the new data location. Your current location is unchanged."
            })?;
        serde_json::to_writer_pretty(
            &mut configuration,
            &Selection {
                directory: destination.to_path_buf(),
            },
        )
        .map_err(|_| "Could not encode the new data location.")?;
        configuration
            .write_all(b"\n")
            .map_err(|_| "Could not write the new data location.")?;
        configuration
            .sync_all()
            .map_err(|_| "Could not persist the new data location.")?;
        drop(configuration);
        let reserved = fs::OpenOptions::new().write(true).create_new(true).open(&database)
            .map_err(|_| "Could not create data in that folder. Choose a writable folder without existing Kopler data.")?;
        created = true;
        drop(reserved);
        store.snapshot_to(&database)?;
        if store.encrypted() {
            let keys = store.checked_envelope()?;
            keys.save(&target.join(vault::KEYS), false)?;
            keys_created = true;
            if vault::Envelope::read(&target)? != keys {
                return Err("Could not verify the copied key file.".into());
            }
        }
        fs::OpenOptions::new()
            .write(true)
            .open(&database)
            .and_then(|file| file.sync_all())
            .map_err(|_| {
                "Could not persist the copied data. Your current location is unchanged."
            })?;
        #[cfg(unix)]
        fs::File::open(&target)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| {
                "Could not persist the copied data folder. Your current location is unchanged."
            })?;
        // Commit only after the complete SQLite snapshot has been verified.
        fs::rename(&temporary, default.join(LOCATION_FILE)).map_err(|_| {
            "Could not activate the new data location. Your current location is unchanged."
        })?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    if result.is_err() && created {
        if keys_created {
            let _ = fs::remove_file(target.join(vault::KEYS));
        }
        for name in &DATABASE_FILES[..4] {
            let _ = fs::remove_file(target.join(name));
        }
    }
    #[cfg(unix)]
    if result.is_ok() {
        // The locator is already committed; never remove its database after this point.
        let _ = fs::File::open(default).and_then(|directory| directory.sync_all());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        images,
        store::{Draft, ItemInput, Kind, ThemePreference},
    };

    #[test]
    fn snapshot_preserves_wal_notes_images_drafts_and_settings_without_changing_source() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let mut store = Store::open(source.path()).unwrap();
        let image = store
            .put_image(
                images::prepare(images::encode_rgba(1, 1, &[1, 2, 3, 255]).unwrap()).unwrap(),
            )
            .unwrap();
        let project = store.create_project("移動 é").unwrap();
        store
            .create_item(ItemInput {
                body: "# Keep **this**".into(),
                kind: Kind::Task,
                project_id: Some(project.id.clone()),
                images: vec![image.clone()],
            })
            .unwrap();
        store
            .save_draft(&Draft {
                body: "Unfinished draft".into(),
                kind: Kind::Note,
                project_id: Some(project.id),
                images: vec![image],
            })
            .unwrap();
        let mut preferences = store.preferences().unwrap();
        preferences.theme = ThemePreference::Time;
        store.save_preferences(&preferences).unwrap();
        store.save_auto_update_check(false).unwrap();
        let export = serde_json::to_value(store.export().unwrap()).unwrap();
        let bootstrap = serde_json::to_value(store.bootstrap().unwrap()).unwrap();
        assert!(
            fs::metadata(source.path().join("kopler.sqlite3-wal"))
                .unwrap()
                .len()
                > 0
        );
        migrate(&store, config.path(), target.path()).unwrap();
        let selection = resolve(config.path(), None);
        assert!(selection.error.is_none());
        assert_eq!(selection.directory, target.path());
        let copied = Store::open(&selection.directory).unwrap();
        assert_eq!(
            serde_json::to_value(copied.export().unwrap()).unwrap(),
            export
        );
        assert_eq!(
            serde_json::to_value(copied.bootstrap().unwrap()).unwrap(),
            bootstrap
        );
        assert!(!copied.auto_update_check().unwrap());
        assert_eq!(
            serde_json::to_value(store.export().unwrap()).unwrap(),
            export
        );
        assert!(source.path().join("kopler.sqlite3").is_file());
    }

    #[test]
    fn existing_database_or_sidecars_are_never_overwritten() {
        let source = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let store = Store::open(source.path()).unwrap();
        for name in DATABASE_FILES {
            let target = tempfile::tempdir().unwrap();
            let existing = target.path().join(name);
            fs::write(&existing, b"existing data").unwrap();
            assert!(migrate(&store, config.path(), target.path()).is_err());
            assert_eq!(fs::read(existing).unwrap(), b"existing data");
            assert!(!config.path().join(LOCATION_FILE).exists());
        }
    }

    #[test]
    fn failed_config_commit_removes_only_the_new_copy_and_keeps_the_source() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let store = Store::open(source.path()).unwrap();
        fs::create_dir(config.path().join(LOCATION_FILE)).unwrap();
        fs::write(target.path().join("unrelated.txt"), b"keep").unwrap();
        assert!(migrate(&store, config.path(), target.path()).is_err());
        assert!(!target.path().join("kopler.sqlite3").exists());
        assert_eq!(
            fs::read(target.path().join("unrelated.txt")).unwrap(),
            b"keep"
        );
        assert!(source.path().join("kopler.sqlite3").exists());
        assert!(store.bootstrap().is_ok());
    }

    #[test]
    fn unavailable_custom_data_fails_closed_and_environment_override_wins() {
        let config = tempfile::tempdir().unwrap();
        let missing = config.path().join("missing");
        fs::write(
            config.path().join(LOCATION_FILE),
            serde_json::to_vec(&Selection {
                directory: missing.clone(),
            })
            .unwrap(),
        )
        .unwrap();
        let selected = resolve(config.path(), None);
        assert_eq!(selected.directory, missing);
        assert!(selected.error.is_some());
        assert!(!missing.exists());
        fs::create_dir(&missing).unwrap();
        fs::write(missing.join(DATABASE_FILES[0]), b"").unwrap();
        assert!(resolve(config.path(), None).error.is_some());
        let isolated = config.path().join("isolated");
        let selected = resolve(config.path(), Some(isolated.clone()));
        assert_eq!(selected.directory, isolated);
        assert!(selected.error.is_none());
        fs::write(config.path().join(LOCATION_FILE), b"invalid JSON").unwrap();
        assert!(resolve(config.path(), None).error.is_some());
    }

    #[test]
    fn same_relative_or_missing_folder_is_rejected_and_selection_can_be_changed_again() {
        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let next = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let store = Store::open(source.path()).unwrap();
        assert!(migrate(&store, config.path(), source.path()).is_err());
        assert!(migrate(&store, config.path(), Path::new("relative-folder")).is_err());
        assert!(migrate(&store, config.path(), &source.path().join("missing")).is_err());
        migrate(&store, config.path(), target.path()).unwrap();
        let relocated = Store::open(target.path()).unwrap();
        migrate(&relocated, config.path(), next.path()).unwrap();
        assert_eq!(resolve(config.path(), None).directory, next.path());
        assert!(target.path().join("kopler.sqlite3").is_file());
    }
}
