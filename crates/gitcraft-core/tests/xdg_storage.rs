#![cfg(target_os = "linux")]

//! Exercise the production paths (including UndoStore, which uses repository-local files in
//! unit tests) across independent launches with an isolated HOME and XDG environment.

use gitcraft_core::{actions::{Action, Engine}, agent_status, paths, settings_file};
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

fn git(repo: &Path, args: &[&str]) -> String {
    let result = Command::new("git").current_dir(repo).args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_CONFIG").env_remove("GIT_CONFIG_COUNT").env_remove("GIT_CONFIG_PARAMETERS").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").env_remove("GIT_OBJECT_DIRECTORY").output().unwrap();
    assert!(result.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&result.stderr));
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn snapshot(directory: &Path) -> std::path::PathBuf {
    fs::read_dir(directory).unwrap().map(Result::unwrap).find(|entry| {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        name.starts_with("gitcraft-undo-") && name.ends_with(".json")
    }).expect("Undo snapshot").path()
}

fn command(root: &Path, phase: &str) -> Command {
    let state = if phase == "seed" { "old-state" } else { "state" };
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "storage_child", "--nocapture"])
        .env("GITCRAFT_TEST_STORAGE_ROOT", root)
        .env("GITCRAFT_TEST_STORAGE_PHASE", phase)
        .env("HOME", root.join("home"))
        .env_remove("LOCALAPPDATA")
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join(state))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env("TMPDIR", root.join("tmp"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_CONFIG").env_remove("GIT_CONFIG_COUNT").env_remove("GIT_CONFIG_PARAMETERS").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").env_remove("GIT_OBJECT_DIRECTORY");
    if phase == "rootless" { command.env_remove("HOME"); }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

fn wait(mut child: Child) -> Output {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() >= deadline { let _ = child.kill(); break; }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

fn launch(root: &Path, phase: &str) {
    let output = wait(command(root, phase).spawn().unwrap());
    assert!(output.status.success(), "{phase}: {}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
fn migrated_profile_retains_real_undo_and_is_shared_with_agent_hooks() {
    let fixture = profile();
    let root = fixture.path();
    launch(root, "seed");

    let legacy = root.join("home/GitCraft");
    fs::create_dir(&legacy).unwrap();
    fs::set_permissions(&legacy, fs::Permissions::from_mode(0o700)).unwrap();
    // Move a real production snapshot into the old location to model an upgrade.
    fs::rename(root.join("old-state/gitcraft/undo"), legacy.join("undo")).unwrap();
    fs::set_permissions(legacy.join("undo"), fs::Permissions::from_mode(0o700)).unwrap();
    let undo = snapshot(&legacy.join("undo"));
    let original_undo = fs::read(&undo).unwrap();
    let settings = json!({"settings": {"zoom": 1.5}, "drafts": {"/fixture": "keep this draft"}, "future": [1, 2, 3]});
    fs::write(legacy.join("settings.json"), serde_json::to_vec(&settings).unwrap()).unwrap();
    fs::write(legacy.join("settings.json.bak"), b"{\"settings\":{}}").unwrap();
    for file in ["settings.json", "settings.json.bak"] {
        fs::set_permissions(legacy.join(file), fs::Permissions::from_mode(0o600)).unwrap();
    }
    let original_settings = fs::read(legacy.join("settings.json")).unwrap();

    launch(root, "migrate");
    launch(root, "hook");
    launch(root, "reopen");
    assert_eq!(fs::read(legacy.join("settings.json")).unwrap(), original_settings);
    assert_eq!(fs::read(&undo).unwrap(), original_undo);
    assert!(root.join("runtime/gitcraft/agent-status/xdg-regression.json").is_file());
    assert!(!legacy.join("agent-status").exists());
    assert!(!legacy.join("sample-project").exists());
}

fn profile() -> tempfile::TempDir {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    fs::create_dir(root.join("home")).unwrap();
    fs::create_dir(root.join("tmp")).unwrap();
    fs::create_dir(root.join("runtime")).unwrap();
    fs::set_permissions(root.join("runtime"), fs::Permissions::from_mode(0o700)).unwrap();
    fixture
}

#[test]
fn migration_without_home_never_imports_shared_temporary_settings() {
    let fixture = profile();
    let legacy = fixture.path().join("tmp/GitCraft");
    fs::create_dir(&legacy).unwrap();
    fs::write(legacy.join("settings.json"), b"{\"settings\":{\"theme\":\"unexpected\"}}").unwrap();
    launch(fixture.path(), "rootless");
    assert!(!fixture.path().join("config/gitcraft/settings.json").exists());
    assert!(legacy.join("settings.json").is_file());
}

#[test]
fn xdg_undo_does_not_prune_legacy_or_other_profiles_pins() {
    let fixture = profile();
    let root = fixture.path();
    launch(root, "seed");
    let repo = root.join("repo");
    let seed_pin = git(&repo, &["for-each-ref", "--format=%(refname)", "refs/gitcraft/undo/"]);
    let seed_prefix = seed_pin.rsplit_once('/').unwrap().0;
    let snapshot = snapshot(&root.join("old-state/gitcraft/undo"));
    let snapshot = snapshot.file_name().unwrap();
    let key = snapshot.to_str().unwrap().strip_prefix("gitcraft-undo-").unwrap().strip_suffix(".json").unwrap();
    let legacy_oid = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Legacy-only recovery target"]);
    let profile_oid = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Other profile's recovery target"]);
    let legacy_pin = format!("refs/gitcraft/undo/{key}/{legacy_oid}");
    let profile_pin = format!("{seed_prefix}/{profile_oid}");
    git(&repo, &["update-ref", &legacy_pin, &legacy_oid]);
    git(&repo, &["update-ref", &profile_pin, &profile_oid]);
    launch(root, "other-profile");
    assert_eq!(git(&repo, &["rev-parse", &legacy_pin]), legacy_oid);
    assert_eq!(git(&repo, &["rev-parse", &profile_pin]), profile_oid);
    git(&repo, &["gc", "--prune=now"]);
    assert_eq!(git(&repo, &["cat-file", "-t", &legacy_oid]), "commit");
    assert_eq!(git(&repo, &["cat-file", "-t", &profile_oid]), "commit");
}

#[test]
fn explicit_legacy_pin_retirement_preserves_active_and_supported_owners() {
    let fixture = profile();
    let root = fixture.path();
    launch(root, "seed");
    let repo = root.join("repo");
    let active = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Active Undo target"]);
    let obsolete = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Retired legacy target"]);
    let supported = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Supported legacy target"]);
    git(&repo, &["-c", "tag.gpgsign=false", "tag", "retirement-target", &active]);
    // A real history save publishes the active profile's pins before legacy retirement.
    launch(root, "retirement-save");
    let snapshot = snapshot(&root.join("state/gitcraft/undo"));
    let snapshot = snapshot.file_name().unwrap();
    let key = snapshot.to_str().unwrap().strip_prefix("gitcraft-undo-").unwrap().strip_suffix(".json").unwrap();
    let prefix = format!("refs/gitcraft/undo/{key}/");
    for oid in [&active, &obsolete] { git(&repo, &["update-ref", &format!("{prefix}{oid}"), oid]); }
    let other_key = if key == "0000000000000000" { "1111111111111111" } else { "0000000000000000" };
    let supported_pin = format!("refs/gitcraft/undo/{other_key}/{supported}");
    git(&repo, &["update-ref", &supported_pin, &supported]);
    let inventory = git(&repo, &["for-each-ref", "--format=%(refname) %(objectname)", &prefix]);
    // These are the explicit, expected-object deletes documented in STORAGE.md. Other
    // owners' namespaces are neither selected nor automatically retired by GitCraft.
    for line in inventory.lines() {
        let (reference, expected) = line.split_once(' ').unwrap();
        git(&repo, &["update-ref", "--no-deref", "-d", reference, expected]);
    }
    assert!(git(&repo, &["for-each-ref", "--format=%(refname)", &prefix]).is_empty());
    git(&repo, &["gc", "--prune=now"]);
    assert_eq!(git(&repo, &["cat-file", "-t", &active]), "commit");
    assert_eq!(git(&repo, &["rev-parse", &supported_pin]), supported);
    // `cat-file -e` exits 1 for an absent object; any other status is a Git failure, not a prune.
    let probe = Command::new("git").current_dir(&repo).args(["cat-file", "-e", &obsolete])
        .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_CONFIG").env_remove("GIT_CONFIG_COUNT").env_remove("GIT_CONFIG_PARAMETERS").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").env_remove("GIT_OBJECT_DIRECTORY").output().unwrap();
    assert_eq!(probe.status.code(), Some(1), "{}", String::from_utf8_lossy(&probe.stderr));
    launch(root, "retirement-replay");
    assert_eq!(git(&repo, &["rev-parse", "refs/tags/retirement-target"]), active);
}

#[test]
fn undo_and_redo_refuse_replaced_tags() {
    let fixture = profile();
    launch(fixture.path(), "seed");
    launch(fixture.path(), "tag-replay");
}

#[test]
fn undo_ownership_follows_backing_stores_and_independent_copies() {
    for copy in [false, true] {
        let fixture = profile();
        let root = fixture.path();
        launch(root, "seed");
        let repo = root.join("repo");
        let a = root.join("backing-a");
        let b = root.join("backing-b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        let state = root.join("state");
        std::os::unix::fs::symlink(&a, &state).unwrap();
        let first = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "First store recovery"]);
        let second = git(&repo, &["commit-tree", "HEAD^{tree}", "-m", "Second store recovery"]);
        git(&repo, &["-c", "tag.gpgsign=false", "tag", "identity-a", &first]);
        git(&repo, &["-c", "tag.gpgsign=false", "tag", "identity-b", &second]);
        launch(root, "identity-a");
        let original = a.join("gitcraft/undo");
        let saved = a.join("gitcraft/saved-undo");
        let owner: serde_json::Value = serde_json::from_slice(&fs::read(original.join(".store-id")).unwrap()).unwrap();
        fs::rename(&original, &saved).unwrap();
        std::os::unix::fs::symlink(&saved, &original).unwrap();
        launch(root, "identity-roundtrip");
        let after: serde_json::Value = serde_json::from_slice(&fs::read(original.join(".store-id")).unwrap()).unwrap();
        assert_eq!(after["token"], owner["token"], "rename/alias must preserve the owner");
        let original_bytes = fs::read(snapshot(&original)).unwrap();
        if copy {
            let destination = b.join("gitcraft/undo");
            fs::create_dir_all(&destination).unwrap();
            for entry in fs::read_dir(&original).unwrap() {
                let entry = entry.unwrap();
                fs::copy(entry.path(), destination.join(entry.file_name())).unwrap();
            }
            // An independent profile can discard its own copied history; its copied owner
            // record must not permit it to prune the original directory's recovery objects.
            fs::write(snapshot(&destination), b"{\"undo\":[],\"redo\":[]}").unwrap();
        }
        fs::remove_file(&state).unwrap();
        std::os::unix::fs::symlink(&b, &state).unwrap();
        launch(root, "identity-b");
        let other: serde_json::Value = serde_json::from_slice(&fs::read(b.join("gitcraft/undo/.store-id")).unwrap()).unwrap();
        assert_ne!(other["token"], owner["token"]);
        assert_eq!(fs::read(snapshot(&original)).unwrap(), original_bytes);
        git(&repo, &["gc", "--prune=now"]);
        assert_eq!(git(&repo, &["cat-file", "-t", &first]), "commit");
        assert_eq!(git(&repo, &["cat-file", "-t", &second]), "commit");
        fs::remove_file(&state).unwrap();
        std::os::unix::fs::symlink(&a, &state).unwrap();
        launch(root, "identity-restore");
        assert_eq!(git(&repo, &["rev-parse", "refs/tags/identity-a"]), first);
    }
}

#[test]
fn live_store_replacement_and_invalid_identity_never_fall_back_or_prune() {
    let fixture = profile();
    launch(fixture.path(), "seed");
    launch(fixture.path(), "identity-live-replacement");
    let root = fixture.path();
    let dir = root.join("state/gitcraft/undo-original");
    fs::rename(root.join("state/gitcraft/undo"), root.join("state/gitcraft/empty-store")).unwrap();
    fs::rename(&dir, root.join("state/gitcraft/undo")).unwrap();
    let dir = root.join("state/gitcraft/undo");
    fs::write(dir.join(".store-id"), b"invalid owner").unwrap();
    let before = fs::read(snapshot(&dir)).unwrap();
    let pins = git(&root.join("repo"), &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]);
    launch(root, "identity-invalid");
    assert_eq!(fs::read(snapshot(&dir)).unwrap(), before);
    assert_eq!(git(&root.join("repo"), &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]), pins);
}

