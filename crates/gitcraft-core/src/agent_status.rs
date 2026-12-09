//! Live status of coding-agent sessions, reported by the agents themselves.
//!
//! GitCraft installs small hooks into the agents that support them (Claude Code hooks in `settings.json`, Codex's
//! `notify` program in `config.toml`). A hook runs `gitcraft --agent-event <agent>`, which records the session's
//! state as a file in `<runtime dir>/agent-status`, and the Agents view reads those files.
//!
//! A Claude Code permission request is recorded as well, and the hook then waits a while for GitCraft's Allow or
//! Deny. Without an answer it says nothing, so Claude Code asks in its own terminal as usual.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a permission request waits for an answer from GitCraft before Claude Code asks in its terminal.
const ANSWER_WITHIN: Duration = Duration::from_secs(120);
/// States older than this are no longer shown as live.
const STALE_AFTER: u64 = 6 * 60 * 60;
/// What the installed hooks' commands contain, so GitCraft can find and remove its own.
const MARKER: &str = "--agent-event";

/// One session's latest state.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct AgentState {
    pub agent: String,
    pub session: String,
    /// The folder the agent runs in.
    pub cwd: String,
    /// "running", "waiting" (for your input), "permission" (asking to use a tool) or "done".
    pub state: String,
    /// What the agent said, when it said something (a notification).
    #[serde(default)]
    pub message: String,
    /// Unix seconds.
    pub time: u64,
    /// The permission request waiting for an answer.
    #[serde(default)]
    pub request: Option<PermissionRequest>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PermissionRequest {
    pub id: String,
    pub tool: String,
    /// The command or input the tool would run with, shortened.
    pub detail: String,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn status_dir() -> std::io::Result<PathBuf> {
    Ok(crate::paths::runtime_dir()?.join("agent-status"))
}

/// A file name from a session id: letters, digits, `-` and `_` only.
fn safe(id: &str) -> String {
    let s: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(80).collect();
    if s.is_empty() { "session".into() } else { s }
}

fn write_state(dir: &Path, state: &AgentState) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(bytes) = serde_json::to_vec(state) {
        let file = dir.join(format!("{}.json", safe(&state.session)));
        let staged = file.with_extension("json.tmp");
        if std::fs::write(&staged, bytes).is_ok() {
            let _ = std::fs::rename(&staged, &file);
        }
    }
}

/// The live sessions (newest first); old ones are cleaned up.
pub fn read_all() -> Vec<AgentState> {
    status_dir().map(|dir| read_in(&dir)).unwrap_or_default()
}

fn read_in(dir: &Path) -> Vec<AgentState> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<AgentState> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| {
            let state: AgentState = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
            if now().saturating_sub(state.time) > STALE_AFTER {
                let _ = std::fs::remove_file(e.path());
                return None;
            }
            Some(state)
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.time));
    out
}

/// Answer a permission request shown in GitCraft.
pub fn answer(session: &str, request: &str, allow: bool) -> Result<(), String> {
    let dir = status_dir().map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let body = json!({ "id": request, "allow": allow });
    let path = dir.join(format!("{}.answer", safe(session)));
    #[cfg(unix)]
    {
        // Private to this user whatever the umask, replacing any earlier reply: the reader rejects
        // files that others can write.
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let _ = std::fs::remove_file(&path);
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).map_err(|e| e.to_string())?;
        file.write_all(body.to_string().as_bytes()).map_err(|e| e.to_string())
    }
    #[cfg(not(unix))]
    std::fs::write(path, body.to_string()).map_err(|e| e.to_string())
}

/// `gitcraft --agent-event <agent> [payload]`: what a hook reports. `stdin` is the hook's input (Claude Code); Codex
/// passes its payload as the last argument. Returns what to print for the agent (a permission decision), if anything.
pub fn handle_event(agent: &str, payload: &str) -> Option<String> {
    match status_dir() {
        Ok(dir) => handle_event_in(&dir, agent, payload, ANSWER_WITHIN),
        Err(error) => {
            eprintln!("GitCraft could not access agent status: {error}");
            None
        }
    }
}

