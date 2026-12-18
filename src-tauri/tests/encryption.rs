use kopler_lib::{
    data_location, images,
    store::{Draft, ItemInput, Kind, Store, ThemePreference},
    vault::LOCKED,
};
use std::fs;
use tempfile::tempdir;
const PASSWORD: &str = "a good test password 🔐";
const NEW: &str = "a different strong password";
const BODY: &str = "PLAINTEXT-MARKER-7815269";
const FILE: &str = "kopler.sqlite3";
const KEYS: &str = "kopler.keys.json";

#[test]
fn a_busy_database_aborts_conversion_without_losing_the_original() {
    let original = tempdir().unwrap();
    let dir = original.path();
    let mut slot = Store::open(dir);
    slot.as_ref()
        .unwrap()
        .save_draft(&Draft {
            body: BODY.into(),
            ..Draft::default()
        })
        .unwrap();
    let reader = rusqlite::Connection::open(dir.join(FILE)).unwrap();
    reader
        .execute_batch("BEGIN; SELECT * FROM settings;")
        .unwrap();
    assert!(Store::enable_encryption(&mut slot, PASSWORD).is_err());
    assert!(!slot.as_ref().unwrap().encrypted());
    assert!(!dir.join(KEYS).exists());
    assert!(!dir.join(".kopler.keys.pending").exists());
    drop(reader);
    drop(slot);
    let mut slot = Store::open(dir);
    assert_eq!(slot.as_ref().unwrap().bootstrap().unwrap().draft.body, BODY);
    Store::enable_encryption(&mut slot, PASSWORD).unwrap();
    assert_eq!(slot.as_ref().unwrap().bootstrap().unwrap().draft.body, BODY);
}

#[test]
fn upgrade_existing_database_then_rotate_recover_and_relocate() {
    let original = tempdir().unwrap();
    let dir = original.path();
    let mut store = Store::open(dir).unwrap();
    let image = store
        .put_image(images::prepare(images::encode_rgba(1, 1, &[3, 4, 5, 255]).unwrap()).unwrap())
        .unwrap();
    let project = store.create_project("Confidential Δ").unwrap();
    let item = store
        .create_item(ItemInput {
            body: BODY.into(),
            kind: Kind::Task,
            project_id: Some(project.id.clone()),
            images: vec![image.clone()],
        })
        .unwrap();
    store.complete(&item.id, true).unwrap();
    store
        .save_draft(&Draft {
            body: "Draft before encryption".into(),
            kind: Kind::Note,
            project_id: Some(project.id),
            images: vec![image],
        })
        .unwrap();
    store.save_auto_update_check(false).unwrap();
    let mut preferences = store.preferences().unwrap();
    preferences.theme = ThemePreference::Dark;
    store.save_preferences(&preferences).unwrap();
    let before = serde_json::to_value(store.export().unwrap()).unwrap();
    let boot = serde_json::to_value(store.bootstrap().unwrap()).unwrap();
    let mut slot = Ok(store);
    assert!(Store::enable_encryption(&mut slot, "abc").is_err());
    assert!(!slot.as_ref().unwrap().encrypted());
    let code = Store::enable_encryption(&mut slot, PASSWORD).unwrap();
    let store = slot.unwrap();
    assert!(store.encrypted());
    assert_eq!(
        serde_json::to_value(store.export().unwrap()).unwrap(),
        before
    );
    assert_eq!(
        serde_json::to_value(store.bootstrap().unwrap()).unwrap(),
        boot
    );
    assert!(!store.auto_update_check().unwrap());
    store
        .save_draft(&Draft {
            body: BODY.into(),
            ..Draft::default()
        })
        .unwrap();
    for file in [FILE, KEYS, "kopler.sqlite3-wal"] {
        let bytes = fs::read(dir.join(file)).unwrap();
        assert!(!bytes.is_empty());
        for secret in [PASSWORD, BODY, &code, "SQLite format 3", "Confidential Δ"] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret.as_bytes()));
        }
    }
    drop(store);
    assert!(matches!(Store::open(dir),Err(e) if e==LOCKED));
    assert!(rusqlite::Connection::open(dir.join(FILE))
        .unwrap()
        .query_row("SELECT count(*) FROM items", [], |r| r.get::<_, i64>(0))
        .is_err());
    let ciphertext = fs::read(dir.join(FILE)).unwrap();
    assert!(Store::unlock(dir, "incorrect").is_err());
    let mut store = Store::unlock(dir, PASSWORD).unwrap();
    assert!(store.change_password("wrong", NEW).is_err());
    store.change_password(PASSWORD, NEW).unwrap();
    drop(store);
    assert_eq!(fs::read(dir.join(FILE)).unwrap(), ciphertext);
    assert!(Store::unlock(dir, PASSWORD).is_err());
    let mut store = Store::unlock(dir, NEW).unwrap();
    let rotated = store.renew_recovery(NEW).unwrap();
    drop(store);
    assert!(Store::reset_password(dir, &code, PASSWORD).is_err());
    let store = Store::reset_password(dir, &rotated, PASSWORD).unwrap();
    assert_eq!(store.bootstrap().unwrap().draft.body, BODY);
    let next = tempdir().unwrap();
    let config = tempdir().unwrap();
    let active_keys = fs::read(dir.join(KEYS)).unwrap();
    let mut changed: serde_json::Value = serde_json::from_slice(&active_keys).unwrap();
    changed["remembered"] = true.into();
    fs::write(dir.join(KEYS), serde_json::to_vec(&changed).unwrap()).unwrap();
    assert!(data_location::migrate(&store, config.path(), next.path()).is_err());
    assert!(!next.path().join(FILE).exists());
    assert!(!config.path().join(data_location::LOCATION_FILE).exists());
    fs::write(dir.join(KEYS), active_keys).unwrap();
    data_location::migrate(&store, config.path(), next.path()).unwrap();
    drop(store);
    for path in [dir, next.path()] {
        assert!(matches!(Store::open(path),Err(e) if e==LOCKED));
        let copy = Store::unlock(path, PASSWORD).unwrap();
        assert_eq!(
            serde_json::to_value(copy.export().unwrap()).unwrap(),
            before
        );
        assert_eq!(copy.bootstrap().unwrap().draft.body, BODY);
        assert!(!copy.auto_update_check().unwrap());
    }
}