#[test]
fn concurrent_owner_creation_and_invalid_snapshots_do_not_share_or_reset_history() {
    let fixture = profile();
    let root = fixture.path();
    launch(root, "seed");
    let children: Vec<_> = (0..4).map(|index| command(root, "owner-open")
        .env("GITCRAFT_TEST_SETTING_KEY", index.to_string()).spawn().unwrap()).collect();
    let outputs: Vec<_> = children.into_iter().map(wait).collect();
    for output in outputs { assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); }
    let owner = fs::read(root.join("owner-0")).unwrap();
    for index in 1..4 { assert_eq!(fs::read(root.join(format!("owner-{index}"))).unwrap(), owner); }
    launch(root, "other-profile");
    let directory = root.join("state/gitcraft/undo");
    let file = snapshot(&directory);
    fs::write(&file, b"keep corrupt snapshot").unwrap();
    let pins = git(&root.join("repo"), &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]);
    launch(root, "identity-invalid-snapshot");
    assert_eq!(fs::read(&file).unwrap(), b"keep corrupt snapshot");
    assert_eq!(git(&root.join("repo"), &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]), pins);
}

#[test]
fn concurrent_recovery_rechecks_the_primary_under_the_writer_lock() {
    let fixture = profile();
    let root = fixture.path();
    let config = root.join("config/gitcraft");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("settings.json"), b"damaged").unwrap();
    fs::write(config.join("settings.json.bak"), b"{\"settings\":{\"old\":true}}").unwrap();
    let lock = fs::File::options().create(true).truncate(false).write(true).open(config.join("settings.json.lock")).unwrap();
    lock.lock().unwrap();
    let mut children = Vec::new();
    for index in 0..4 {
        children.push(command(root, "recovery").env("GITCRAFT_TEST_SETTING_KEY", index.to_string()).spawn().unwrap());
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while (0..4).any(|index| !root.join(format!("ready-{index}")).exists()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    let premature = (0..4).any(|index| root.join(format!("loaded-{index}")).exists());
    fs::write(config.join("settings.json"), b"{\"settings\":{\"fresh\":true}}").unwrap();
    lock.unlock().unwrap();
    let results: Vec<_> = children.into_iter().map(wait).collect();
    assert!(!premature, "recovery must wait for the preference writer");
    for output in results { assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); }
    let document = settings_file::load(&config.join("settings.json")).unwrap();
    assert_eq!(document["settings"]["fresh"], true);
    for index in 0..4 { assert_eq!(document["settings"][index.to_string()], true); }
    assert!(!fs::read_dir(&config).unwrap().any(|entry| entry.unwrap().file_name().to_string_lossy().starts_with("settings.corrupt-")));
}

