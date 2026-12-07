//! Embeds every catalog under `locales/<language>/*.ftl`, so adding a file or a language
//! directory needs no code change. Writes `locales.rs` in `OUT_DIR`:
//! `LOCALES: &[(language, &[(file name, contents)])]`, sorted.

use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    println!("cargo::rerun-if-changed={}", root.display());
    let mut languages: Vec<_> = fs::read_dir(&root).expect("the locales directory").filter_map(Result::ok).filter(|entry| entry.path().is_dir()).collect();
    languages.sort_by_key(|entry| entry.file_name());
    let mut out = String::from("pub(crate) static LOCALES: &[(&str, &[(&str, &str)])] = &[\n");
    for language in languages {
        let directory = language.path();
        println!("cargo::rerun-if-changed={}", directory.display());
        let mut files: Vec<_> = fs::read_dir(&directory).expect("a language directory").filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "ftl")).collect();
        files.sort();
        let name = language.file_name().into_string().expect("a language directory named in UTF-8");
        out.push_str(&format!("    ({name:?}, &[\n"));
        for file in files {
            println!("cargo::rerun-if-changed={}", file.display());
            let file_name = file.file_name().and_then(|name| name.to_str()).expect("a catalog file named in UTF-8");
            // `{:?}` escapes Windows backslashes in the path.
            out.push_str(&format!("        ({file_name:?}, include_str!({:?})),\n", file.display().to_string()));
        }
        out.push_str("    ]),\n");
    }
    out.push_str("];\n");
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("locales.rs");
    fs::write(target, out).expect("writing locales.rs");
}
