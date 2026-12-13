//! Version 1 key envelope. Only wrapped keys, salts and nonces go on disk.
//! The database subkey is domain-separated from any future sync keys.
use crate::store::Result;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305,
};
use hkdf::Hkdf;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

pub(crate) const KEYS: &str = "kopler.keys.json";
pub(crate) const PENDING: &str = ".kopler.keys.pending";
pub(crate) const DB: &str = "kopler.sqlite3";
pub const LOCKED: &str = "KOPLER_LOCKED";
const INVALID: &str = "Kopler cannot read the encryption information. Restore kopler.sqlite3 and kopler.keys.json together from the same backup.";
const COPY_ERROR: &str =
    "Could not create and verify the database copy. Check free space and folder permissions.";
pub(crate) type Key = Zeroizing<[u8; 32]>;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wrapped {
    nonce: [u8; 24],
    ciphertext: Vec<u8>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Envelope {
    version: u8,
    #[serde(default)]
    pub remembered: bool,
    salt: [u8; 16],
    password: Wrapped,
    recovery: Wrapped,
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut value = [0; N];
    getrandom::fill(&mut value).map_err(|_| "Secure random data is unavailable.")?;
    Ok(value)
}

fn derive(password: &str, salt: &[u8; 16]) -> Result<Key> {
    let mut key = Key::default();
    let params = Params::new(65536, 3, 4, Some(32)).map_err(|_| INVALID)?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut *key)
        .map_err(|_| "Could not derive the encryption key.")?;
    Ok(key)
}

fn password_key(password: &str) -> Result<([u8; 16], Key)> {
    if password.trim().chars().count() < 12 || password.len() > 1024 {
        return Err("Use at least 12 characters and at most 1,024 bytes for your password.".into());
    }
    let salt = random()?;
    Ok((salt, derive(password, &salt)?))
}

impl Wrapped {
    fn seal(master: &Key, key: &Key, context: &[u8]) -> Result<Self> {
        let nonce = random()?;
        let ciphertext = XChaCha20Poly1305::new((&**key).into())
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: master.as_ref(),
                    aad: context,
                },
            )
            .map_err(|_| INVALID)?;
        Ok(Self { nonce, ciphertext })
    }
    fn open(&self, key: &Key, context: &[u8]) -> Result<Key> {
        let bytes = Zeroizing::new(
            XChaCha20Poly1305::new((&**key).into())
                .decrypt(
                    (&self.nonce).into(),
                    Payload {
                        msg: &self.ciphertext,
                        aad: context,
                    },
                )
                .map_err(|_| "Incorrect password or recovery code, or damaged key file.")?,
        );
        Ok(Zeroizing::new(
            bytes.as_slice().try_into().map_err(|_| INVALID)?,
        ))
    }
}
const PASSWORD_CONTEXT: &[u8] = b"kopler/password/v1";
const RECOVERY_CONTEXT: &[u8] = b"kopler/recovery/v1";

