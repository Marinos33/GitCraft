//! Application-owned files. Linux follows XDG; other platforms keep their existing layout.
//!
//! Migration copies only known preferences and state, never repositories or live agent events.
//! The old files remain available to earlier releases and for manual recovery.

use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug)]
struct Directories {
    config: PathBuf,
    state: PathBuf,
    data: PathBuf,
    #[cfg(target_os = "linux")]
    legacy: Option<PathBuf>,
    #[cfg(target_os = "linux")]
    runtime: Option<PathBuf>,
    #[cfg(target_os = "linux")]
    fallback_home: Option<PathBuf>,
}

fn directories() -> &'static Directories {
    static DIRS: OnceLock<Directories> = OnceLock::new();
    DIRS.get_or_init(|| {
        #[cfg(target_os = "linux")]
        {
            // home_dir also consults the password database when HOME is not available.
            let available_home = std::env::home_dir().filter(|path| path.is_absolute());
            let fallback = available_home.is_none();
            let home = available_home.unwrap_or_else(|| {
                temporary_dir().join(format!("gitcraft-{}", rustix::process::geteuid().as_raw()))
            });
            let mut directories = Directories::linux(&home, |name| std::env::var_os(name));
            if fallback && ["XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_DATA_HOME"].iter().any(|name| {
                std::env::var_os(name).map(PathBuf::from).is_none_or(|path| !path.is_absolute())
            }) { directories.fallback_home = Some(home); }
            directories
        }
        #[cfg(not(target_os = "linux"))]
        {
            let root = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("HOME"))
                .map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("GitCraft");
            Directories { config: root.clone(), state: root.clone(), data: root }
        }
    })
}

pub fn config_dir() -> PathBuf { directories().config.clone() }
pub fn state_dir() -> PathBuf { directories().state.clone() }
pub fn data_dir() -> PathBuf { directories().data.clone() }

#[cfg(target_os = "linux")]
fn temporary_dir() -> PathBuf {
    let temporary = std::env::temp_dir();
    if temporary.is_absolute() { temporary } else { PathBuf::from("/tmp") }
}

pub(crate) fn prepare_data_dir() -> std::io::Result<PathBuf> {
    let path = data_dir();
    #[cfg(target_os = "linux")]
    {
        directories().prepare_home()?;
        crate::storage::Directory::create(&path)?;
    }
    #[cfg(not(target_os = "linux"))]
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

#[cfg(target_os = "linux")]
pub(crate) fn prepare_state_dir() -> std::io::Result<()> {
    directories().prepare_home()?;
    crate::storage::Directory::create(&state_dir())?;
    Ok(())
}

/// Called before opening preferences or window state, including for a separate repository window.
pub fn migrate() -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    directories().migrate()?;
    Ok(())
}