#[test]
fn four_character_passwords_work_for_setup_change_and_recovery() {
    let original = tempdir().unwrap();
    let dir = original.path();
    let mut slot = Store::open(dir);
    assert!(Store::enable_encryption(&mut slot, " 123 ").is_err());
    let code = Store::enable_encryption(&mut slot, "1234").unwrap();
    drop(slot);
    let mut store = Store::unlock(dir, "1234").unwrap();
    assert!(store.change_password("1234", "ab🔑").is_err());
    store.change_password("1234", "abc🔑").unwrap();
    drop(store);
    drop(Store::unlock(dir, "abc🔑").unwrap());
    assert!(Store::reset_password(dir, &code, "123").is_err());
    drop(Store::reset_password(dir, &code, "5678").unwrap());
    assert!(Store::unlock(dir, "5678").is_ok());
}

#[test]
fn interrupted_conversion_and_missing_or_tampered_keys_never_create_a_replacement() {
    let original = tempdir().unwrap();
    let dir = original.path();
    let db = Store::open(dir).unwrap();
    db.save_draft(&Draft {
        body: BODY.into(),
        ..Draft::default()
    })
    .unwrap();
    drop(db);
    let pending = dir.join(".kopler.keys.pending");
    fs::write(&pending, b"unrelated file").unwrap();
    assert!(Store::open(dir).is_err());
    assert_eq!(fs::read(&pending).unwrap(), b"unrelated file");
    let other = tempdir().unwrap();
    let mut temporary = Store::open(other.path());
    Store::enable_encryption(&mut temporary, PASSWORD).unwrap();
    fs::copy(other.path().join(KEYS), &pending).unwrap();
    let mut slot = Store::open(dir);
    assert_eq!(slot.as_ref().unwrap().bootstrap().unwrap().draft.body, BODY);
    assert!(!pending.exists());
    Store::enable_encryption(&mut slot, PASSWORD).unwrap();
    drop(slot);
    fs::rename(dir.join(KEYS), &pending).unwrap();
    assert!(matches!(Store::open(dir),Err(e) if e==LOCKED));
    let bytes = fs::read(dir.join(FILE)).unwrap();
    let keys = fs::read(dir.join(KEYS)).unwrap();
    fs::remove_file(dir.join(KEYS)).unwrap();
    assert!(Store::open(dir).is_err());
    let mut metadata: serde_json::Value = serde_json::from_slice(&keys).unwrap();
    let byte = &mut metadata["password"]["ciphertext"][0];
    *byte = serde_json::json!(byte.as_u64().unwrap() ^ 1);
    fs::write(dir.join(KEYS), serde_json::to_vec(&metadata).unwrap()).unwrap();
    assert!(Store::unlock(dir, PASSWORD).is_err());
    assert_eq!(fs::read(dir.join(FILE)).unwrap(), bytes);
    fs::write(dir.join(KEYS), keys).unwrap();
    assert_eq!(
        Store::unlock(dir, PASSWORD)
            .unwrap()
            .bootstrap()
            .unwrap()
            .draft
            .body,
        BODY
    );
    fs::remove_file(dir.join(FILE)).unwrap();
    assert!(Store::open(dir).is_err());
    assert!(Store::unlock(dir, PASSWORD).is_err());
    assert!(!dir.join(FILE).exists());
}
