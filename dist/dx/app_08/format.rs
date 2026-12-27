pub fn grouped_of(value: i64) -> String {
    let digits = value.abs().to_string();
    let count = digits.len();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = count - index;
        let starts_group = index > 0 && left.is_multiple_of(3);
        if starts_group {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn money_of(cents: i64) -> String {
    let whole = grouped_of(cents / 100);
    let rest = cents.abs() % 100;
    let sign = sign_of(cents);
    format!("{sign}${whole}.{rest:02}")
}

fn sign_of(cents: i64) -> &'static str {
    if cents < 0 {
        return "-";
    }
    ""
}

pub fn count_label_of(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        return format!("1 {one}");
    }
    format!("{count} {many}")
}

pub fn signed_money_of(cents: i64) -> String {
    let text = money_of(cents);
    if cents > 0 {
        return format!("+{text}");
    }
    text
}

pub fn cents_of(text: &str) -> Option<i64> {
    let plain = text.trim().trim_start_matches('$').replace(',', "");
    let mut parts = plain.splitn(2, '.');
    let whole = parts.next()?;
    let rest = parts.next().unwrap_or("");
    let is_whole = !whole.is_empty() && whole.len() <= 7;
    let has_digits = whole.chars().all(|letter| letter.is_ascii_digit());
    let has_rest_digits = rest.chars().all(|letter| letter.is_ascii_digit());
    let is_short_rest = rest.len() <= 2;
    let is_number = is_whole && has_digits && has_rest_digits && is_short_rest;
    if !is_number {
        return None;
    }
    let units: i64 = whole.parse().ok()?;
    let padded = format!("{rest:0<2}");
    let hundredths: i64 = padded.parse().ok()?;
    Some(units * 100 + hundredths)
}

pub fn price_of(cents: i64) -> String {
    let whole = grouped_of(cents / 100);
    let rest = cents.abs() % 100;
    format!("{whole}.{rest:02}")
}

pub fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:+.2}%")
}

pub fn clock_of(minute: u32) -> String {
    let since_midnight = 9 * 60 + minute;
    let hours = since_midnight / 60 % 24;
    let minutes = since_midnight % 60;
    format!("{hours:02}:{minutes:02}")
}
