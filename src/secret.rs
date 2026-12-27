//! The secret of the user (13a, "The kept files"; D1103): 32 random bytes in
//! the cache folder of the user, outside of each repository. The tool signs
//! with it what it keeps in a git folder, so it knows its own files from the
//! ones that came with the folder of somebody else.

use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use hmac::{Hmac, KeyInit, Mac};
use ikarita_model::NAME;
use rustix::fs::OFlags;
use sha2::Sha256;

use crate::place::Place;
use crate::skill::home;
use crate::write::random_name;

/// The bytes of the secret, and of a code.
pub const LENGTH: usize = 32;

/// The file of the secret, in the folder of the tool.
const FILE: &str = "secret";

/// The cache folder of the user: `~/Library/Caches` on macOS, else
/// `XDG_CACHE_HOME` or `~/.cache`; none with no `HOME`.
#[must_use]
pub fn cache_folder(env: &[(OsString, OsString)], folder: &Path) -> Option<PathBuf> {
    let home = home(env, folder)?;
    if cfg!(target_os = "macos") {
        return Some(home.join("Library/Caches"));
    }
    let own = env.iter().rev().find(|(key, _)| key == "XDG_CACHE_HOME");
    let own = own.map(|(_, value)| PathBuf::from(value));
    let own = own.filter(|path| path.is_absolute());
    Some(own.unwrap_or_else(|| home.join(".cache")))
}

/// The secret of the user of this run. It is never shown.
#[derive(Clone)]
pub struct Secret([u8; LENGTH]);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret")
    }
}

impl Secret {
    /// The secret in the cache folder; the first run makes it. None when it
    /// cannot be read or written, or when the cache folder is below one of
    /// the `repositories`: their files can come from somebody else.
    #[must_use]
    pub fn in_cache(cache: &Path, repositories: &[&Path]) -> Option<Secret> {
        let folder = cache.join(NAME);
        let mut builder = DirBuilder::new();
        builder.recursive(true).mode(0o700).create(&folder).ok()?;
        let real = folder.canonicalize().ok()?;
        let inside = |root: &&Path| {
            root.canonicalize()
                .map_or(true, |root| real.starts_with(root))
        };
        if repositories.iter().any(inside) {
            return None;
        }
        let place = Place::open(&real, FILE).ok()?;
        let owner = fs::metadata(&real).ok()?.uid();
        match read(&place, owner) {
            Ok(Some(secret)) => return Some(secret),
            // Another user could read it, or it is not whole.
            Ok(None) => place.remove().ok()?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
        make(&place).ok()?;
        read(&place, owner).ok()?
    }

    /// A secret with these bytes, for a test.
    #[must_use]
    pub fn from_bytes(bytes: [u8; LENGTH]) -> Secret {
        Secret(bytes)
    }

    fn mac(&self, parts: &[&[u8]]) -> Option<Hmac<Sha256>> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).ok()?;
        for part in parts {
            // The length keeps two lists of parts apart.
            mac.update(&(part.len() as u64).to_le_bytes());
            mac.update(part);
        }
        Some(mac)
    }

    /// The code of the parts, which only this user can make.
    #[must_use]
    pub fn code(&self, parts: &[&[u8]]) -> Option<[u8; LENGTH]> {
        Some(self.mac(parts)?.finalize().into_bytes().into())
    }

    /// True when it is the code of the parts; the time of the answer does not
    /// depend on the code.
    #[must_use]
    pub fn is_code(&self, parts: &[&[u8]], code: &[u8]) -> bool {
        self.mac(parts)
            .is_some_and(|mac| mac.verify_slice(code).is_ok())
    }
}

/// The secret at the place; `None` for a file that is not one: another
/// length, another owner than the folder, or one that others can read.
fn read(place: &Place, owner: u32) -> io::Result<Option<Secret>> {
    let Some(file) = place.open_file(OFlags::RDONLY)? else {
        return Ok(None);
    };
    let meta = file.metadata()?;
    if meta.uid() != owner || meta.permissions().mode() & 0o077 != 0 {
        return Ok(None);
    }
    let bytes = place.read(LENGTH as u64)?.unwrap_or_default();
    Ok(bytes.try_into().ok().map(Secret))
}

/// Makes the file. When two runs make it at the same time, the first file
/// stays, and both read it.
fn make(place: &Place) -> io::Result<()> {
    let mut bytes = [0_u8; LENGTH];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    let name = random_name()?;
    let temporary = place.beside(&name)?;
    let made = temporary
        .create_new(&bytes, 0o600)
        .and_then(|file| file.sync_all())
        .and_then(|()| place.link_from(&name));
    let _ = temporary.remove();
    match made {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        made => made,
    }
}

#[cfg(test)]
mod tests;
