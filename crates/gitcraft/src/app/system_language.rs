//! The languages the system's interface is set to, most preferred first, as BCP 47 or POSIX
//! tags (`zh-Hant-TW`, `en-US`, `zh_CN.UTF-8`). They choose the CJK face drawn first when the
//! interface language doesn't (see `fonts.rs`).

use std::sync::OnceLock;

/// The system's list, read once: GitCraft doesn't follow a change made while it runs.
pub(crate) fn preferred() -> &'static [String] {
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    LIST.get_or_init(read)
}

/// Windows' display languages for this user, in their order in Settings.
#[cfg(windows)]
fn read() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut length) = (0u32, 0u32);
    // With no buffer, Windows reports the length it needs in UTF-16 units: the names, each
    // ending in NUL, and a final NUL.
    let sized = unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut length) };
    if sized == 0 || length == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0u16; length as usize];
    // The buffer holds `length` units, the size Windows asked for.
    let read = unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer.as_mut_ptr(), &mut length) };
    if read == 0 {
        return Vec::new();
    }
    buffer.split(|&unit| unit == 0).filter(|name| !name.is_empty()).filter_map(|name| String::from_utf16(name).ok()).collect()
}

/// The Preferred Languages in macOS's Language & Region settings. Apps opened from the Finder
/// get no `LANG`, so the environment can't tell.
#[cfg(target_os = "macos")]
fn read() -> Vec<String> {
    objc2_foundation::NSLocale::preferredLanguages().iter().map(|tag| tag.to_string()).collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn read() -> Vec<String> {
    from_environment(|key| std::env::var(key).ok())
}

/// The message languages a gettext program would use: `LC_ALL`, else `LC_MESSAGES`, else
/// `LANG` gives the locale, and GNU's `LANGUAGE` list comes before it unless the locale is `C`.
#[cfg(any(test, not(any(windows, target_os = "macos"))))]
fn from_environment(var: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let set = |key: &str| var(key).filter(|value| !value.is_empty());
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(set);
    let plain = |tag: &str| matches!(tag.split(['.', '@']).next(), Some("C" | "POSIX"));
    let mut tags = Vec::new();
    if let Some(locale) = locale.as_deref().filter(|locale| !plain(locale)) {
        if let Some(list) = set("LANGUAGE") {
            tags.extend(list.split(':').filter(|tag| !tag.is_empty() && !plain(tag)).map(str::to_owned));
        }
        tags.push(locale.to_owned());
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::from_environment;

    fn environment(pairs: &[(&str, &str)]) -> Vec<String> {
        from_environment(|key| pairs.iter().find(|(name, _)| *name == key).map(|(_, value)| (*value).to_owned()))
    }

    #[test]
    fn the_environment_lists_languages_in_gettext_order() {
        assert_eq!(environment(&[("LANG", "zh_TW.UTF-8")]), ["zh_TW.UTF-8"]);
        assert_eq!(environment(&[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "ja_JP.UTF-8")]), ["ja_JP.UTF-8"]);
        assert_eq!(environment(&[("LC_MESSAGES", "ja_JP.UTF-8"), ("LC_ALL", "ko_KR.UTF-8")]), ["ko_KR.UTF-8"]);
        assert_eq!(environment(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "zh_CN:en_US")]), ["zh_CN", "en_US", "en_US.UTF-8"]);
        assert_eq!(environment(&[("LANG", "en_US.UTF-8"), ("LC_ALL", "")]), ["en_US.UTF-8"]);
    }

    #[test]
    fn the_c_locale_names_no_language() {
        assert!(environment(&[]).is_empty());
        assert!(environment(&[("LANG", "C.UTF-8"), ("LANGUAGE", "zh_CN")]).is_empty());
        assert!(environment(&[("LC_ALL", "POSIX")]).is_empty());
        assert_eq!(environment(&[("LANG", "de_DE.UTF-8"), ("LANGUAGE", "C:zh_TW")]), ["zh_TW", "de_DE.UTF-8"]);
    }
}
