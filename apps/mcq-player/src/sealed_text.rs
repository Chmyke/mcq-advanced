//! Sealed files as text, for where files travel badly (a phone, a school messaging system): a
//! copy to paste into a message, a paper carried whole by its link.
//!
//! A copy reads `MCQ Advanced · <name>` then `[[<base 64>]]`. The brackets say where it starts
//! and ends, so mail programs may wrap it, quote it or put a class's worth in one page.

use crate::b64;

const OPEN: &str = "[[";
const CLOSE: &str = "]]";
/// A link longer than this is cut by some messaging systems: the file is the safe way then.
pub const MAX_LINK: usize = 16_000;

pub fn wrap(name: &str, sealed: &[u8]) -> String {
    format!(
        "MCQ Advanced · {name}\n{OPEN}{}{CLOSE}\n",
        b64::encode(sealed)
    )
}

/// True when a text holds a copy: "[[", then a copy's first letters in base 64.
pub fn holds(text: &str) -> bool {
    let joined: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '>')
        .collect();
    joined.contains("[[TUNRU")
}

/// Every sealed file a text holds, in order; what is damaged between its brackets comes back as
/// `None`, so the teacher is told one is missing.
pub fn find(text: &str) -> Vec<Option<Vec<u8>>> {
    text.split(OPEN)
        .skip(1)
        .map(|rest| {
            let (inside, _) = rest.split_once(CLOSE)?;
            // Line breaks and the ">" of quoted mail, wherever they fell.
            let clean: String = inside
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
                .collect();
            b64::decode(&clean).filter(|bytes| !bytes.is_empty())
        })
        .collect()
}

/// The player's address with the whole package after `#p=`, or `None` when it would be too long
/// to travel. What follows `#` stays in the browser: no server receives the paper.
pub fn paper_link(player: &str, package: &[u8]) -> Option<String> {
    let text: String = b64::encode(package)
        .chars()
        .filter(|c| *c != '=')
        .map(|c| match c {
            '+' => '-',
            '/' => '_',
            c => c,
        })
        .collect();
    let link = format!("{player}#p={text}");
    (link.len() <= MAX_LINK).then_some(link)
}

/// The package of a link's `p`, as `paper_link` wrote it.
pub fn from_link(text: &str) -> Option<Vec<u8>> {
    let mut plain: String = text
        .chars()
        .map(|c| match c {
            '-' | ' ' => '+',
            '_' => '/',
            c => c,
        })
        .collect();
    while !plain.len().is_multiple_of(4) {
        plain.push('=');
    }
    b64::decode(&plain).filter(|bytes| !bytes.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(n: usize) -> Vec<u8> {
        (0..n).map(|k| (k * 7 % 256) as u8).collect()
    }

    #[test]
    fn a_link_carries_a_paper_whatever_its_length() {
        for n in 1..70 {
            let link = paper_link("https://example.org/player/", &bytes(n)).expect("short");
            let (_, text) = link.split_once("#p=").expect("a fragment");
            assert!(!text.contains(['+', '/', '=']), "{text}");
            assert_eq!(from_link(text), Some(bytes(n)));
        }
        assert_eq!(paper_link("https://example.org/", &bytes(MAX_LINK)), None);
    }

    #[test]
    fn copies_come_back_from_mail_wrapped_quoted_and_mixed() {
        let one = wrap("Léa", &bytes(300));
        let wrapped: String = one
            .chars()
            .collect::<Vec<_>>()
            .chunks(60)
            .map(|line| format!("> {}\r\n", line.iter().collect::<String>()))
            .collect();
        let page = format!("Bonjour,\n{wrapped}\nMerci\n{}", wrap("Tom", &bytes(5)));
        assert_eq!(find(&page), [Some(bytes(300)), Some(bytes(5))]);
    }

    #[test]
    fn a_copy_cut_short_is_told_as_missing() {
        let cut = wrap("Léa", &bytes(300));
        assert_eq!(find(&cut[..80]), [None]);
        assert!(find("no copy here").is_empty());
    }
}
