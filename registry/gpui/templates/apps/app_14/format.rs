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
