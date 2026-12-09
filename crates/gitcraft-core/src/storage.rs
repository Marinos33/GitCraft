//! Linux storage primitives: directory-anchored I/O, physical lock identity and Undo ownership.

use rustix::fs::{self as at, AtFlags, Mode, OFlags};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub(crate) struct Identity {
    pub device: u64,
    pub inode: u64,
}

impl Identity {
    pub fn of(file: &File) -> io::Result<Self> {
        let metadata = file.metadata()?;
        Ok(Self { device: metadata.dev(), inode: metadata.ino() })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Directory {
    file: Arc<File>,
    pub path: PathBuf,
    pub id: Identity,
}

impl Directory {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::from(at::open(path, OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty())?);
        Self::from_file(file, path.to_owned())
    }

    fn from_file(file: File, path: PathBuf) -> io::Result<Self> {
        let id = Identity::of(&file)?;
        Ok(Self { file: Arc::new(file), path, id })
    }

    pub fn create(path: &Path) -> io::Result<Self> {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(path)?;
        let directory = Self::open(path)?;
        directory.check_uid(rustix::process::geteuid().as_raw())?;
        Ok(directory)
    }

    pub fn optional(path: &Path) -> io::Result<Option<Self>> {
        match path.symlink_metadata() {
            Ok(_) => Self::open(path).map(Some), // A dangling root alias is an error, not absence.
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn check_owner(&self, owner: u32) -> io::Result<()> {
        check_owner(&self.file, &self.path, owner)
    }

    pub fn check_uid(&self, owner: u32) -> io::Result<()> {
        if self.file.metadata()?.uid() != owner {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied,
                tr!("core-system-storage-directory-not-owned", path = self.path.display())));
        }
        Ok(())
    }

    /// Make entries published in this directory durable.
    pub fn sync(&self) -> io::Result<()> { self.file.sync_all() }

    pub fn verify_path(&self) -> io::Result<()> {
        if Self::open(&self.path).map(|now| now.id).ok() != Some(self.id) {
            return Err(io::Error::other(tr!("core-system-storage-directory-changed", path = self.path.display())));
        }
        Ok(())
    }

    pub fn exists(&self, name: &str) -> io::Result<bool> {
        component(name)?;
        match at::statat(self.file.as_ref(), name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(_) => Ok(true),
            Err(rustix::io::Errno::NOENT) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    pub fn child(&self, name: &str, create: bool) -> io::Result<Self> {
        component(name)?;
        if create {
            match at::mkdirat(self.file.as_ref(), name, Mode::from_raw_mode(0o700)) {
                Ok(()) | Err(rustix::io::Errno::EXIST) => {},
                Err(error) => return Err(error.into()),
            }
        }
        let file = File::from(at::openat(self.file.as_ref(), name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty())?);
        Self::from_file(file, self.path.join(name))
    }

    pub fn owned_child(&self, name: &str, create: bool) -> io::Result<Self> {
        let directory = self.child(name, create)?;
        directory.check_uid(rustix::process::geteuid().as_raw())?;
        Ok(directory)
    }

    pub fn names(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in at::Dir::read_from(self.file.as_ref())? {
            let entry = entry?;
            if let Ok(name) = entry.file_name().to_str() {
                if name != "." && name != ".." { names.push(name.to_owned()); }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn open_file(&self, name: &str, write: bool, create: bool) -> io::Result<File> {
        component(name)?;
        let access = if write { OFlags::RDWR } else { OFlags::RDONLY };
        let flags = access | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOFOLLOW
            | if create { OFlags::CREATE } else { OFlags::empty() };
        let file = File::from(at::openat(self.file.as_ref(), name, flags, Mode::from_raw_mode(0o600))?);
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput,
                tr!("core-system-storage-entry-not-file", path = self.path.join(name).display())));
        }
        Ok(file)
    }

    /// Locks may be aliases of existing lock files. Follow them only when opening an
    /// existing entry, never to create a missing symlink target outside this directory.
    pub fn lock_file(&self, name: &str) -> io::Result<File> {
        component(name)?;
        let flags = OFlags::RDWR | OFlags::CLOEXEC | OFlags::NONBLOCK;
        let opened = match at::openat(self.file.as_ref(), name, flags, Mode::empty()) {
            Ok(file) => file,
            Err(rustix::io::Errno::NOENT) => {
                match at::openat(self.file.as_ref(), name, flags | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW,
                    Mode::from_raw_mode(0o600)) {
                    Ok(file) => file,
                    // Another process may have created the lock after our first open. Reopen
                    // without CREATE; a genuinely dangling symlink still fails safely.
                    Err(rustix::io::Errno::EXIST) => at::openat(self.file.as_ref(), name, flags, Mode::empty())?,
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        };
        let file = File::from(opened);
        let metadata = file.metadata()?;
        if !metadata.is_file() { return Err(io::Error::from(io::ErrorKind::InvalidInput)); }
        if metadata.uid() != rustix::process::geteuid().as_raw() {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied,
                tr!("core-system-storage-lock-not-owned", path = self.path.join(name).display())));
        }
        Ok(file)
    }

    pub fn read(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        if !self.exists(name)? { return Ok(None); }
        let mut bytes = Vec::new();
        self.open_file(name, false, false)?.read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    /// Removes an entry relative to this held directory; an absent entry is not an error.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        component(name)?;
        match at::unlinkat(self.file.as_ref(), name, AtFlags::empty()) {
            Ok(()) | Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn source_file(&self, name: &str, owner: u32) -> io::Result<File> {
        let file = self.open_file(name, false, false)?;
        check_owner(&file, &self.path.join(name), owner)?;
        Ok(file)
    }

    pub fn write(&self, name: &str, bytes: &[u8], replace: bool) -> io::Result<()> {
        self.copy(name, &mut io::Cursor::new(bytes), replace)
    }

    pub fn copy(&self, name: &str, input: &mut impl Read, replace: bool) -> io::Result<()> {
        component(name)?;
        let mut pending = Pending::new(self)?;
        io::copy(input, &mut pending.file)?;
        pending.file.sync_all()?;
        if replace {
            at::renameat(self.file.as_ref(), &pending.name, self.file.as_ref(), name)?;
        } else {
            match at::renameat_with(self.file.as_ref(), &pending.name, self.file.as_ref(), name, at::RenameFlags::NOREPLACE) {
                Ok(()) => {},
                Err(rustix::io::Errno::EXIST) => return Ok(()),
                Err(rustix::io::Errno::NOSYS | rustix::io::Errno::INVAL | rustix::io::Errno::OPNOTSUPP) => {
                    match at::linkat(self.file.as_ref(), &pending.name, self.file.as_ref(), name, AtFlags::empty()) {
                        Ok(()) => {},
                        Err(rustix::io::Errno::EXIST) => return Ok(()),
                        Err(error) => return Err(error.into()),
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
        self.file.sync_all()
    }
}

fn component(name: &str) -> io::Result<()> {
    if name.is_empty() || matches!(name, "." | "..") || name.contains(['/', '\0']) {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    Ok(())
}

fn check_owner(file: &File, path: &Path, owner: u32) -> io::Result<()> {
    let metadata = file.metadata()?;
    if metadata.uid() != owner || metadata.mode() & 0o022 != 0 {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied,
            tr!("core-system-storage-entry-not-owned", path = path.display())));
    }
    Ok(())
}

struct Pending {
    directory: Directory,
    name: String,
    file: File,
}

impl Pending {
    fn new(directory: &Directory) -> io::Result<Self> {
        loop {
            let name = format!(".gitcraft-pending-{}", random_id()?);
            match at::openat(directory.file.as_ref(), &name,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC, Mode::from_raw_mode(0o600)) {
                Ok(file) => return Ok(Self { directory: directory.clone(), name, file: File::from(file) }),
                Err(rustix::io::Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        let _ = at::unlinkat(self.directory.file.as_ref(), &self.name, AtFlags::empty());
    }
}

/// All locks are opened before acquisition, deduplicated by physical identity and ordered.
/// No path alias can cause this process to acquire the same lock twice.
pub(crate) fn lock_all(files: Vec<File>) -> io::Result<Vec<File>> {
    let mut unique = BTreeMap::new();
    for file in files { unique.entry(Identity::of(&file)?).or_insert(file); }
    let files: Vec<_> = unique.into_values().collect();
    for file in &files { file.lock()?; }
    Ok(files)
}

fn random_id() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    let mut filled = 0;
    while filled < bytes.len() {
        match rustix::rand::getrandom(&mut bytes[filled..], rustix::rand::GetRandomFlags::empty()) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
            Ok(count) => filled += count,
            Err(rustix::io::Errno::INTR) => {},
            Err(error) => return Err(error.into()),
        }
    }
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Owner {
    version: u32,
    directory: Identity,
    token: String,
}

impl Owner {
    fn read(directory: &Directory) -> io::Result<Option<Self>> {
        if !directory.exists(".store-id")? { return Ok(None); }
        let file = directory.source_file(".store-id", rustix::process::geteuid().as_raw())?;
        let mut bytes = Vec::new();
        file.take(4097).read_to_end(&mut bytes)?;
        if bytes.len() > 4096 { return Err(invalid_record(&directory.path.join(".store-id"))); }
        let owner: Self = serde_json::from_slice(&bytes).map_err(|_| invalid_record(&directory.path.join(".store-id")))?;
        if owner.version != 1 || owner.token.len() != 32 || !owner.token.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid_record(&directory.path.join(".store-id")));
        }
        Ok(Some(owner))
    }
}

pub(crate) fn invalid_record(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, tr!("core-system-storage-record-invalid", path = path.display()))
}

#[derive(Clone)]
pub(crate) struct UndoDirectory {
    pub directory: Directory,
    pub token: String,
}

impl UndoDirectory {
    pub fn open(path: &Path) -> io::Result<Self> {
        let directory = Directory::create(path)?;
        // Completed, read-only stores remain readable without acquiring a writable lock.
        if let Some(owner) = Owner::read(&directory)? {
            if owner.directory == directory.id {
                directory.verify_path()?;
                return Ok(Self { directory, token: owner.token });
            }
        }
        let _lock = lock_all(vec![directory.lock_file(".store-id.lock")?])?;
        let owner = match Owner::read(&directory)? {
            Some(owner) if owner.directory == directory.id => owner,
            _ => {
                // A copied/restored directory must not share the original store's namespace.
                let owner = Owner { version: 1, directory: directory.id, token: random_id()? };
                directory.write(".store-id", &serde_json::to_vec(&owner).map_err(io::Error::other)?, true)?;
                owner
            }
        };
        directory.verify_path()?;
        Ok(Self { directory, token: owner.token })
    }

    pub fn lock(&self) -> io::Result<Vec<File>> {
        let lock = lock_all(vec![self.directory.lock_file(".store-id.lock")?])?;
        self.directory.verify_path()?;
        let owner = Owner::read(&self.directory)?.ok_or_else(|| invalid_record(&self.directory.path.join(".store-id")))?;
        if owner.directory != self.directory.id || owner.token != self.token {
            return Err(invalid_record(&self.directory.path.join(".store-id")));
        }
        Ok(lock)
    }
}