impl Envelope {
    pub fn create(password: &str, master: &Key) -> Result<(Self, String)> {
        let (salt, key) = password_key(password)?;
        let recovery = Zeroizing::new(random()?);
        let envelope = Self {
            version: 1,
            remembered: false,
            salt,
            password: Wrapped::seal(master, &key, PASSWORD_CONTEXT)?,
            recovery: Wrapped::seal(master, &recovery, RECOVERY_CONTEXT)?,
        };
        Ok((envelope, format!("K1-{}", B64.encode(recovery.as_slice()))))
    }
    pub fn read(directory: &Path) -> Result<Self> {
        Self::read_file(&directory.join(KEYS))
    }
    pub fn read_file(path: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take(4097).read_to_end(&mut bytes))
            .map_err(|_| INVALID)?;
        let envelope: Self = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
        if bytes.len() > 4096
            || envelope.version != 1
            || envelope.password.ciphertext.len() != 48
            || envelope.recovery.ciphertext.len() != 48
        {
            return Err(INVALID.into());
        }
        Ok(envelope)
    }
    pub fn save(&self, path: &Path, replace: bool) -> Result<()> {
        let dir = path.parent().ok_or(INVALID)?;
        let err = "Could not save Kopler’s encryption keys. Check folder permissions.";
        let mut temp = NamedTempFile::new_in(dir).map_err(|_| err)?;
        let bytes = serde_json::to_vec(self).map_err(|_| err)?;
        temp.write_all(&bytes)
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|_| err)?;
        if replace {
            temp.persist(path)
        } else {
            temp.persist_noclobber(path)
        }
        .map_err(|_| err)?;
        sync_directory(dir)?;
        Ok(())
    }
    pub fn unlock(&self, password: &str) -> Result<Key> {
        self.password
            .open(&derive(password, &self.salt)?, PASSWORD_CONTEXT)
    }
    pub fn recover(&self, code: &str) -> Result<Key> {
        let invalid = "Invalid recovery code.";
        let encoded = code.trim().strip_prefix("K1-").ok_or(invalid)?;
        let mut secret = Key::default();
        if B64
            .decode_slice(encoded, &mut *secret)
            .map_err(|_| invalid)?
            != 32
        {
            return Err(invalid.into());
        }
        self.recovery.open(&secret, RECOVERY_CONTEXT)
    }
    pub fn change_password(&mut self, master: &Key, new_password: &str) -> Result<()> {
        let (salt, key) = password_key(new_password)?;
        self.password = Wrapped::seal(master, &key, PASSWORD_CONTEXT)?;
        self.salt = salt;
        self.remembered = false;
        Ok(())
    }
    #[cfg(feature = "desktop")]
    pub fn credential(&self) -> keyring::Result<keyring::Entry> {
        keyring::Entry::new(
            "local.kopler.desktop",
            &format!("vault-{}", B64.encode(self.salt)),
        )
    }
    #[cfg(feature = "desktop")]
    pub fn remember(&mut self, dir: &Path, password: &str) -> Result<()> {
        let derived = derive(password, &self.salt)?;
        self.password.open(&derived, PASSWORD_CONTEXT)?;
        self.credential().and_then(|entry|entry.set_secret(derived.as_ref()))
            .map_err(|_| "The system credential store is unavailable. Try unlocking without remembering this device.")?;
        self.remembered = true;
        if let Err(error) = self.save(&dir.join(KEYS), true) {
            let _ = self
                .credential()
                .and_then(|entry| entry.delete_credential());
            return Err(error);
        }
        Ok(())
    }

    #[cfg(feature = "desktop")]
    pub fn forget(&mut self, dir: &Path) -> Result<()> {
        if self.remembered {
            let _ = self
                .credential()
                .and_then(|entry| entry.delete_credential());
            if Self::read(dir)? != *self {
                return Err("The key file has changed.".into());
            }
            self.remembered = false;
            self.save(&dir.join(KEYS), true)?;
        }
        Ok(())
    }
    #[cfg(feature = "desktop")]
    pub fn remembered_key(&self) -> Option<Key> {
        if !self.remembered {
            return None;
        }
        let secret = Zeroizing::new(self.credential().ok()?.get_secret().ok()?);
        let key = Zeroizing::new(secret.as_slice().try_into().ok()?);
        self.password.open(&key, PASSWORD_CONTEXT).ok()
    }
}

pub(crate) fn new_master() -> Result<Key> {
    Ok(Zeroizing::new(random()?))
}

pub(crate) fn sync_directory(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    fs::File::open(dir)
        .and_then(|f| f.sync_all())
        .map_err(|_| "Could not persist the data folder.")?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

pub(crate) fn plaintext(path: &Path) -> Result<bool> {
    let mut header = [0; 16];
    fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|_| INVALID)?;
    Ok(&header == b"SQLite format 3\0")
}

