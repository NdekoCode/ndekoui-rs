/// A space, a comma or a semicolon separates addresses.
fn is_separator(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_comma = character == ',';
    let is_semicolon = character == ';';
    is_space || is_comma || is_semicolon
}

/// A space, a comma or a semicolon ends an address as it is typed.
pub fn ends_an_address(value: &str) -> bool {
    let last = value.chars().next_back();
    last.is_some_and(is_separator)
}

/// One @ with something before it, and a dot inside what follows. Read by
/// hand, piece by piece, so a long pasted text can never make the check
/// slow.
fn is_email(text: &str) -> bool {
    let Some(at) = text.find('@') else {
        return false;
    };
    let last_at = text.rfind('@');
    let has_one_at = at > 0 && last_at == Some(at);
    if !has_one_at {
        return false;
    }
    let domain = &text[at + 1..];
    let Some(dot) = domain.rfind('.') else {
        return false;
    };
    let last_place = domain.len() - 1;
    dot > 0 && dot < last_place
}

pub struct Committed {
    pub invites: Vec<String>,
    /// What could not be read as an address stays in the box.
    pub draft: String,
    pub error: Option<String>,
}

fn not_an_address_line_of(rejected: &[String]) -> String {
    let first = rejected.first();
    let first = first.map_or("", String::as_str);
    if rejected.len() == 1 {
        return format!("{first} is not an email address");
    }
    let others = rejected.len() - 1;
    format!("{first} and {others} more are not email addresses")
}

/// Turns what the address box holds into addresses: several can be pasted
/// at once, separated by spaces, commas or semicolons. One that is already
/// invited is not added twice.
pub fn committed_invites(current: &[String], draft: &str) -> Committed {
    let pieces = draft.split(is_separator);
    let typed = pieces.filter(|piece| !piece.is_empty());
    let mut invites = current.to_vec();
    let mut rejected = Vec::new();
    for piece in typed {
        let address = piece.to_lowercase();
        if !is_email(&address) {
            rejected.push(piece.to_string());
            continue;
        }
        if !invites.contains(&address) {
            invites.push(address);
        }
    }
    if rejected.is_empty() {
        return Committed {
            invites,
            draft: String::new(),
            error: None,
        };
    }
    let error = not_an_address_line_of(&rejected);
    Committed {
        invites,
        draft: rejected.join(" "),
        error: Some(error),
    }
}
