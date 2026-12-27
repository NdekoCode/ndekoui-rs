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

pub const UNIT: i64 = 10_000;

pub fn amount_of(units: i64) -> String {
    let whole = grouped_of(units / UNIT);
    let rest = units.abs() % UNIT;
    if rest == 0 {
        return whole;
    }
    let digits = format!("{rest:04}");
    let shown = digits.trim_end_matches('0');
    format!("{whole}.{shown}")
}

pub fn units_of(text: &str) -> Option<i64> {
    let plain = text.trim().replace(',', "");
    let mut parts = plain.splitn(2, '.');
    let whole = parts.next()?;
    let rest = parts.next().unwrap_or("");
    let is_whole = !whole.is_empty() && whole.len() <= 9;
    let has_digits = whole.chars().all(|letter| letter.is_ascii_digit());
    let has_rest_digits = rest.chars().all(|letter| letter.is_ascii_digit());
    let is_short_rest = rest.len() <= 4;
    let is_number = is_whole && has_digits && has_rest_digits && is_short_rest;
    if !is_number {
        return None;
    }
    let units: i64 = whole.parse().ok()?;
    let padded = format!("{rest:0<4}");
    let fraction: i64 = padded.parse().ok()?;
    Some(units * UNIT + fraction)
}

pub fn worth_of(units: i64, cents: i64) -> i64 {
    let product = i128::from(units) * i128::from(cents);
    let worth = product / i128::from(UNIT);
    worth as i64
}

pub fn change_of(basis_points: i64) -> String {
    let percent = basis_points as f64 / 100.0;
    format!("{percent:+.2}%")
}

pub fn short_address_of(address: &str) -> String {
    let is_short = address.len() < 14 || !address.is_ascii();
    if is_short {
        return address.to_string();
    }
    let start = &address[..7];
    let end = &address[address.len() - 5..];
    format!("{start}...{end}")
}