// A crash can leave a staged key file on either side of the atomic database swap.
pub(crate) fn is_locked(dir: &Path) -> Result<bool> {
    let db = dir.join(DB);
    let keys = dir.join(KEYS);
    let pending = dir.join(PENDING);
    if pending.try_exists().map_err(|_| INVALID)? {
        if keys.try_exists().map_err(|_| INVALID)? {
            return Err(INVALID.into());
        }
        Envelope::read_file(&pending)?;
        if plaintext(&db)? {
            fs::remove_file(pending).map_err(|_| INVALID)?;
        } else {
            fs::rename(pending, &keys).map_err(|_| INVALID)?;
        }
        sync_directory(dir)?;
    }
    if keys.try_exists().map_err(|_| INVALID)? {
        if plaintext(&db)? {
            return Err(INVALID.into());
        }
        Envelope::read(dir)?;
        return Ok(true);
    }
    if db.try_exists().map_err(|_| INVALID)?
        && db.metadata().map_err(|_| INVALID)?.len() > 0
        && !plaintext(&db)?
    {
        return Err(INVALID.into());
    }
    Ok(false)
}

fn sql_key(master: &Key) -> Zeroizing<String> {
    use std::fmt::Write;
    let mut key = Key::default();
    Hkdf::<Sha256>::new(None, master.as_ref())
        .expand(b"kopler/sqlcipher/v1", &mut *key)
        .expect("fixed length");
    let mut literal = Zeroizing::new(String::with_capacity(67));
    literal.push_str("x'");
    for byte in key.iter() {
        write!(&mut *literal, "{byte:02x}").expect("writing to String");
    }
    literal.push('\'');
    literal
}

pub(crate) fn open_existing(path: &Path, master: &Key, readonly: bool) -> Result<Connection> {
    let flags = if readonly {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    };
    let conn = Connection::open_with_flags(path, flags).map_err(|_| INVALID)?;
    let raw = sql_key(master);
    // SAFETY: the live connection owns the handle, and SQLite copies this fixed-size
    // raw key during the call. Avoid interpolating secret bytes into SQL.
    let rc =
        unsafe { rusqlite::ffi::sqlite3_key(conn.handle(), raw.as_ptr().cast(), raw.len() as i32) };
    if rc != rusqlite::ffi::SQLITE_OK {
        return Err(INVALID.into());
    }
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| {
        row.get::<_, i64>(0)
    })
    .map_err(|_| INVALID)?;
    conn.pragma_update(None, "temp_store", "MEMORY")
        .map_err(|_| INVALID)?;
    Ok(conn)
}

pub(crate) fn encrypted_copy(conn: &Connection, path: &Path, master: &Key) -> Result<()> {
    let key = sql_key(master);
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|_| COPY_ERROR)?;
    conn.execute(
        "ATTACH DATABASE ?1 AS protected KEY ?2",
        rusqlite::params![path.to_str().ok_or(COPY_ERROR)?, key.as_str()],
    )
    .map_err(|_| COPY_ERROR)?;
    let result = (|| -> rusqlite::Result<()> {
        conn.query_row("SELECT sqlcipher_export('protected')", [], |_| Ok(()))?;
        conn.execute_batch(&format!("PRAGMA protected.user_version = {version}"))?;
        Ok(())
    })();
    let detached = conn.execute_batch("DETACH DATABASE protected");
    result.and(detached).map_err(|_| COPY_ERROR)?;
    if plaintext(path)? {
        return Err(COPY_ERROR.into());
    }
    let copy = open_existing(path, master, true)?;
    let check: String = copy
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|_| COPY_ERROR)?;
    let copied_version: i64 = copy
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|_| COPY_ERROR)?;
    if check != "ok" || copied_version != version {
        return Err(COPY_ERROR.into());
    }
    for table in ["items", "projects", "settings", "images"] {
        if table == "images" && version < 2 {
            continue;
        }
        let sql = format!("SELECT count(*) FROM {table}");
        let count = |db: &Connection| {
            db.query_row(&sql, [], |row| row.get::<_, i64>(0))
                .map_err(|_| COPY_ERROR)
        };
        if count(conn)? != count(&copy)? {
            return Err(COPY_ERROR.into());
        }
    }
    Ok(())
}
