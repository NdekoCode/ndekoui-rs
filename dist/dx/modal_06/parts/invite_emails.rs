/// What sending does to an address: a new invitation, the e-mail again for
/// a pending one, nothing for a member or a typo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AddressState {
    New,
    Pending,
    Member,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddressEntry {
    pub email: String,
    pub state: AddressState,
}

/// The glyph an address chip shows before the address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressGlyph {
    Clock,
    User,
    AlertCircle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddressLook {
    pub color: &'static str,
    pub icon: Option<AddressGlyph>,
    pub hint: &'static str,
}

/// The addresses of the team, and the ones invited already.
pub struct AddressContext<'a> {
    pub member_emails: &'a [&'a str],
    pub pending_emails: &'a [&'a str],
}

const PUNCTUATION_SEPARATORS: &str = ",;<>\"'()";

pub fn look_of(state: AddressState) -> AddressLook {
    match state {
        AddressState::New => AddressLook {
            color: "var(--muted-foreground)",
            icon: None,
            hint: "",
        },
        AddressState::Pending => AddressLook {
            color: "var(--warning)",
            icon: Some(AddressGlyph::Clock),
            hint: "Already invited: they get the e-mail again",
        },
        AddressState::Member => AddressLook {
            color: "var(--muted-foreground)",
            icon: Some(AddressGlyph::User),
            hint: "Already in the team: not invited again",
        },
        AddressState::Invalid => AddressLook {
            color: "var(--destructive)",
            icon: Some(AddressGlyph::AlertCircle),
            hint: "Not a valid e-mail address",
        },
    }
}

/// The characters JavaScript's `\s` matches.
fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn is_separator(character: char) -> bool {
    let is_space = is_js_space(character);
    let is_punctuation = PUNCTUATION_SEPARATORS.contains(character);
    is_space || is_punctuation
}

/// Whether `value` reads as an e-mail address: no spaces, one `@`, and a
/// dot inside the part after it.
pub fn is_email(value: &str) -> bool {
    let has_space = value.chars().any(is_js_space);
    if has_space {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    let dots = domain
        .char_indices()
        .filter(|(_, character)| *character == '.');
    let mut inner_dots = dots.map(|(index, _)| index);
    let last_index = domain.len().saturating_sub(1);
    inner_dots.any(|index| index > 0 && index < last_index)
}

fn normalize_address(value: &str) -> String {
    let trimmed = value.trim_matches(is_js_space);
    trimmed.to_lowercase()
}

/// The addresses in what was typed or pasted, without repeats. When the
/// text holds an address, the words around it are names copied from a mail
/// client and are left out.
pub fn split_addresses(text: &str) -> Vec<String> {
    let tokens = text.split(is_separator);
    let holds_an_address = text.contains('@');
    let mut addresses: Vec<String> = Vec::new();
    for token in tokens {
        let address = normalize_address(token);
        let is_empty = address.is_empty();
        let is_name_around = holds_an_address && !address.contains('@');
        let is_repeat = addresses.contains(&address);
        if is_empty || is_name_around || is_repeat {
            continue;
        }
        addresses.push(address);
    }
    addresses
}

pub fn merge_addresses(current: &[String], added: &[String]) -> Vec<String> {
    let mut merged = current.to_vec();
    for address in added {
        if !merged.contains(address) {
            merged.push(address.clone());
        }
    }
    merged
}

pub fn state_of_address(email: &str, context: &AddressContext) -> AddressState {
    if !is_email(email) {
        return AddressState::Invalid;
    }
    if context.member_emails.contains(&email) {
        return AddressState::Member;
    }
    if context.pending_emails.contains(&email) {
        return AddressState::Pending;
    }
    AddressState::New
}

pub fn is_sendable(state: AddressState) -> bool {
    let is_new = state == AddressState::New;
    let is_pending = state == AddressState::Pending;
    is_new || is_pending
}

pub fn count_of(entries: &[AddressEntry], state: AddressState) -> usize {
    let matching = entries.iter().filter(|entry| entry.state == state);
    matching.count()
}
