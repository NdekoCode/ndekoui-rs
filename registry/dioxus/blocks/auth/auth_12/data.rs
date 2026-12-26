pub const PRODUCT_NAME: &str = "Paperkite";

pub const INVITE_HOST: &str = "paperkite.example/join";

pub const JOIN_MS: u64 = 1000;

pub const FIRST_PLACE: u32 = 214;

pub const PLACES_PER_INVITE: u32 = 40;

pub const INVITE_LIMIT: usize = 5;

pub fn place_of(invite_count: usize) -> u32 {
    let mut place = FIRST_PLACE;
    for _ in 0..invite_count {
        place = place.saturating_sub(PLACES_PER_INVITE);
    }
    place.max(1)
}

pub fn progress_of(place: u32) -> u32 {
    let moved = FIRST_PLACE - place;
    let share = moved * 100 / FIRST_PLACE;
    share.max(4)
}

pub fn invites_line_of(count: usize) -> String {
    let left = INVITE_LIMIT - count;
    if left == 0 {
        return "All your invitations are used".to_string();
    }
    if left == 1 {
        return "1 invitation left".to_string();
    }
    format!("{left} invitations left")
}

pub fn invite_link_of(email: &str) -> String {
    let local = email.trim().split('@').next().unwrap_or_default();
    let kept: String = local
        .to_lowercase()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect();
    format!("{INVITE_HOST}/{kept}")
}
