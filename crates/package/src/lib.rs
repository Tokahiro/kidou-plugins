//! A plugin's package file, `.kidouplug`: a gzip'd tar of its manifest and its files. [`pack`]
//! writes it for `kidouplug pack` and for this repository's packer, and Kidō unpacks only what
//! [`fit`] and the caps here allow.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io;

use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use tar::{Builder, EntryType, Header};

/// The name of a plugin's manifest in its package.
pub const MANIFEST: &str = "plugin.toml";

/// The name of a plugin's component in its package.
pub const WASM: &str = "plugin.wasm";

/// The most bytes of a manifest Kidō reads.
pub const MAX_MANIFEST: u64 = 64 << 10;

/// The most bytes of a component Kidō reads.
pub const MAX_COMPONENT: u64 = 64 << 20;

/// The most files and folders a package holds.
pub const MAX_ENTRIES: usize = 256;

/// The most bytes a package's files hold together.
pub const MAX_UNPACKED: u64 = 2 * MAX_COMPONENT;

/// Whether a file or folder of a package may have the name `name`: `[A-Za-z0-9._-]` that starts
/// with no `.` and is no device name. Windows opens a device for such a name, with any extension.
pub fn fit(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default();
    let device = match stem.to_ascii_lowercase().as_bytes() {
        b"con" | b"prn" | b"aux" | b"nul" => true,
        [b'c', b'o', b'm', digit] | [b'l', b'p', b't', digit] => digit.is_ascii_digit(),
        _ => false,
    };
    !name.is_empty()
        && !name.starts_with('.')
        && (name.bytes()).all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        && !device
}

/// The package file of the manifest `manifest` and the plugin's other files `files`, each by its
/// path with `/` between its parts. It holds the manifest first and then the files, by name at
/// each level, each folder before what it holds. The same files give the same bytes. Refuses
/// what Kidō does not unpack: a name that does not [`fit`], two paths that Windows takes as one,
/// more than [`MAX_ENTRIES`] files and folders, and more than [`MAX_UNPACKED`] bytes.
pub fn pack(manifest: Vec<u8>, mut files: Vec<(String, Vec<u8>)>) -> Result<Vec<u8>, String> {
    files.sort_by(|(one, _), (other, _)| one.split('/').cmp(other.split('/')));
    let mut entries = vec![(MANIFEST.to_owned(), Some(manifest))];
    for (path, bytes) in files {
        if let Some(name) = path.split('/').find(|name| !fit(name)) {
            return Err(format!(
                "{path}: {name:?} is no name a package may hold: only [A-Za-z0-9._-], not \
                 starting with a dot, and no device name of Windows"
            ));
        }
        for (end, _) in path.match_indices('/') {
            let folder = &path[..end];
            if entries.iter().all(|(entry, _)| entry != folder) {
                entries.push((folder.to_owned(), None));
            }
        }
        entries.push((path, Some(bytes)));
    }
    let mut taken = BTreeSet::new();
    let twice = (entries.iter()).find(|(path, _)| !taken.insert(path.to_ascii_lowercase()));
    if let Some((path, _)) = twice {
        return Err(format!(
            "{path}: a second file or folder of this name on Windows"
        ));
    }
    let bytes = entries.iter().filter_map(|(_, bytes)| bytes.as_ref());
    let total: u64 = bytes.map(|bytes| bytes.len() as u64).sum();
    if entries.len() > MAX_ENTRIES || total > MAX_UNPACKED {
        return Err(format!(
            "a package holds at most {MAX_ENTRIES} files and folders, of at most {MAX_UNPACKED} \
             bytes together"
        ));
    }
    write(&entries).map_err(|why| why.to_string())
}

/// The gzip'd tar of `entries`, each a file with its bytes or a folder.
fn write(entries: &[(String, Option<Vec<u8>>)]) -> io::Result<Vec<u8>> {
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::best()));
    for (path, bytes) in entries {
        let mut header = Header::new_gnu();
        header.set_mtime(0);
        let (kind, mode, data) = (bytes.as_deref())
            .map_or((EntryType::Directory, 0o755, &[][..]), |bytes| {
                (EntryType::Regular, 0o644, bytes)
            });
        header.set_entry_type(kind);
        header.set_mode(mode);
        header.set_size(data.len() as u64);
        tar.append_data(&mut header, path, data)?;
    }
    tar.into_inner()?.finish()
}

/// The SHA-256 of `bytes` in lowercase hex, as Kidō's list names a package's.
pub fn sha256(bytes: &[u8]) -> String {
    (Sha256::digest(bytes).iter()).fold(String::with_capacity(64), |mut sum, byte| {
        let _ = write!(sum, "{byte:02x}");
        sum
    })
}
