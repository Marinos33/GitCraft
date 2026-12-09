# Preferences and application files

## Linux

GitCraft follows the [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/):

| Files | Environment variable | Default directory |
| --- | --- | --- |
| `settings.json`, its backup and lock | `XDG_CONFIG_HOME` | `~/.config/gitcraft` |
| `window.json`, `undo/`, `diagnostics.log`, `diagnostics.previous.log` | `XDG_STATE_HOME` | `~/.local/state/gitcraft` |
| New `sample-project`, `sample-origin.git`, and `sample-conflict` repositories | `XDG_DATA_HOME` | `~/.local/share/gitcraft` |
| Live `agent-status/` events and permission replies | `XDG_RUNTIME_DIR` | `$XDG_RUNTIME_DIR/gitcraft` |

The `gitcraft` subdirectory is appended to each base directory. Empty or relative XDG values are ignored. `settings.json` retains its existing format, including profiles, open tabs, commit drafts, and fields saved by other versions.

The runtime directory must belong to the current user and have mode `0700`. When `XDG_RUNTIME_DIR` is unavailable or unsuitable, GitCraft reports the fallback on stderr and uses `gitcraft-runtime-<effective-uid>` under an absolute system temporary directory. An absolute `TMPDIR` is honored; an empty or relative temporary path uses `/tmp`, so different working directories cannot separate the GUI from its hooks. An existing fallback directory with unsuitable ownership, permissions, or type is refused. Old agent states expire after six hours; runtime events are never imported from an earlier installation.

### Upgrading from `~/GitCraft`

On the first normal launch, GitCraft copies its existing preferences and persistent state into the appropriate XDG directories. If `LOCALAPPDATA` was set for an earlier Linux build, that build's `LOCALAPPDATA/GitCraft` directory is the source instead.

Automatic import requires an explicit absolute `LOCALAPPDATA` or `HOME`. An absent, empty, or relative source root does not select the working directory or the old shared temporary `GitCraft` folder. In particular, an empty/relative `LOCALAPPDATA` selects no source even when `HOME` is absolute, because that was the earlier executable's source override. A fresh launch with no eligible source continues with an explicit no-import decision and completion records. Correcting the environment afterward does not retry the import: close GitCraft, inspect the wanted files, and recover them manually into the appropriate XDG destinations.

Source directories and imported files must belong to the current user and must not be writable by group or other users. A group-writable legacy profile may need its permissions corrected first; tests run with umask `0002` set safe fixture permissions and do not relax this policy. Destination directories must belong to the current user; existing group-write permissions on destinations are not changed. Directory aliases are supported, but imported leaf files must be regular files, not symlinks. If neither HOME nor the account database supplies a home and a persistent XDG default is needed, the generated per-user temporary home is created/verified as a private `0700` directory before use.

- Existing destination files take precedence. An existing settings backup also takes precedence when the primary file is missing.
- The primary settings file and its backup are copied together as a recoverable import. The usual settings loader handles a damaged primary and restores a readable backup.
- `egui-window.json`, the earlier native window file, is recognized as well as `window.json`. The existing import from the old web-view release remains available.
- One immutable plan selects the source and expected files for the physical config/state directory pair. Its journal is replicated to both destinations before copying starts. An unfinished plan reserves its endpoints against another initial import, including a different pair sharing one directory. Completion records prevent later launches from resurrecting old files. Already completed destinations retain their independently existing data when deliberately shared with a new endpoint.
- Destination locks are opened first, deduplicated by device/inode, and acquired in a common order for the whole operation. Legacy lock files are not acquired: older GitCraft processes must be closed before import. Hardlinked/bind-mount/aliased destination locks cannot cause the migrator to acquire the same lock twice.
- Directory handles anchor source reads, target writes, and directory enumeration. Identity is obtained from those handles. Changing a source alias during a pass cannot substitute another directory's files; a retry must match the recorded source and required input-file identities. Missing selected inputs leave the transaction pending. Root/undo aliases that still name the same physical directory remain usable.
- Copies and journals are published atomically without replacing existing destination entries, including dangling links. Linux uses `renameat2(RENAME_NOREPLACE)` with a hard-link fallback where needed, then synchronizes the file and directory. A failed import stops startup instead of proceeding with an incomplete profile. If neither selected settings file is a readable JSON object, automatic import stops for recovery.
- Original files are retained. Existing sample repositories also stay in place: saved repository paths, working changes, local remotes, and undo identities remain valid. Opening a new bundled sample uses the XDG data directory.

Close older GitCraft versions before upgrading. Original and migrated files are not synchronized afterward. Newer preference changes must be transferred separately while both versions are closed. The migration does not delete `~/GitCraft` automatically.

To resume a failed import, restore the original source and environment first. If that source is no longer available, selected files were replaced, or an older development build left an unfinished unverified selection record, keep the application closed, archive the affected incomplete destination directory, and recover into a fresh destination from one verified profile. Fully completed development profiles remain usable; their old selection records do not block a new neighboring destination. Keep archives for comparison rather than combining a primary and backup from different profiles.

Preference quarantine/recovery uses the same interprocess lock as writers and rereads the pair after locking. A failed recovery preserves both files and disables persistence of startup defaults. GUI reloads bound lock waits, keep their current document while recovery is busy, and schedule a retry. Secondary launches forward through the existing Craft IPC runtime before touching their unused profile. A new primary reserves its role first and publishes its server only after migration and initial preference loading.

The protocol covers interrupted imports and cooperating concurrent launches of the new version. Keep selected source files quiescent and the config/state destination directories and migration metadata stable during a pending import; arbitrary in-place writes by another process, active use of an older executable, and external removal/recreation of incomplete destinations require manual recovery. It does not introduce a merge protocol for simultaneous Git actions on one repository.

