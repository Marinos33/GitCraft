//! `gitcraft --git-credential get <service>`: the Git credential helper GitCraft hands to Git for
//! hosting services you are signed in to. It prints the user name and token for that service and
//! does nothing else, so tokens never need to be placed in a Git process's environment.

use std::io::{Read, Write};

pub fn run(operation: &str, service: &str) {
    let mut input = String::new();
    // Git sends what it knows about the address; a malformed or oversized request gets no answer.
    if std::io::stdin().take(64 * 1024).read_to_string(&mut input).is_err() {
        return;
    }
    let login = if operation == "get" {
        if let Some(config) = crate::settings::Store::open().hosting_config() {
            gitcraft_core::hosting::set_config(config);
        }
        gitcraft_core::hosting::git_login(service)
    } else {
        None
    };
    let reply = gitcraft_core::git::credential_reply(operation, &input, login);
    let _ = std::io::stdout().write_all(reply.as_bytes());
}