/// A directory shared by the GUI and independently launched agent hooks.
pub fn runtime_dir() -> std::io::Result<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        static WARNED: OnceLock<()> = OnceLock::new();
        let uid = rustix::process::geteuid().as_raw();
        // Choose again on every call, exactly as a hook launched later does. Remembering a
        // fallback would keep this process on it after XDG_RUNTIME_DIR becomes usable while
        // new hooks already write there.
        let (mut root, mut fallback) = linux::runtime_root(directories().runtime.as_deref(), &temporary_dir(), uid);
        // A private XDG_RUNTIME_DIR whose gitcraft child is unusable (wrong owner or mode) should
        // not disable the agent channel while the private fallback works.
        if !fallback && linux::ensure_runtime(&root, uid).is_err() {
            (root, fallback) = linux::runtime_root(None, &temporary_dir(), uid);
        }
        if fallback {
            WARNED.get_or_init(|| eprintln!("GitCraft: XDG_RUNTIME_DIR is unavailable or not private; using {}.", root.display()));
        }
        // A temporary-directory cleaner may remove the directory while the app is running.
        linux::ensure_runtime(&root, uid)?;
        Ok(root)
    }
    #[cfg(not(target_os = "linux"))]
    Ok(data_dir())
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Directories;
    use std::ffi::OsString;
    use std::fs;
    use std::io;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    use std::path::{Path, PathBuf};

    impl Directories {
        pub(super) fn linux(home: &Path, env: impl Fn(&str) -> Option<OsString>) -> Self {
            let absolute = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
            let root = |name, fallback| absolute(name).unwrap_or_else(|| home.join(fallback)).join("gitcraft");
            Self {
                config: root("XDG_CONFIG_HOME", ".config"),
                state: root("XDG_STATE_HOME", ".local/state"),
                data: root("XDG_DATA_HOME", ".local/share"),
                // Only explicit absolute roots identify a user's old profile. A shared temporary
                // fallback or a working-directory-relative path is not an automatic import source.
                legacy: env("LOCALAPPDATA").or_else(|| env("HOME")).map(PathBuf::from)
                    .filter(|base| base.is_absolute()).map(|base| base.join("GitCraft")),
                runtime: absolute("XDG_RUNTIME_DIR"),
                fallback_home: None,
            }
        }

        pub(super) fn prepare_home(&self) -> io::Result<()> {
            if let Some(home) = &self.fallback_home { ensure_runtime(home, rustix::process::geteuid().as_raw())?; }
            Ok(())
        }

        pub(super) fn migrate(&self) -> io::Result<()> {
            self.migrate_owned(rustix::process::geteuid().as_raw())
        }

        fn migrate_owned(&self, owner: u32) -> io::Result<()> {
            self.prepare_home()?;
            crate::migration::migrate(&self.config, &self.state, self.legacy.as_deref(), owner)
        }

        #[cfg(test)]
        fn interrupt(&self, step: &str) -> io::Result<()> {
            crate::migration::migrate_with(&self.config, &self.state, self.legacy.as_deref(), rustix::process::geteuid().as_raw(), |at| {
                if at == step { Err(io::Error::from(io::ErrorKind::Interrupted)) } else { Ok(()) }
            })
        }
    }

    #[cfg(test)]
    fn private_directory(path: &Path) -> io::Result<()> {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(path)
    }

    fn is_private(path: &Path, uid: u32) -> bool {
        path.symlink_metadata().is_ok_and(|m| m.is_dir() && m.uid() == uid && m.mode() & 0o777 == 0o700)
    }

    pub(super) fn runtime_root(base: Option<&Path>, temporary: &Path, uid: u32) -> (PathBuf, bool) {
        match base.filter(|base| base.is_absolute() && is_private(base, uid)) {
            Some(base) => (base.join("gitcraft"), false),
            None => (if temporary.is_absolute() { temporary } else { Path::new("/tmp") }.join(format!("gitcraft-runtime-{uid}")), true),
        }
    }

    pub(super) fn ensure_runtime(path: &Path, uid: u32) -> io::Result<()> {
        match fs::DirBuilder::new().mode(0o700).create(path) {
            Ok(()) => {},
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {},
            Err(error) => return Err(error),
        }
        if !is_private(path, uid) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, tr!("core-system-runtime-directory-not-private", path = path.display())));
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::fs::File;
        use crate::storage::Directory;
        use std::os::unix::fs::PermissionsExt;

        impl Directories {
            fn legacy(&self) -> &Path { self.legacy.as_deref().expect("fixture has a legacy root") }
        }

        fn dirs(home: &Path) -> Directories { Directories::linux(home, |name| (name == "HOME").then(|| home.as_os_str().to_owned())) }
        fn put(path: &Path, body: &[u8]) {
            private_directory(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        }

        fn seed(source: &Path, profile: &str) {
            put(&source.join("settings.json"), serde_json::json!({"profile": profile}).to_string().as_bytes());
            put(&source.join("settings.json.bak"), b"{}");
            put(&source.join("window.json"), profile.as_bytes());
            put(&source.join("undo/gitcraft-undo-abc.json"), profile.as_bytes());
        }

        fn child(home: &Path) -> std::process::Command {
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command.args(["--exact", "paths::linux::tests::migration_child", "--nocapture"])
                .env("GITCRAFT_TEST_MIGRATION_ROOT", home).env_remove("GITCRAFT_TEST_MIGRATION_SOURCE")
                .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
            command
        }

        fn wait(mut child: std::process::Child) -> std::process::Output {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while child.try_wait().unwrap().is_none() {
                if std::time::Instant::now() >= deadline { let _ = child.kill(); break; }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            child.wait_with_output().unwrap()
        }

        #[test]
        fn interruptions_preserve_one_choice_across_config_and_state() {
            for checkpoint in ["first-journal", "selected", "settings.json", "config-complete", "window.json", "gitcraft-undo-abc.json"] {
                let home = tempfile::tempdir().unwrap();
                let d = dirs(home.path());
                seed(d.legacy(), "A");
                assert!(d.interrupt(checkpoint).is_err(), "checkpoint {checkpoint}");
                let mut other = dirs(home.path());
                let source_b = home.path().join("profile-b");
                seed(&source_b, "B");
                other.legacy = Some(source_b);
                assert!(other.migrate().is_err(), "another source cannot finish {checkpoint}");
                d.migrate().unwrap();
                assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["profile"], "A");
                assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");
                assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), b"A");
                // Once both endpoints are complete, an environment change must not reimport.
                other.migrate().unwrap();
                assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");
            }
        }

        #[test]
        fn completed_domains_can_be_reused_without_their_old_source_components() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            seed(d.legacy(), "A");
            put(&d.config.join("settings.json"), b"{\"existing\":true}");
            put(&d.config.join(".legacy-settings-migrated"), b"1\n");
            put(&d.config.join(".legacy-settings-selected"), b"1\n");
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["existing"], true);
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");

            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"profile\":\"A\"}");
            put(&d.legacy().join("undo"), b"unused, not a directory");
            put(&d.state.join(".legacy-state-migrated"), b"1\n");
            put(&d.state.join(".legacy-state-selected"), b"1\n");
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["profile"], "A");
        }

        #[test]
        fn empty_unused_undo_and_read_only_completed_config_do_not_block_resumption() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{}");
            private_directory(&d.legacy().join("undo")).unwrap();
            assert!(d.interrupt("config-complete").is_err());
            fs::remove_dir(d.legacy().join("undo")).unwrap();
            fs::set_permissions(&d.config, fs::Permissions::from_mode(0o500)).unwrap();
            let result = d.migrate();
            fs::set_permissions(&d.config, fs::Permissions::from_mode(0o700)).unwrap();
            result.unwrap();
            assert!(d.state.join(".legacy-state-migrated").exists());
        }

        #[test]
        fn destination_ownership_and_automatic_fallback_root_are_checked() {
            let home = tempfile::tempdir().unwrap();
            let mut d = dirs(home.path());
            let directory = Directory::create(&d.state).unwrap();
            assert_eq!(directory.check_uid(rustix::process::geteuid().as_raw().wrapping_add(1)).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            let fallback = home.path().join("fallback");
            private_directory(&fallback).unwrap();
            fs::set_permissions(&fallback, fs::Permissions::from_mode(0o777)).unwrap();
            d.fallback_home = Some(fallback.clone());
            assert!(d.migrate().is_err());
            assert!(!d.config.exists());
            fs::set_permissions(&fallback, fs::Permissions::from_mode(0o700)).unwrap();
            d.migrate().unwrap();
        }

        #[test]
        fn completed_config_is_not_reimported_while_state_resumes() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            seed(d.legacy(), "A");
            assert!(d.interrupt("config-complete").is_err());
            put(&d.config.join("settings.json"), b"{\"current\":true}");
            fs::remove_file(d.config.join("settings.json.bak")).unwrap();
            fs::remove_file(d.legacy().join("settings.json")).unwrap();
            fs::remove_file(d.legacy().join("settings.json.bak")).unwrap();
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["current"], true);
            assert!(!d.config.join("settings.json.bak").exists());
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");
        }

        #[test]
        fn an_incomplete_endpoint_is_reserved_against_other_pairs() {
            let home = tempfile::tempdir().unwrap();
            let first = dirs(home.path());
            seed(first.legacy(), "A");
            assert!(first.interrupt("settings.json").is_err());
            let mut second = dirs(home.path());
            second.state = home.path().join("other-state");
            second.legacy = Some(home.path().join("profile-b"));
            seed(second.legacy(), "B");
            assert!(second.migrate().is_err());
            assert!(!second.state.join("window.json").exists());
            first.migrate().unwrap();
            // A completed config can deliberately be shared with a fresh state destination.
            second.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&first.config.join("settings.json")).unwrap()["profile"], "A");
            assert_eq!(fs::read(second.state.join("window.json")).unwrap(), b"B");
        }

        #[test]
        fn held_source_descriptors_survive_alias_retargeting() {
            let home = tempfile::tempdir().unwrap();
            let mut d = dirs(home.path());
            let a = home.path().join("source-a");
            let b = home.path().join("source-b");
            seed(&a, "A"); seed(&b, "B");
            let alias = home.path().join("source-alias");
            std::os::unix::fs::symlink(&a, &alias).unwrap();
            d.legacy = Some(alias.clone());
            crate::migration::migrate_with(&d.config, &d.state, d.legacy.as_deref(), rustix::process::geteuid().as_raw(), |step| {
                if step == "source-opened" {
                    fs::remove_file(&alias).unwrap();
                    std::os::unix::fs::symlink(&b, &alias).unwrap();
                }
                Ok(())
            }).unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["profile"], "A");
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");
            assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), b"A");
        }

        #[test]
        fn a_missing_selected_backup_stays_pending_and_bad_pairs_do_not_become_defaults() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            seed(d.legacy(), "A");
            assert!(d.interrupt("settings.json").is_err());
            let backup = d.legacy().join("settings.json.bak");
            let held = d.legacy().join("saved-backup");
            fs::rename(&backup, &held).unwrap();
            assert!(d.migrate().is_err());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
            fs::rename(&held, &backup).unwrap();
            d.migrate().unwrap();
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"damaged primary");
            put(&d.legacy().join("settings.json.bak"), b"damaged backup");
            assert!(d.migrate().is_err());
            assert!(!d.config.join("settings.json").exists());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
        }

        #[test]
        fn destination_entries_win_and_dangling_source_entries_are_errors() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            seed(d.legacy(), "A");
            private_directory(&d.state).unwrap();
            let window = d.state.join("window.json");
            std::os::unix::fs::symlink("missing-window", &window).unwrap();
            put(&d.state.join("egui-window.json"), b"other");
            d.migrate().unwrap();
            assert_eq!(fs::read_link(window).unwrap(), Path::new("missing-window"));
            assert_eq!(fs::read(d.state.join("egui-window.json")).unwrap(), b"other");
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            private_directory(d.legacy()).unwrap();
            std::os::unix::fs::symlink("missing-settings", d.legacy().join("settings.json")).unwrap();
            assert!(d.migrate().is_err());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
        }

        #[test]
        fn aliased_lock_files_are_acquired_once_without_self_deadlock() {
            for symbolic in [false, true] {
                let home = tempfile::tempdir().unwrap();
                let d = dirs(home.path());
                seed(d.legacy(), "A");
                private_directory(&d.config).unwrap(); private_directory(&d.state).unwrap();
                let original = d.config.join(".migration.lock");
                put(&original, b"");
                for target in [d.config.join("settings.json.lock"), d.state.join(".migration.lock"), d.legacy().join("settings.json.lock")] {
                    if symbolic { std::os::unix::fs::symlink(&original, target).unwrap(); }
                    else { fs::hard_link(&original, target).unwrap(); }
                }
                let output = wait(child(home.path()).spawn().unwrap());
                assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
                assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"A");
            }
        }

        #[test]
        fn concurrent_sources_cannot_split_the_two_destinations() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            let a = home.path().join("source-a"); let b = home.path().join("source-b");
            seed(&a, "A"); seed(&b, "B");
            let one = child(home.path()).env("GITCRAFT_TEST_MIGRATION_SOURCE", &a).spawn().unwrap();
            let two = child(home.path()).env("GITCRAFT_TEST_MIGRATION_SOURCE", &b).spawn().unwrap();
            for output in [wait(one), wait(two)] { assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); }
            let profile = crate::settings_file::load(&d.config.join("settings.json")).unwrap()["profile"].as_str().unwrap().to_owned();
            assert!(matches!(profile.as_str(), "A" | "B"));
            assert_eq!(fs::read_to_string(d.state.join("window.json")).unwrap(), profile);
            assert_eq!(fs::read_to_string(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), profile);
        }

        #[test]
        fn runtime_temporary_fallback_is_absolute_for_every_working_directory() {
            for temporary in [Path::new(""), Path::new("tmp"), Path::new("../tmp")] {
                assert_eq!(runtime_root(None, temporary, 123).0, Path::new("/tmp/gitcraft-runtime-123"));
            }
            assert_eq!(runtime_root(None, Path::new("/private/tmp"), 123).0, Path::new("/private/tmp/gitcraft-runtime-123"));
        }

        #[test]
        fn xdg_defaults_empty_relative_and_custom_roots() {
            let home = Path::new("/home/example");
            for value in [None, Some(OsString::from("")), Some(OsString::from("relative/path"))] {
                let d = Directories::linux(home, |name| match name {
                    "HOME" => Some(home.as_os_str().to_owned()),
                    "LOCALAPPDATA" => None,
                    _ => value.clone(),
                });
                assert_eq!(d.config, home.join(".config/gitcraft"));
                assert_eq!(d.state, home.join(".local/state/gitcraft"));
                assert_eq!(d.data, home.join(".local/share/gitcraft"));
                assert_eq!(d.legacy(), home.join("GitCraft"));
                assert!(d.runtime.is_none());
            }
            let d = Directories::linux(home, |name| Some(OsString::from(format!("/custom/{name}"))));
            assert_eq!(d.config, Path::new("/custom/XDG_CONFIG_HOME/gitcraft"));
            assert_eq!(d.state, Path::new("/custom/XDG_STATE_HOME/gitcraft"));
            assert_eq!(d.data, Path::new("/custom/XDG_DATA_HOME/gitcraft"));
            assert_eq!(d.runtime.as_deref(), Some(Path::new("/custom/XDG_RUNTIME_DIR")));
            assert_eq!(d.legacy(), Path::new("/custom/LOCALAPPDATA/GitCraft"));
        }

        #[test]
        fn ambiguous_legacy_roots_are_not_automatically_imported() {
            let home = Path::new("/home/example");
            for value in [None, Some(OsString::from("")), Some(OsString::from("relative"))] {
                let d = Directories::linux(home, |name| (name == "HOME").then(|| value.clone()).flatten());
                assert!(d.legacy.is_none());
            }
            // An invalid LOCALAPPDATA was the old build's source; do not silently select HOME instead.
            let d = Directories::linux(home, |name| match name {
                "HOME" => Some(home.as_os_str().to_owned()),
                "LOCALAPPDATA" => Some("relative".into()),
                _ => None,
            });
            assert!(d.legacy.is_none());
        }

        #[test]
        fn foreign_owned_sources_are_refused_before_import() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            let file = d.legacy().join("settings.json");
            put(&file, b"{\"settings\":{}}");
            // Inject a different expected UID, without requiring chown privileges in the fixture.
            let other = rustix::process::geteuid().as_raw().wrapping_add(1);
            assert_eq!(d.migrate_owned(other).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            assert!(!d.config.join("settings.json").exists());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
            assert_eq!(Directory::open(d.legacy()).unwrap().source_file("settings.json", other).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            assert_eq!(fs::read(&file).unwrap(), b"{\"settings\":{}}");
        }

        #[test]
        fn sources_writable_by_other_users_are_refused_and_can_be_retried() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            let file = d.legacy().join("settings.json");
            put(&file, b"{\"settings\":{}}");
            fs::set_permissions(d.legacy(), fs::Permissions::from_mode(0o777)).unwrap();
            assert_eq!(d.migrate().unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            fs::set_permissions(d.legacy(), fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o662)).unwrap();
            assert_eq!(d.migrate().unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            assert!(!d.config.join("settings.json").exists());
            fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
            put(&d.legacy().join("undo/gitcraft-undo-abc.json"), b"history");
            fs::set_permissions(d.legacy().join("undo"), fs::Permissions::from_mode(0o770)).unwrap();
            assert_eq!(d.migrate().unwrap_err().kind(), io::ErrorKind::PermissionDenied);
            assert!(!d.state.join(".legacy-state-migrated").exists());
            fs::set_permissions(d.legacy().join("undo"), fs::Permissions::from_mode(0o700)).unwrap();
            d.migrate().unwrap();
            assert_eq!(fs::read(d.config.join("settings.json")).unwrap(), b"{\"settings\":{}}");
            assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), b"history");
        }

        #[test]
        fn migrates_preferences_and_state_without_touching_legacy_files_or_repositories() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            let settings = br#"{"settings":{"zoom":1.5},"profiles":[{"id":3}],"tabs":["/repo"],"drafts":{"/repo":"work"},"future":{"keep":true}}"#;
            for (name, body) in [
                ("settings.json", settings.as_slice()), ("settings.json.bak", b"{\"settings\":{}}"),
                ("window.json", b"window"), ("diagnostics.log", b"log"), ("diagnostics.previous.log", b"previous"),
                ("undo/gitcraft-undo-abc.json", b"undo"), ("sample-project/file", b"working copy"),
                ("agent-status/session.json", b"stale event"),
            ] { put(&d.legacy().join(name), body); }
            d.migrate().unwrap();
            assert_eq!(fs::read(d.config.join("settings.json")).unwrap(), settings);
            let loaded = crate::settings_file::load(&d.config.join("settings.json")).unwrap();
            assert_eq!(loaded["future"]["keep"], true);
            assert_eq!(loaded["drafts"]["/repo"], "work");
            for name in ["window.json", "diagnostics.log", "diagnostics.previous.log", "undo/gitcraft-undo-abc.json"] {
                assert_eq!(fs::read(d.state.join(name)).unwrap(), fs::read(d.legacy().join(name)).unwrap());
            }
            assert_eq!(fs::read(d.legacy().join("settings.json")).unwrap(), settings);
            assert_eq!(fs::read(d.legacy().join("sample-project/file")).unwrap(), b"working copy");
            assert!(!d.data.exists());
            assert!(!d.state.join("agent-status").exists());
            assert!(!d.legacy().join("settings.json.lock").exists());
            assert_eq!(fs::metadata(&d.config).unwrap().mode() & 0o777, 0o700);
            assert_eq!(fs::metadata(d.config.join("settings.json")).unwrap().mode() & 0o777, 0o600);
        }

        #[test]
        fn existing_xdg_files_and_a_backup_only_profile_take_precedence() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"settings\":{\"zoom\":1}}");
            put(&d.legacy().join("settings.json.bak"), b"{\"settings\":{\"zoom\":0.5}}");
            put(&d.config.join("settings.json.bak"), b"{\"settings\":{\"zoom\":2}}");
            put(&d.legacy().join("window.json"), b"legacy window");
            put(&d.state.join("window.json"), b"new window");
            put(&d.legacy().join("undo/gitcraft-undo-abc.json"), b"legacy undo");
            put(&d.state.join("undo/gitcraft-undo-abc.json"), b"new undo");
            d.migrate().unwrap();
            assert!(!d.config.join("settings.json").exists());
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 2);
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"new window");
            assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), b"new undo");
            // Deleting an imported history must not resurrect its legacy copy on the next launch.
            fs::remove_file(d.state.join("undo/gitcraft-undo-abc.json")).unwrap();
            d.migrate().unwrap();
            assert!(!d.state.join("undo/gitcraft-undo-abc.json").exists());
        }

        #[test]
        fn corrupt_primary_recovers_from_imported_backup_and_preserves_the_original() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"damaged");
            put(&d.legacy().join("settings.json.bak"), b"{\"settings\":{\"zoom\":1.5}}");
            d.migrate().unwrap();
            let loaded = crate::settings_file::load(&d.config.join("settings.json")).unwrap();
            assert_eq!(loaded["settings"]["zoom"], 1.5);
            assert!(loaded.get("recoveryWarning").is_some());
            assert_eq!(fs::read(d.legacy().join("settings.json")).unwrap(), b"damaged");
        }

        #[test]
        fn interrupted_settings_import_refuses_a_different_source() {
            let home = tempfile::tempdir().unwrap();
            let mut d = dirs(home.path());
            let original = d.legacy().to_path_buf();
            put(&original.join("settings.json"), b"damaged source A");
            let backup = original.join("settings.json.bak");
            put(&backup, b"{\"profile\":\"A backup\"}");
            assert!(d.interrupt("settings.json").is_err());
            let other = home.path().join("other/GitCraft");
            put(&other.join("settings.json"), b"{\"profile\":\"B\"}");
            put(&other.join("settings.json.bak"), b"{\"profile\":\"B backup\"}");
            d.legacy = Some(other);
            assert!(d.migrate().is_err(), "a partial pair must not take its backup from another profile");
            assert_eq!(fs::read(d.config.join("settings.json")).unwrap(), b"damaged source A");
            assert!(!d.config.join("settings.json.bak").exists());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
            d.legacy = Some(original);
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["profile"], "A backup");
        }

        #[test]
        fn interrupted_import_cannot_complete_without_its_source() {
            for unset in [true, false] {
                let home = tempfile::tempdir().unwrap();
                let mut d = dirs(home.path());
                let original = d.legacy().to_path_buf();
                put(&original.join("settings.json"), b"{}");
                put(&original.join("settings.json.bak"), b"{}");
                assert!(d.interrupt("settings.json").is_err());
                if unset { d.legacy = None; }
                else { fs::rename(&original, home.path().join("moved-source")).unwrap(); }
                assert!(d.migrate().is_err(), "an unavailable source must leave the import pending");
                assert!(!d.config.join(".legacy-settings-migrated").exists());
                assert!(!d.config.join("settings.json.bak").exists());
            }
        }

        #[test]
        fn interrupted_state_import_refuses_a_different_source() {
            let home = tempfile::tempdir().unwrap();
            let mut d = dirs(home.path());
            put(&d.legacy().join("window.json"), b"window A");
            put(&d.legacy().join("undo/gitcraft-undo-abc.json"), b"history A");
            assert!(d.interrupt("window.json").is_err());
            let other = home.path().join("other/GitCraft");
            put(&other.join("undo/gitcraft-undo-new.json"), b"history B");
            d.legacy = Some(other);
            assert!(d.migrate().is_err());
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"window A");
            assert!(!d.state.join("undo/gitcraft-undo-new.json").exists());
            assert!(!d.state.join(".legacy-state-migrated").exists());
        }

        #[test]
        fn interrupted_settings_pair_still_imports_its_recovery_backup() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"damaged");
            put(&d.legacy().join("settings.json.bak"), b"{\"settings\":{\"zoom\":1.5}}");
            assert!(d.interrupt("settings.json").is_err());
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 1.5);
        }

        #[test]
        fn a_completed_read_only_config_can_be_reused_with_a_fresh_state_directory() {
            let home = tempfile::tempdir().unwrap();
            let first = dirs(home.path());
            seed(first.legacy(), "A");
            first.migrate().unwrap();
            for name in [".migration.lock", "settings.json.lock"] {
                let lock = first.config.join(name);
                if lock.exists() { fs::set_permissions(&lock, fs::Permissions::from_mode(0o400)).unwrap(); }
            }
            fs::set_permissions(&first.config, fs::Permissions::from_mode(0o500)).unwrap();
            let mut fresh = dirs(home.path());
            fresh.state = home.path().join("fresh-state/gitcraft");
            let result = fresh.migrate();
            fs::set_permissions(&first.config, fs::Permissions::from_mode(0o700)).unwrap();
            result.unwrap();
            assert_eq!(fs::read(fresh.state.join("window.json")).unwrap(), b"A");
            assert!(fresh.state.join(".legacy-state-migrated").exists());
        }

        #[test]
        fn interrupted_import_rejects_a_replacement_directory_at_the_same_path() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"profile\":\"A\"}");
            put(&d.legacy().join("settings.json.bak"), b"{}");
            assert!(d.interrupt("settings.json").is_err());
            fs::rename(d.legacy(), home.path().join("original-source")).unwrap();
            put(&d.legacy().join("settings.json.bak"), b"{\"profile\":\"B backup\"}");
            assert!(d.migrate().is_err());
            assert!(!d.config.join("settings.json.bak").exists());
            assert!(!d.config.join(".legacy-settings-migrated").exists());
        }

        #[test]
        fn source_aliases_resume_and_unverified_selection_records_require_recovery() {
            let home = tempfile::tempdir().unwrap();
            let mut d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{}");
            put(&d.legacy().join("settings.json.bak"), b"{\"profile\":\"A\"}");
            assert!(d.interrupt("settings.json").is_err());
            let alias = home.path().join("source-alias");
            std::os::unix::fs::symlink(d.legacy(), &alias).unwrap();
            d.legacy = Some(alias);
            d.migrate().unwrap();
            assert_eq!(fs::read(d.config.join("settings.json.bak")).unwrap(), b"{\"profile\":\"A\"}");

            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json.bak"), b"{\"profile\":\"unverified\"}");
            put(&d.config.join("settings.json"), b"partial unknown source");
            put(&d.config.join(".legacy-settings-selected"), b"1\n");
            assert!(d.migrate().is_err());
            assert!(!d.config.join("settings.json.bak").exists());
        }

        #[test]
        fn a_symlink_to_the_legacy_config_does_not_lock_the_same_file_twice() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            private_directory(d.legacy()).unwrap();
            put(&d.legacy().join("settings.json.lock"), b"");
            fs::create_dir_all(d.config.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(d.legacy(), &d.config).unwrap();
            d.migrate().unwrap();
            assert!(d.config.join(".legacy-settings-migrated").exists());
        }

        #[test]
        fn missing_primary_and_old_window_name_are_recovered() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json.bak"), b"{\"settings\":{\"zoom\":1.5}}");
            put(&d.legacy().join("egui-window.json"), b"old native placement");
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 1.5);
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"old native placement");
            assert!(d.legacy().join("egui-window.json").exists());
        }

        #[test]
        fn failed_import_is_retryable_without_overwriting_completed_files() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"settings\":{}}");
            put(&d.legacy().join("window.json"), b"window");
            let bad = d.legacy().join("undo/gitcraft-undo-bad.json");
            private_directory(&bad).unwrap();
            assert!(d.migrate().is_err());
            assert!(!d.state.join(".legacy-state-migrated").exists());
            put(&d.config.join("settings.json"), b"{\"settings\":{\"zoom\":2}}");
            put(&d.state.join("window.json"), b"updated window");
            fs::remove_dir(&bad).unwrap();
            put(&bad, b"recovered history");
            d.migrate().unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 2);
            assert_eq!(fs::read(d.state.join("window.json")).unwrap(), b"updated window");
            assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-bad.json")).unwrap(), b"recovered history");
        }

        #[test]
        fn shared_config_and_state_root_does_not_deadlock_or_skip_state() {
            let home = tempfile::tempdir().unwrap();
            let base = home.path().join("combined");
            let d = Directories::linux(home.path(), |name| match name {
                "HOME" => Some(home.path().as_os_str().to_owned()),
                name if name.starts_with("XDG_") => Some(base.clone().into_os_string()),
                _ => None,
            });
            put(&d.legacy().join("settings.json"), b"{}");
            put(&d.legacy().join("window.json"), b"window");
            d.migrate().unwrap();
            assert!(d.config.join("settings.json").is_file());
            assert!(d.state.join("window.json").is_file());
        }

        #[test]
        fn fresh_profile_never_creates_the_legacy_directory() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            d.migrate().unwrap();
            assert!(d.config.is_dir());
            assert!(d.state.is_dir());
            assert!(!d.legacy().exists());
        }

        #[test]
        fn migration_does_not_relock_the_legacy_snapshot() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"settings\":{\"zoom\":1.5}}");
            put(&d.legacy().join("settings.json.lock"), b"");
            let reader = File::options().read(true).write(true).open(d.legacy().join("settings.json.lock")).unwrap();
            reader.lock().unwrap();
            let (sent, received) = std::sync::mpsc::channel();
            let worker = std::thread::spawn(move || sent.send(d.migrate()).unwrap());
            let result = received.recv_timeout(std::time::Duration::from_secs(3));
            // Release before asserting so a regression cannot leave a blocked thread behind.
            reader.unlock().unwrap();
            worker.join().unwrap();
            result.expect("closed-version migration must not relock the legacy lock file").unwrap();
            assert!(dirs(home.path()).config.join("settings.json").is_file());
        }

        #[test]
        fn migration_waits_for_destination_writers_before_selecting_the_source() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            let primary = d.legacy().join("settings.json");
            let backup = d.legacy().join("settings.json.bak");
            put(&primary, b"{\"settings\":{\"zoom\":1}}");
            let writer = Directory::create(&d.config).unwrap().lock_file("settings.json.lock").unwrap();
            writer.lock().unwrap();
            let (ready, started) = std::sync::mpsc::channel();
            let (sent, received) = std::sync::mpsc::channel();
            let worker = std::thread::spawn(move || {
                ready.send(()).unwrap();
                sent.send(d.migrate()).unwrap();
            });
            started.recv().unwrap();
            let early = received.recv_timeout(std::time::Duration::from_millis(150));
            put(&backup, b"{\"settings\":{\"zoom\":1}}");
            put(&primary, b"{\"settings\":{\"zoom\":2}}");
            writer.unlock().unwrap();
            worker.join().unwrap();
            assert!(matches!(early, Err(std::sync::mpsc::RecvTimeoutError::Timeout)));
            received.recv().unwrap().unwrap();
            let d = dirs(home.path());
            assert_eq!(fs::read(d.config.join("settings.json")).unwrap(), fs::read(primary).unwrap());
            assert_eq!(fs::read(d.config.join("settings.json.bak")).unwrap(), fs::read(backup).unwrap());
        }

        #[test]
        fn imports_a_read_only_legacy_profile_and_preserves_its_permissions() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"settings\":{\"zoom\":1.5}}");
            put(&d.legacy().join("settings.json.lock"), b"");
            fs::set_permissions(d.legacy().join("settings.json"), fs::Permissions::from_mode(0o400)).unwrap();
            fs::set_permissions(d.legacy().join("settings.json.lock"), fs::Permissions::from_mode(0o400)).unwrap();
            fs::set_permissions(d.legacy(), fs::Permissions::from_mode(0o500)).unwrap();
            let result = d.migrate();
            assert_eq!(fs::metadata(d.legacy()).unwrap().mode() & 0o777, 0o500);
            // Restore access so the fixture's owner can clean it up.
            fs::set_permissions(d.legacy(), fs::Permissions::from_mode(0o700)).unwrap();
            result.unwrap();
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 1.5);
            assert_eq!(fs::metadata(d.legacy().join("settings.json")).unwrap().mode() & 0o777, 0o400);
        }

        #[test]
        fn completed_migration_can_reopen_read_only_directories() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            d.migrate().unwrap();
            for root in [&d.config, &d.state] {
                fs::set_permissions(root.join(".migration.lock"), fs::Permissions::from_mode(0o400)).unwrap();
                fs::set_permissions(root, fs::Permissions::from_mode(0o500)).unwrap();
            }
            let result = d.migrate();
            for root in [&d.config, &d.state] { fs::set_permissions(root, fs::Permissions::from_mode(0o700)).unwrap(); }
            result.unwrap();
        }

        #[test]
        fn independent_processes_import_the_same_profile() {
            let home = tempfile::tempdir().unwrap();
            let d = dirs(home.path());
            put(&d.legacy().join("settings.json"), b"{\"settings\":{\"zoom\":1.5}}");
            put(&d.legacy().join("undo/gitcraft-undo-abc.json"), b"history");
            let children: Vec<_> = (0..3).map(|_| child(home.path()).spawn().unwrap()).collect();
            let outputs: Vec<_> = children.into_iter().map(wait).collect();
            for output in outputs { assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); }
            assert_eq!(crate::settings_file::load(&d.config.join("settings.json")).unwrap()["settings"]["zoom"], 1.5);
            assert_eq!(fs::read(d.state.join("undo/gitcraft-undo-abc.json")).unwrap(), b"history");
        }

        #[test]
        fn migration_child() {
            if let Some(home) = std::env::var_os("GITCRAFT_TEST_MIGRATION_ROOT") {
                let mut d = dirs(Path::new(&home));
                if let Some(source) = std::env::var_os("GITCRAFT_TEST_MIGRATION_SOURCE") { d.legacy = Some(source.into()); }
                d.migrate().unwrap();
            }
        }

        #[test]
        fn runtime_is_private_and_shared_with_independent_hooks() {
            let temporary = tempfile::tempdir().unwrap();
            let base = temporary.path().join("session");
            let uid = rustix::process::geteuid().as_raw();
            ensure_runtime(&base, uid).unwrap();
            let (root, fallback) = runtime_root(Some(&base), temporary.path(), uid);
            assert!(!fallback);
            assert_eq!(root, base.join("gitcraft"));
            ensure_runtime(&root, uid).unwrap();
            ensure_runtime(&root, uid).unwrap();
            assert!(is_private(&root, uid));
            assert_eq!(runtime_root(None, temporary.path(), uid), runtime_root(Some(Path::new("relative")), temporary.path(), uid));
            let (fallback, used) = runtime_root(None, temporary.path(), uid);
            assert!(used);
            ensure_runtime(&fallback, uid).unwrap();
            assert!(is_private(&fallback, uid));
            assert!(runtime_root(Some(&base), temporary.path(), uid.wrapping_add(1)).1);
        }

        #[test]
        fn runtime_rejects_symlinks_and_non_private_directories() {
            let temporary = tempfile::tempdir().unwrap();
            let uid = rustix::process::geteuid().as_raw();
            let public = temporary.path().join("public");
            fs::create_dir(&public).unwrap();
            fs::set_permissions(&public, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(ensure_runtime(&public, uid).is_err());
            assert!(runtime_root(Some(&public), temporary.path(), uid).1);
            let link = temporary.path().join("link");
            std::os::unix::fs::symlink(&public, &link).unwrap();
            assert!(ensure_runtime(&link, uid).is_err());
            assert!(runtime_root(Some(&link), temporary.path(), uid).1);
        }
    }
}