fn handle_event_in(dir: &Path, agent: &str, payload: &str, wait: Duration) -> Option<String> {
    let v: Value = serde_json::from_str(payload).unwrap_or(Value::Null);
    let text = |key: &str| v[key].as_str().unwrap_or_default().to_owned();
    match agent {
        "claude" => {
            let session = text("session_id");
            if session.is_empty() {
                return None;
            }
            let event = text("hook_event_name");
            let mut state = AgentState { agent: "claude".into(), session: session.clone(), cwd: text("cwd"), time: now(), ..Default::default() };
            match event.as_str() {
                "UserPromptSubmit" | "PreToolUse" | "PostToolUse" | "SessionStart" => state.state = "running".into(),
                "Notification" => {
                    state.state = "waiting".into();
                    state.message = text("message");
                }
                "Stop" | "SubagentStop" => state.state = "done".into(),
                "SessionEnd" => {
                    let _ = std::fs::remove_file(dir.join(format!("{}.json", safe(&session))));
                    return None;
                }
                "PermissionRequest" => return permission(dir, state, &v, wait),
                _ => return None,
            }
            write_state(dir, &state);
            None
        }
        "codex" => {
            // Codex's notify program hears when a turn is complete: the agent waits for you.
            if text("type") != "agent-turn-complete" {
                return None;
            }
            let session = [text("thread-id"), text("turn-id")].into_iter().find(|s| !s.is_empty()).unwrap_or_else(|| "codex".into());
            let cwd = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
            let message = text("last-assistant-message").chars().take(300).collect();
            write_state(dir, &AgentState { agent: "codex".into(), session, cwd, state: "waiting".into(), message, time: now(), request: None });
            None
        }
        _ => None,
    }
}

/// Record the request, wait for GitCraft's answer, and give Claude Code the decision (or nothing, to ask as usual).
fn permission(dir: &Path, mut state: AgentState, v: &Value, wait: Duration) -> Option<String> {
    let tool = v["tool_name"].as_str().unwrap_or("a tool").to_owned();
    let input = &v["tool_input"];
    let detail = input["command"].as_str().or_else(|| input["file_path"].as_str()).map(str::to_owned).unwrap_or_else(|| input.to_string());
    let id = format!("{}-{}", now(), std::process::id());
    state.state = "permission".into();
    state.request = Some(PermissionRequest { id: id.clone(), tool, detail: detail.chars().take(2000).collect() });
    write_state(dir, &state);
    let answer_name = format!("{}.answer", safe(&state.session));
    // Hold the validated directory and accept only a regular file we own, so replacing the
    // pathname (or planting a file) cannot supply an answer for this request.
    #[cfg(target_os = "linux")]
    let held = {
        let uid = rustix::process::geteuid().as_raw();
        crate::storage::Directory::open(dir).ok().filter(|held| held.check_uid(uid).is_ok())
    };
    let started = std::time::Instant::now();
    let decision = loop {
        #[cfg(target_os = "linux")]
        let reply = held.as_ref().and_then(|held| {
            use std::io::Read;
            let mut bytes = Vec::new();
            held.source_file(&answer_name, rustix::process::geteuid().as_raw()).ok()?.take(64 * 1024).read_to_end(&mut bytes).ok()?;
            Some(bytes)
        });
        #[cfg(not(target_os = "linux"))]
        let reply = std::fs::read(dir.join(&answer_name)).ok();
        if let Some(bytes) = reply {
            let a: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            if a["id"].as_str() == Some(id.as_str()) {
                #[cfg(target_os = "linux")]
                if let Some(held) = &held { let _ = held.remove(&answer_name); }
                #[cfg(not(target_os = "linux"))]
                let _ = std::fs::remove_file(dir.join(&answer_name));
                break a["allow"].as_bool();
            }
        }
        if started.elapsed() >= wait {
            break None;
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    state.request = None;
    state.state = "running".into();
    state.time = now();
    write_state(dir, &state);
    let allow = decision?;
    let behavior = if allow { "allow" } else { "deny" };
    let mut decision = json!({ "behavior": behavior });
    if !allow {
        decision["message"] = json!("Denied in GitCraft.");
    }
    Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision } }).to_string())
}

/// The command a hook runs: this program with `--agent-event`.
fn hook_command(agent: &str) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\" {MARKER} {agent}", exe.to_string_lossy()))
}

