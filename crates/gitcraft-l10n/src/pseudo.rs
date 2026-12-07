//! The pseudo language: English with accented letters and doubled vowels. Text that went
//! through a catalog looks like "Ƥüüšĥ"; text that didn't stays plain. Doubling the vowels
//! makes the text about a third longer, as many translations are, so cut-off labels show.
//! Values put into a message (a branch name, a count) are left alone.

use std::borrow::Cow;

pub(crate) fn transform(text: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len() * 2);
    for c in text.chars() {
        let accented = accent(c);
        out.push(accented);
        if matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u') {
            out.push(accented);
        }
    }
    Cow::Owned(out)
}

fn accent(c: char) -> char {
    const PLAIN: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ACCENTED: &str = "ȧƀçđéƒĝĥíĵķŀɱñöƥɋřšŧüṽŵẋýžȦƁÇĐÉƑĜĤÍĴĶĿṀÑÖƤɊŘŠŦÜṼŴẊÝŽ";
    PLAIN.chars().position(|plain| plain == c).and_then(|i| ACCENTED.chars().nth(i)).unwrap_or(c)
}

#[cfg(test)]
mod tests {
    #[test]
    fn letters_are_accented_and_vowels_doubled() {
        assert_eq!(super::transform("Push 2 files"), "Ƥüüšĥ 2 ƒííŀééš");
        assert_eq!(super::transform("—…"), "—…");
    }
}