### Undo and switching versions

Each Linux `undo/` directory has a persistent random owner in `.store-id`, bound to the backing directory's device/inode. Restarts, aliases, and a normal rename retain that owner. A new backing directory or independent copy/restoration gets a new owner even when the pathname or copied ID file is unchanged. Saving one store's history therefore cannot release another store's object pins. A live store verifies its identity before save/prune and writes through its held directory handle. Invalid/unreadable identity or history is reported in Activity Log and never falls back to a shared namespace or overwrites the preserved file with an empty history; fix the storage and reopen GitCraft. In-memory Undo can remain available during a persistence failure.

Legacy and development path-hashed namespaces are retained until explicitly retired. A JSON history copy alone is not a backup of its Git objects. In the new build, Undo and Redo also check the recorded tag object atomically before deleting a tag; a replacement tag is retained.

Preserved pre-upgrade Undo files are an archive, not a validated rollback history: the repository can change after they were copied. An older executable does not gain the new replay checks. Before downgrading, close both versions and archive both active Undo directories (`~/GitCraft/undo` and `$XDG_STATE_HOME/gitcraft/undo`, defaulting to `~/.local/state/gitcraft/undo`) outside their active locations. Start the chosen version with empty Undo/Redo histories. Do the same before returning to the newer version after using the older one. Keep the archives for inspection; do not restore a stale snapshot as live Undo history. Use `LOCALAPPDATA/GitCraft/undo` instead of `~/GitCraft/undo` if that was the earlier Linux build's location.

#### Permanently retiring legacy object pins

Archiving an Undo JSON file does not remove its Git refs. Legacy refs deliberately retain recovery objects while an older owner or its archived history is still needed. After permanently retiring a particular pre-XDG history, its pins can be retired explicitly, per repository:

1. Ensure every still-active XDG profile/worktree has successfully saved its imported Undo/Redo history through normal use. A save publishes its required object pins before retiring any of its own obsolete pins. Merely opening a repository does not do this. If any active history has not been saved and verified, keep the legacy pins.
2. Close all GitCraft versions and other Git writers. Make a repository backup that includes the complete Git directory and the internal refs, and keep the corresponding history metadata.
3. Inspect the refs and their full object IDs:

   ```sh
   git for-each-ref --format='%(refname) %(objectname)' refs/gitcraft/undo/
   ```

   Legacy pins have the form `refs/gitcraft/undo/<repository-key>/<object-id>`; XDG pins include an additional `xdg-<storage-key>` component. Verify that the objects still needed by each active imported history have its XDG pins. Select only legacy refs belonging to the permanently retired history. Retain refs belonging to any supported legacy owner or archive whose recovery objects are still wanted.

   A legacy ref names a repository key and an object ID, not an owner, so several retained histories (an archived copy, another profile, an older executable) can share one ref. The ref list alone cannot show that overlap. For each history you intend to keep, read its record (`gitcraft-undo-<repository-key>.json`, in the archive or in that profile's `undo/` directory) and list the object IDs it mentions. Delete a legacy ref only when no history you are keeping lists its object ID. To map an XDG namespace to its profile, read the token in that profile's `undo/.store-id` (`$XDG_STATE_HOME/gitcraft/undo/.store-id`) and match it to the `xdg-<token>` component of the ref. Confirm every needed object ID has a ref under that token before retiring anything; if one is missing, that profile has not saved yet, so keep the legacy ref.
4. For each selected legacy ref, set `legacy_ref` and `expected_oid` to the exact full values from the inventory, then remove only that ref:

   ```sh
   : "${legacy_ref:?Set the full legacy ref from the inventory}" "${expected_oid:?Set its full object ID}"
   git update-ref --no-deref -d "$legacy_ref" "$expected_oid"
   ```

   Stop on an error and recheck the inventory; the expected object ID prevents deleting a ref changed since inspection. Do not delete the parent namespace or any XDG/other owner's refs. Objects that are no longer reachable become eligible for Git's normal garbage collection; objects retained by active XDG or supported legacy owners remain available. This explicit retirement is not part of automatic startup migration.

### Agent hooks after a side-by-side upgrade

An in-place executable update keeps installed hook commands pointing at the updated program. A separate old executable continues writing to its old location. Open the desired GitCraft build and use **Preferences > External Tools > Live Status Hooks > Set up** for Claude Code and Codex after a side-by-side upgrade or downgrade. The new build checks the executable in its installed hook commands, so a stale command is shown as **Not set up** and can be rebound without removing unrelated hooks or settings. Claude commands sharing an entry retain their sibling commands and metadata. Codex setup/removal owns only the top-level GitCraft `notify` value; profile notifications, standalone comments, and other settings are preserved, and invalid TOML is left untouched. Removal uses parser spans to retain the original surrounding bytes, including CRLF and a BOM. The GUI and hook processes must still receive the same runtime environment.

For an isolated profile, unset `LOCALAPPDATA` (an absolute value is chosen as the legacy source before `HOME`), set `HOME`, all three persistent XDG variables, and a private `XDG_RUNTIME_DIR` before starting the built executable with `--new-window`. Give agent hooks the same environment. Merely overriding `HOME` does not isolate an inherited absolute XDG path.

## Windows and macOS

These platforms retain their existing layout: `LOCALAPPDATA/GitCraft` when `LOCALAPPDATA` is set, otherwise `HOME/GitCraft` (with the existing temporary-directory fallback). Linux's XDG migration is not run on these platforms.