fn claude_settings(config_dir: Option<&str>) -> PathBuf {
    match config_dir.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => crate::agents::home_dir().join(".claude"),
    }
    .join("settings.json")
}

const CLAUDE_EVENTS: [&str; 7] = ["SessionStart", "UserPromptSubmit", "PreToolUse", "Notification", "Stop", "SessionEnd", "PermissionRequest"];

/// Whether all supported events call this executable, rather than a side-by-side older install.
pub fn claude_installed(config_dir: Option<&str>) -> bool {
    let Ok(command) = hook_command("claude") else { return false };
    let settings = std::fs::read(claude_settings(config_dir)).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let Some(settings) = settings else { return false };
    CLAUDE_EVENTS.iter().all(|event| settings["hooks"][*event].as_array().is_some_and(|entries| entries.iter().any(|entry| {
        entry["hooks"].as_array().is_some_and(|hooks| hooks.iter().any(|hook| hook["type"] == "command" && hook["command"] == command))
    })))
}

/// Add GitCraft's status hooks to Claude Code's `settings.json`, keeping everything else in it.
pub fn install_claude(config_dir: Option<&str>) -> Result<(), String> {
    let file = claude_settings(config_dir);
    let mut settings: Value = match std::fs::read_to_string(&file) {
        Ok(text) if !text.trim().is_empty() => serde_json::from_str(&text).map_err(|_| tr!("core-ai-is-not-valid-json-so-gitcraft", file = file.display()))?,
        _ => json!({}),
    };
    remove_claude_hooks(&mut settings);
    let command = hook_command("claude")?;
    let hooks = settings.as_object_mut().ok_or(tr!("core-ai-claude-codes-settings-are-not-an"))?.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or(tr!("core-ai-claude-codes-hooks-are-not-an"))?;
    for event in CLAUDE_EVENTS {
        let timeout = if event == "PermissionRequest" { ANSWER_WITHIN.as_secs() + 10 } else { 10 };
        let entry = json!({ "matcher": "*", "hooks": [{ "type": "command", "command": command, "timeout": timeout }] });
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        if let Some(list) = list.as_array_mut() {
            list.push(entry);
        }
    }
    save_json(&file, &settings)
}

/// Take GitCraft's hooks out of Claude Code's settings again.
pub fn uninstall_claude(config_dir: Option<&str>) -> Result<(), String> {
    let file = claude_settings(config_dir);
    let Ok(text) = std::fs::read_to_string(&file) else { return Ok(()) };
    let mut settings: Value = serde_json::from_str(&text).map_err(|_| tr!("core-ai-is-not-valid-json-so-gitcraft", file = file.display()))?;
    remove_claude_hooks(&mut settings);
    save_json(&file, &settings)
}

fn remove_claude_hooks(settings: &mut Value) {
    let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    for list in hooks.values_mut().filter_map(Value::as_array_mut) {
        list.retain_mut(|entry| {
            let Some(commands) = entry.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = commands.len();
            commands.retain(|hook| !hook["command"].as_str().is_some_and(|command| command.contains(MARKER)));
            // Preserve sibling commands and the entry's matcher/metadata. An unrelated empty
            // entry is left alone; only remove entries emptied by removing GitCraft commands.
            commands.len() == before || !commands.is_empty()
        });
    }
    hooks.retain(|_, list| list.as_array().is_none_or(|l| !l.is_empty()));
}

fn save_json(file: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    crate::files::write_replacing(file, text.as_bytes()).map_err(|e| e.to_string())
}

fn codex_config(config_dir: Option<&str>) -> PathBuf {
    match config_dir.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => crate::agents::home_dir().join(".codex"),
    }
    .join("config.toml")
}

fn read_codex(file: &Path) -> Result<Option<toml_edit::Document<String>>, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(tr!("core-ai-could-not-read-codex-config", file = file.display(), error = error)),
    };
    toml_edit::Document::parse(text).map(Some).map_err(|error| tr!("core-ai-invalid-codex-config", file = file.display(), error = error))
}