#[test]
fn storage_child() {
    let Some(root) = std::env::var_os("GITCRAFT_TEST_STORAGE_ROOT") else { return };
    let root = Path::new(&root);
    let repo = root.join("repo");
    let repo_name = repo.to_str().unwrap();
    let phase = std::env::var("GITCRAFT_TEST_STORAGE_PHASE").unwrap();
    match phase.as_str() {
        "owner-open" => {
            let engine = Engine::default();
            engine.undo_info(repo_name);
            assert!(!engine.log_entries().iter().any(|entry| !entry.ok));
            let owner: serde_json::Value = serde_json::from_slice(&fs::read(paths::state_dir().join("undo/.store-id")).unwrap()).unwrap();
            let key = std::env::var("GITCRAFT_TEST_SETTING_KEY").unwrap();
            fs::write(root.join(format!("owner-{key}")), owner["token"].as_str().unwrap()).unwrap();
        }
        "identity-invalid-snapshot" => {
            let engine = Engine::default();
            assert!(engine.perform(repo_name, Action::CreateBranch { name: "owner-snapshot-invalid".into(), at: None, checkout: false }).ok);
            assert!(engine.log_entries().iter().any(|entry| !entry.ok));
        }
        "recovery" => {
            let key = std::env::var("GITCRAFT_TEST_SETTING_KEY").unwrap();
            fs::write(root.join(format!("ready-{key}")), b"").unwrap();
            let file = paths::config_dir().join("settings.json");
            let loaded = settings_file::load(&file).unwrap();
            fs::write(root.join(format!("loaded-{key}")), b"").unwrap();
            assert_eq!(loaded["settings"]["fresh"], true);
            let mut changes = settings_file::Changes::default();
            changes.settings.insert(key, Some(json!(true)));
            settings_file::save_changes(&file, &changes).unwrap();
        }
        "identity-a" | "identity-b" => {
            let result = Engine::default().perform(repo_name, Action::DeleteTag { name: phase.clone() });
            assert!(result.ok, "{}", result.message);
        }
        "identity-roundtrip" => {
            let engine = Engine::default();
            assert!(engine.perform(repo_name, Action::Undo).ok);
            assert!(engine.perform(repo_name, Action::Redo).ok);
        }
        "identity-restore" => assert!(Engine::default().perform(repo_name, Action::Undo).ok),
        "identity-live-replacement" => {
            let engine = Engine::default();
            assert!(engine.perform(repo_name, Action::CreateBranch { name: "owner-first".into(), at: None, checkout: false }).ok);
            let dir = paths::state_dir().join("undo");
            let before = fs::read(snapshot(&dir)).unwrap();
            let pins = git(&repo, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]);
            let original = paths::state_dir().join("undo-original");
            fs::rename(&dir, &original).unwrap();
            fs::create_dir(&dir).unwrap();
            assert!(engine.perform(repo_name, Action::CreateBranch { name: "owner-second".into(), at: None, checkout: false }).ok);
            assert!(fs::read_dir(&dir).unwrap().next().is_none());
            assert_eq!(fs::read(snapshot(&original)).unwrap(), before);
            assert_eq!(git(&repo, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/gitcraft/undo/"]), pins);
            assert!(engine.log_entries().iter().any(|entry| !entry.ok));
        }
        "identity-invalid" => {
            let engine = Engine::default();
            assert!(engine.perform(repo_name, Action::CreateBranch { name: "owner-invalid".into(), at: None, checkout: false }).ok);
            assert!(engine.log_entries().iter().any(|entry| !entry.ok));
        }
        "retirement-save" => {
            let result = Engine::default().perform(repo_name, Action::DeleteTag { name: "retirement-target".into() });
            assert!(result.ok, "{}", result.message);
        }
        "retirement-replay" => {
            let result = Engine::default().perform(repo_name, Action::Undo);
            assert!(result.ok, "{}", result.message);
        }
        "rootless" => {
            paths::migrate().unwrap();
            assert!(!paths::config_dir().join("settings.json").exists());
        }
        "other-profile" => {
            let engine = Engine::default();
            let result = engine.perform(repo_name, Action::CreateBranch { name: "other-profile".into(), at: None, checkout: false });
            assert!(result.ok, "{}", result.message);
            assert!(engine.perform(repo_name, Action::Undo).ok);
        }
        "tag-replay" => {
            let engine = Engine::default();
            let result = engine.perform(repo_name, Action::CreateTag { name: "release".into(), at: None, message: Some("Original annotation".into()) });
            assert!(result.ok, "{}", result.message);
            let original = git(&repo, &["rev-parse", "refs/tags/release"]);
            git(&repo, &["commit", "--allow-empty", "-qm", "New tip"]);
            let replacement = git(&repo, &["rev-parse", "HEAD"]);
            git(&repo, &["tag", "-f", "release", &replacement]);
            assert!(!engine.perform(repo_name, Action::Undo).ok, "Undo must not delete a replacement tag");
            assert_eq!(git(&repo, &["rev-parse", "refs/tags/release"]), replacement);
            assert!(engine.undo_info(repo_name).undo.is_some());
            git(&repo, &["update-ref", "refs/tags/release", &original]);
            assert!(engine.perform(repo_name, Action::Undo).ok);
            assert!(engine.perform(repo_name, Action::Redo).ok);
            assert_eq!(git(&repo, &["rev-parse", "refs/tags/release"]), original);
            assert!(engine.perform(repo_name, Action::DeleteTag { name: "release".into() }).ok);
            assert!(engine.perform(repo_name, Action::Undo).ok);
            git(&repo, &["tag", "-f", "release", &replacement]);
            assert!(!engine.perform(repo_name, Action::Redo).ok, "Redo must not delete a replacement tag");
            assert_eq!(git(&repo, &["rev-parse", "refs/tags/release"]), replacement);

            assert!(engine.perform(repo_name, Action::CreateTag { name: "symbolic".into(), at: None, message: None }).ok);
            git(&repo, &["symbolic-ref", "refs/tags/symbolic", "refs/heads/main"]);
            assert!(engine.perform(repo_name, Action::Undo).ok);
            assert_eq!(git(&repo, &["rev-parse", "refs/heads/main"]), replacement);
            assert!(git(&repo, &["tag", "--list", "symbolic"]).is_empty());

            assert!(engine.perform(repo_name, Action::CreateTag { name: "invalid".into(), at: None, message: None }).ok);
            let file = snapshot(&paths::state_dir().join("undo"));
            let mut snapshot: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            snapshot["undo"].as_array_mut().unwrap().last_mut().unwrap()["sha"] = json!("");
            fs::write(file, serde_json::to_vec(&snapshot).unwrap()).unwrap();
            assert!(!Engine::default().perform(repo_name, Action::Undo).ok, "an empty saved OID must not disable compare-and-swap");
            assert_eq!(git(&repo, &["rev-parse", "refs/tags/invalid"]), replacement);
        }
        "seed" => {
            fs::create_dir(&repo).unwrap();
            git(&repo, &["init", "-q", "-b", "main"]);
            git(&repo, &["config", "user.name", "Storage Test"]);
            git(&repo, &["config", "user.email", "storage@example.invalid"]);
            git(&repo, &["config", "commit.gpgsign", "false"]);
            git(&repo, &["config", "core.hooksPath", ".git/no-hooks"]);
            git(&repo, &["commit", "--allow-empty", "-qm", "Initial fixture"]);
            let result = Engine::default().perform(repo_name, Action::CreateBranch { name: "preserved-undo".into(), at: None, checkout: false });
            assert!(result.ok, "{}", result.message);
            assert!(paths::state_dir().join("undo").is_dir());
        }
        "migrate" => {
            paths::migrate().unwrap();
            assert_eq!(paths::config_dir(), root.join("config/gitcraft"));
            assert_eq!(paths::state_dir(), root.join("state/gitcraft"));
            let file = paths::config_dir().join("settings.json");
            let loaded = settings_file::load(&file).unwrap();
            assert_eq!(loaded["settings"]["zoom"], 1.5);
            assert_eq!(loaded["drafts"]["/fixture"], "keep this draft");
            let mut changes = settings_file::Changes::default();
            changes.settings.insert("theme".into(), Some(json!("light")));
            settings_file::save_changes(&file, &changes).unwrap();
            let engine = Engine::default();
            assert!(engine.undo_info(repo_name).undo.is_some());
            let result = engine.perform(repo_name, Action::Undo);
            assert!(result.ok, "{}", result.message);
            assert!(git(&repo, &["branch", "--list", "preserved-undo"]).is_empty());
        }
        "hook" => {
            agent_status::handle_event("claude", &json!({"session_id": "xdg-regression", "cwd": repo_name, "hook_event_name": "UserPromptSubmit"}).to_string());
            assert_eq!(agent_status::status_dir().unwrap(), root.join("runtime/gitcraft/agent-status"));
        }
        "reopen" => {
            paths::migrate().unwrap();
            let loaded = settings_file::load(&paths::config_dir().join("settings.json")).unwrap();
            assert_eq!(loaded["settings"]["theme"], "light");
            assert_eq!(loaded["future"], json!([1, 2, 3]));
            let engine = Engine::default();
            assert!(engine.undo_info(repo_name).redo.is_some());
            let result = engine.perform(repo_name, Action::Redo);
            assert!(result.ok, "{}", result.message);
            assert!(!git(&repo, &["branch", "--list", "preserved-undo"]).is_empty());
            assert!(agent_status::read_all().iter().any(|state| state.session == "xdg-regression"));
            let sample = gitcraft_core::sample::ensure_sample().unwrap();
            assert_eq!(sample, root.join("data/gitcraft/sample-project"));
            assert_eq!(fs::metadata(paths::data_dir()).unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(git(&sample, &["remote", "get-url", "origin"]), root.join("data/gitcraft/sample-origin.git").to_str().unwrap());
        }
        _ => panic!("unknown fixture phase"),
    }
}
