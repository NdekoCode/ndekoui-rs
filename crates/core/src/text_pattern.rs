//! The text patterns ndekoui's files write as regular expressions, as plain
//! tests: the translator turns `EMAIL_PATTERN.test(text)` into
//! `is_email_shaped(text)`, with no regular expression engine in the page.

/// Whether `character` is one JavaScript's `\s` matches: the Unicode white
/// space and the line terminators, with U+FEFF and without U+0085, which is
/// where `\s` differs from `char::is_whitespace`.
fn is_script_space(character: char) -> bool {
    let is_byte_order_mark = character == '\u{feff}';
    if is_byte_order_mark {
        return true;
    }
    let is_next_line = character == '\u{85}';
    if is_next_line {
        return false;
    }
    character.is_whitespace()
}

/// Whether `character` belongs to `[^\s@]`.
fn is_plain(character: char) -> bool {
    let is_space = is_script_space(character);
    let is_at = character == '@';
    !is_space && !is_at
}

/// Whether `text` is one or more plain characters.
fn is_plain_run(text: &str) -> bool {
    let is_filled = !text.is_empty();
    let is_all_plain = text.chars().all(is_plain);
    is_filled && is_all_plain
}

/// Whether a dot of `domain` has a character before it and one after it,
/// as `[^\s@]+\.[^\s@]+` needs once the domain is known to be plain.
fn has_inner_dot(domain: &str) -> bool {
    let count = domain.chars().count();
    for (index, character) in domain.chars().enumerate() {
        let is_dot = character == '.';
        let has_before = index > 0;
        let has_after = index + 1 < count;
        let splits = is_dot && has_before && has_after;
        if splits {
            return true;
        }
    }
    false
}

/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(text)`: one `@` between two runs
/// without spaces, the second holding a dot with a character on each side.
/// The shape ndekoui's forms ask of an email address before they send it.
pub fn is_email_shaped(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let is_local_plain = is_plain_run(local);
    let is_domain_plain = is_plain_run(domain);
    if !is_local_plain || !is_domain_plain {
        return false;
    }
    has_inner_dot(domain)
}

#[cfg(test)]
mod tests {
    use super::is_email_shaped;

    #[test]
    fn accepts_an_address() {
        assert!(is_email_shaped("amara.n@example.com"));
        assert!(is_email_shaped("a@b.c"));
        assert!(is_email_shaped("a@b.c.d"));
    }

    #[test]
    fn accepts_a_dot_followed_by_dots() {
        // `[^\s@]+` takes the second dot after the first.
        assert!(is_email_shaped("a@b.."));
    }

    #[test]
    fn refuses_missing_parts() {
        assert!(!is_email_shaped(""));
        assert!(!is_email_shaped("amara"));
        assert!(!is_email_shaped("@example.com"));
        assert!(!is_email_shaped("amara@"));
        assert!(!is_email_shaped("amara@example"));
    }

    #[test]
    fn refuses_a_dot_at_an_edge_of_the_domain() {
        assert!(!is_email_shaped("a@.com"));
        assert!(!is_email_shaped("a@com."));
        assert!(!is_email_shaped("a@."));
    }

    #[test]
    fn refuses_a_second_at() {
        assert!(!is_email_shaped("a@b@c.d"));
    }

    #[test]
    fn refuses_script_spaces() {
        assert!(!is_email_shaped("a b@c.d"));
        assert!(!is_email_shaped(" a@b.c"));
        assert!(!is_email_shaped("a@b.c\n"));
        assert!(!is_email_shaped("a@b.c\u{a0}"));
        assert!(!is_email_shaped("a@b.c\u{feff}"));
    }

    #[test]
    fn keeps_next_line_as_javascript_does() {
        // U+0085 is white space for Rust, not for `\s`.
        assert!(is_email_shaped("a\u{85}@b.c"));
    }
}