/// Only GitCraft's top-level command belongs to this integration. Profile tables, similarly
/// named keys, and another program's top-level notification remain the user's configuration.
fn codex_notify_program(document: &toml_edit::Table) -> Option<&str> {
    let command = document.get("notify")?.as_array()?;
    if command.len() != 3 || command.get(1)?.as_str() != Some(MARKER) || command.get(2)?.as_str() != Some("codex") {
        return None;
    }
    command.get(0)?.as_str()
}

/// Whether this executable is Codex's top-level notify program.
pub fn codex_installed(config_dir: Option<&str>) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let Ok(Some(document)) = read_codex(&codex_config(config_dir)) else { return false };
    codex_notify_program(document.as_table()) == Some(exe.to_string_lossy().as_ref())
}

/// Make GitCraft Codex's notify program. Codex has one; another program already there is left in place.
pub fn install_codex(config_dir: Option<&str>) -> Result<(), String> {
    let file = codex_config(config_dir);
    let mut document = read_codex(&file)?.map(toml_edit::Document::into_mut).unwrap_or_default();
    if document.contains_key("notify") && codex_notify_program(document.as_table()).is_none() {
        return Err(tr!("core-ai-codex-already-runs-another-notify-program").into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    if let Some(command) = document.get_mut("notify").and_then(toml_edit::Item::as_array_mut) {
        let program = command.get_mut(0).expect("validated GitCraft command");
        let decor = program.decor().clone();
        *program = toml_edit::Value::from(exe);
        *program.decor_mut() = decor;
    } else {
        let mut command = toml_edit::Array::new();
        for argument in [exe.as_str(), MARKER, "codex"] { command.push(argument); }
        document["notify"] = toml_edit::value(command);
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::files::write_replacing(&file, document.to_string().as_bytes()).map_err(|e| e.to_string())
}

/// Stop being Codex's notify program.
pub fn uninstall_codex(config_dir: Option<&str>) -> Result<(), String> {
    let file = codex_config(config_dir);
    let Some(document) = read_codex(&file)? else { return Ok(()) };
    if codex_notify_program(document.as_table()).is_none() { return Ok(()); }
    // The parser supplies the complete assignment spans, including multiline arrays.
    // Cutting only its physical lines preserves standalone headers, CRLF and all other bytes.
    let text = document.raw();
    let (key, value) = document.as_table().get_key_value("notify").expect("validated GitCraft notify");
    let key_start = key.span().expect("parsed notify key").start;
    let value_end = value.span().expect("parsed notify value").end;
    let mut start = text[..key_start].rfind('\n').map_or(0, |at| at + 1);
    if start == 0 && text.starts_with('\u{feff}') { start = '\u{feff}'.len_utf8(); }
    let end = text[value_end..].find('\n').map_or(text.len(), |at| value_end + at + 1);
    let mut body = text.to_owned();
    body.replace_range(start..end, "");
    crate::files::write_replacing(&file, body.as_bytes()).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_events_become_states_and_permissions_wait_for_an_answer() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let prompt = json!({ "session_id": "abc", "cwd": "/repo", "hook_event_name": "UserPromptSubmit" }).to_string();
        assert_eq!(handle_event_in(d, "claude", &prompt, Duration::ZERO), None);
        assert_eq!(read_in(d)[0].state, "running");
        let note = json!({ "session_id": "abc", "cwd": "/repo", "hook_event_name": "Notification", "message": "Claude needs your input" }).to_string();
        handle_event_in(d, "claude", &note, Duration::ZERO);
        assert_eq!(read_in(d)[0].message, "Claude needs your input");
        // Unanswered: nothing is printed, so Claude Code asks in its terminal.
        let ask = json!({ "session_id": "abc", "cwd": "/repo", "hook_event_name": "PermissionRequest", "tool_name": "Bash", "tool_input": { "command": "rm -rf build" } }).to_string();
        assert_eq!(handle_event_in(d, "claude", &ask, Duration::ZERO), None);
        // Answered while waiting: the decision goes back to Claude Code.
        let d2 = d.to_path_buf();
        let waiter = std::thread::spawn(move || handle_event_in(&d2, "claude", &ask, Duration::from_secs(10)));
        let request = loop {
            if let Some(r) = read_in(d).into_iter().find_map(|s| s.request) {
                break r;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!(request.detail, "rm -rf build");
        // Created private from the start: the waiter may remove the reply the moment it appears.
        let reply = json!({ "id": request.id, "allow": false }).to_string();
        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(d.join("abc.answer")).unwrap().write_all(reply.as_bytes()).unwrap();
        }
        #[cfg(not(unix))]
        std::fs::write(d.join("abc.answer"), reply).unwrap();
        let out = waiter.join().unwrap().unwrap();
        assert!(out.contains("\"deny\""));
        let end = json!({ "session_id": "abc", "hook_event_name": "SessionEnd" }).to_string();
        handle_event_in(d, "claude", &end, Duration::ZERO);
        assert!(read_in(d).is_empty());
    }

    #[test]
    fn claude_hooks_are_added_and_removed_without_touching_others() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("settings.json"), r#"{"model":"x","hooks":{"Stop":[{"hooks":[{"type":"command","command":"say done"}]}]}}"#).unwrap();
        install_claude(Some(&config)).unwrap();
        assert!(claude_installed(Some(&config)));
        install_claude(Some(&config)).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join("settings.json")).unwrap()).unwrap();
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2, "installed once, beside the user's own hook");
        uninstall_claude(Some(&config)).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.path().join("settings.json")).unwrap()).unwrap();
        assert_eq!(v["model"], "x");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "say done");
        assert!(v["hooks"].get("PermissionRequest").is_none());
    }

    #[test]
    fn stale_hook_executables_need_setup_and_can_be_rebound() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_str().unwrap();
        let file = dir.path().join("settings.json");
        std::fs::write(&file, r#"{"model":"keep","hooks":{"Stop":[{"hooks":[{"type":"command","command":"say done"}]}]}}"#).unwrap();
        install_claude(Some(config)).unwrap();
        let mut settings: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        settings["hooks"]["SessionStart"][0]["hooks"][0]["command"] = json!("\"/old/gitcraft\" --agent-event claude");
        std::fs::write(&file, serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(!claude_installed(Some(config)), "an old executable must not appear as reporting to this instance");
        install_claude(Some(config)).unwrap();
        assert!(claude_installed(Some(config)));
        let settings: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(settings["model"], "keep");
        assert_eq!(settings["hooks"]["Stop"][0]["hooks"][0]["command"], "say done");
        assert_eq!(settings["hooks"]["SessionStart"][0]["hooks"][0]["command"], hook_command("claude").unwrap());

        let file = dir.path().join("config.toml");
        std::fs::write(&file, "notify = [\"/old/gitcraft\", \"--agent-event\", \"codex\"]\nmodel = \"keep\"\n").unwrap();
        assert!(!codex_installed(Some(config)));
        install_codex(Some(config)).unwrap();
        assert!(codex_installed(Some(config)));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("model = \"keep\""));
        assert!(!text.contains("/old/gitcraft"));
        std::fs::write(&file, format!("[profiles.other]\n{text}")).unwrap();
        assert!(!codex_installed(Some(config)), "a profile's notify entry is not a top-level hook");
    }

    #[test]
    fn claude_rebinding_preserves_sibling_hooks_in_the_same_entry() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_str().unwrap();
        let file = dir.path().join("settings.json");
        let user_hook = json!({"type": "command", "command": "say done", "timeout": 7});
        let original = json!({"model": "keep", "hooks": {
            "Stop": [{"matcher": "*", "description": "keep this entry", "hooks": [
                user_hook.clone(), {"type": "command", "command": "\"/old/gitcraft\" --agent-event claude"}
            ]}],
            "Custom": [{"hooks": []}]
        }});
        std::fs::write(&file, serde_json::to_vec(&original).unwrap()).unwrap();
        install_claude(Some(config)).unwrap();
        assert!(claude_installed(Some(config)));
        let saved: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved["hooks"]["Stop"][0], json!({"matcher": "*", "description": "keep this entry", "hooks": [user_hook.clone()]}));
        assert_eq!(saved["hooks"]["Custom"], original["hooks"]["Custom"]);
        uninstall_claude(Some(config)).unwrap();
        let saved: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved["hooks"]["Stop"].as_array().unwrap().len(), 1);
        assert_eq!(saved["hooks"]["Stop"][0]["hooks"], json!([user_hook]));
        assert_eq!(saved["model"], "keep");
    }

    #[test]
    fn codex_rebinding_changes_only_the_top_level_notify() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_str().unwrap();
        let file = dir.path().join("config.toml");
        let profiles = "\n[profiles.work]\nnotify = ['profile-notify'] # keep profile command\n\n[profiles.archive]\nnotify = ['/old/gitcraft', '--agent-event', 'codex']\n";
        let original = format!("# keep header\nnotify = ['/old/gitcraft', '--agent-event', 'codex'] # keep root comment\nnotify_backup = 'keep'\nmodel = 'keep'\n{profiles}");
        std::fs::write(&file, &original).unwrap();
        assert!(!codex_installed(Some(config)));
        install_codex(Some(config)).unwrap();
        assert!(codex_installed(Some(config)));
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(saved.ends_with(profiles));
        assert!(saved.contains("# keep header"));
        assert!(saved.contains("# keep root comment"));
        assert!(saved.contains("notify_backup = 'keep'"));
        uninstall_codex(Some(config)).unwrap();
        let removed = std::fs::read_to_string(&file).unwrap();
        assert!(!codex_installed(Some(config)));
        assert!(removed.contains("# keep header"));
        assert!(removed.ends_with(profiles));
        assert!(removed.contains("notify_backup = 'keep'"));
        install_codex(Some(config)).unwrap();
        assert!(codex_installed(Some(config)));
        assert!(std::fs::read_to_string(&file).unwrap().ends_with(profiles));
    }

    #[test]
    fn codex_setup_preserves_foreign_commands_and_invalid_documents() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_str().unwrap();
        let file = dir.path().join("config.toml");
        let foreign = "notify = ['user-program']\n\n[profiles.x]\nnotify = ['/old/gitcraft', '--agent-event', 'codex']\n";
        std::fs::write(&file, foreign).unwrap();
        assert!(install_codex(Some(config)).is_err());
        uninstall_codex(Some(config)).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), foreign);
        std::fs::write(&file, "invalid = [").unwrap();
        assert!(install_codex(Some(config)).is_err());
        assert!(uninstall_codex(Some(config)).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "invalid = [");
    }

    #[test]
    fn codex_removal_preserves_standalone_comments_and_original_line_endings() {
        for (before, assignment, after) in [
            ("\u{feff}", "  \"notify\" = ['/old/gitcraft', '--agent-event', 'codex']\n", "# model\nmodel='keep'\n"),
            ("model='keep'\r\n# standalone note\r\n", "notify = [\r\n '/old/gitcraft', # program\r\n '--agent-event', 'codex',\r\n] # owned inline\r\n", "# profile\r\n[profiles.work]\r\nnotify=['foreign']\r\n"),
            ("# shared header\n", "notify=['/old/gitcraft','--agent-event','codex']", ""),
            ("# shared header\n", "notify=['/old/gitcraft','--agent-event','codex']\n", "\n# footer\n"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("config.toml");
            std::fs::write(&file, format!("{before}{assignment}{after}")).unwrap();
            let expected = format!("{before}{after}");
            uninstall_codex(dir.path().to_str()).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), expected);
            uninstall_codex(dir.path().to_str()).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), expected);
        }
    }

    #[test]
    fn codex_notify_is_set_only_when_free() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("config.toml"), "model = \"o4\"\n\n[profiles.x]\nmodel = \"y\"\n").unwrap();
        install_codex(Some(&config)).unwrap();
        let text = std::fs::read_to_string(dir.path().join("config.toml")).unwrap();
        let document = text.parse::<toml_edit::DocumentMut>().unwrap();
        assert!(document.get("notify").is_some());
        assert_eq!(document["profiles"]["x"]["model"].as_str(), Some("y"));
        assert!(codex_installed(Some(&config)));
        uninstall_codex(Some(&config)).unwrap();
        assert!(!codex_installed(Some(&config)));
        std::fs::write(dir.path().join("config.toml"), "notify = [\"other\"]\n").unwrap();
        assert!(install_codex(Some(&config)).is_err());
    }
}
