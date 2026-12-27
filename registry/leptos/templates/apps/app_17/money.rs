pub fn money_of(cents: i64) -> String {
    let whole = grouped(cents / 100);
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn grouped(whole: i64) -> String {
    let thousands = whole / 1_000;
    let rest = whole % 1_000;
    if thousands == 0 {
        return rest.to_string();
    }
    format!("{thousands},{rest:03}")
}

pub fn plain_of(cents: i64) -> String {
    let whole = cents / 100;
    let rest = cents % 100;
    format!("{whole}.{rest:02}")
}

fn is_digits(text: &str) -> bool {
    text.chars().all(|letter| letter.is_ascii_digit())
}

pub fn cents_of(text: &str) -> Option<i64> {
    let text = text.trim().replace(['$', ','], "");
    let (whole, rest) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let has_right_length = rest.len() <= 2 && whole.len() <= 7;
    let is_number = is_digits(whole) && is_digits(rest) && !whole.is_empty();
    if !has_right_length || !is_number {
        return None;
    }
    let whole = whole.parse::<i64>().ok()?;
    let rest = format!("{rest:0<2}").parse::<i64>().ok()?;
    Some(whole * 100 + rest)
}
