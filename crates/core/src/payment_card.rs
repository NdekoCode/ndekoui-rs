mod images;

use crate::date::CalendarDate;

const ENTER: &str = "Enter";
const BACKSPACE: &str = "Backspace";
const MOST_CHARACTERS: usize = 4;
const NUMBER_GROUP: usize = 4;
const DATE_PART: usize = 2;
const AMERICAN_EXPRESS_GROUPS: [usize; 3] = [4, 6, 5];
const DATE_SEPARATOR: &str = " / ";
const CENTURY: &str = "20";
const FIRST_MONTH: &str = "01";
const LAST_MONTH: &str = "12";

pub const EMPTY_CARD_NUMBER: &str = "Enter a card number";
pub const EMPTY_EXPIRY_DATE: &str = "Enter an expiry date";
pub const INVALID_CARD_NUMBER: &str = "Card number is invalid";
pub const INVALID_EXPIRY_DATE: &str = "Expiry date is invalid";
pub const MONTH_OUT_OF_RANGE: &str = "Expiry month must be between 01 and 12";
pub const YEAR_OUT_OF_RANGE: &str = "Expiry year cannot be in the past";
pub const DATE_OUT_OF_RANGE: &str = "Expiry date cannot be in the past";

pub const FIELD_TYPE: &str = "tel";

pub const CARD_IMAGE_HEIGHT: &str = "1em";
pub const CARD_IMAGE_VIEW_BOX: &str = "0 0 24 16";
pub const CARD_IMAGE_IMAGES: &str = "[object Object]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldAttributes {
    pub aria_label: &'static str,
    pub autocomplete: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub placeholder: &'static str,
}

pub const CARD_NUMBER_FIELD: FieldAttributes = FieldAttributes {
    aria_label: "Card number",
    autocomplete: "cc-number",
    id: "cardNumber",
    name: "cardNumber",
    placeholder: "Card number",
};

pub const EXPIRY_DATE_FIELD: FieldAttributes = FieldAttributes {
    aria_label: "Expiry date in format MM YY",
    autocomplete: "cc-exp",
    id: "expiryDate",
    name: "expiryDate",
    placeholder: "MM/YY",
};

pub const CVC_FIELD: FieldAttributes = FieldAttributes {
    aria_label: "CVC",
    autocomplete: "cc-csc",
    id: "cvc",
    name: "cvc",
    placeholder: "CVC",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardType {
    Visa,
    Mastercard,
    AmericanExpress,
    DinersClub,
    Discover,
    Jcb,
    UnionPay,
    Maestro,
    Elo,
    Hipercard,
    Troy,
}

const CARD_TYPES: [CardType; 11] = [
    CardType::Visa,
    CardType::Mastercard,
    CardType::AmericanExpress,
    CardType::DinersClub,
    CardType::Discover,
    CardType::Jcb,
    CardType::UnionPay,
    CardType::Maestro,
    CardType::Elo,
    CardType::Hipercard,
    CardType::Troy,
];

#[derive(Clone, Copy)]
enum Start {
    Exact(&'static str),
    Range(&'static str, &'static str),
    OtherThan(&'static str, char),
    NotBefore(&'static str, &'static str),
}

const VISA_STARTS: &[Start] = &[Start::Exact("4")];

const MASTERCARD_STARTS: &[Start] = &[
    Start::Range("51", "55"),
    Start::Exact("677189"),
    Start::Range("2221", "2229"),
    Start::Range("2300", "2699"),
    Start::Range("2700", "2719"),
    Start::Exact("2720"),
];

const AMERICAN_EXPRESS_STARTS: &[Start] = &[Start::Exact("34"), Start::Exact("37")];

const DINERS_CLUB_STARTS: &[Start] = &[
    Start::Exact("36"),
    Start::Exact("38"),
    Start::Range("300", "305"),
];

const DISCOVER_STARTS: &[Start] = &[
    Start::Exact("6011"),
    Start::Exact("65"),
    Start::Range("644", "649"),
    Start::Exact("622"),
];

const JCB_STARTS: &[Start] = &[Start::Exact("35")];

const UNION_PAY_STARTS: &[Start] = &[Start::Exact("62")];

const MAESTRO_STARTS: &[Start] = &[
    Start::Exact("5018"),
    Start::Exact("5020"),
    Start::Exact("5038"),
    Start::Exact("6304"),
    Start::Exact("6703"),
    Start::Exact("6708"),
    Start::Exact("6759"),
    Start::Range("6761", "6763"),
];

const ELO_STARTS: &[Start] = &[
    Start::Range("401178", "401179"),
    Start::Exact("431274"),
    Start::Exact("438935"),
    Start::Exact("451416"),
    Start::Exact("457393"),
    Start::Range("457631", "457632"),
    Start::Exact("504175"),
    Start::Exact("506699"),
    Start::Range("506700", "506779"),
    Start::Exact("509000"),
    Start::Exact("627780"),
    Start::Exact("636297"),
    Start::Exact("636368"),
    Start::OtherThan("65003", '4'),
    Start::Range("650040", "650049"),
    Start::Range("650050", "650051"),
    Start::Range("650405", "650409"),
    Start::Range("650430", "650439"),
    Start::Range("650485", "650499"),
    Start::Range("650500", "650538"),
    Start::Range("650920", "650978"),
    Start::Exact("650541"),
    Start::Exact("650700"),
    Start::Exact("650720"),
    Start::Exact("650901"),
    Start::Exact("651652"),
    Start::Exact("655000"),
    Start::Exact("655021"),
];

const HIPERCARD_STARTS: &[Start] = &[
    Start::Exact("384100"),
    Start::Exact("384140"),
    Start::Exact("384160"),
    Start::Exact("606282"),
    Start::Exact("637095"),
    Start::Exact("637568"),
    Start::NotBefore("60", "11"),
];

const TROY_STARTS: &[Start] = &[Start::Exact("9792")];

impl CardType {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Visa => "Visa",
            Self::Mastercard => "Mastercard",
            Self::AmericanExpress => "American Express",
            Self::DinersClub => "Diners Club",
            Self::Discover => "Discover",
            Self::Jcb => "JCB",
            Self::UnionPay => "UnionPay",
            Self::Maestro => "Maestro",
            Self::Elo => "Elo",
            Self::Hipercard => "Hipercard",
            Self::Troy => "Troy",
        }
    }

    pub fn code_name(self) -> &'static str {
        match self {
            Self::Mastercard | Self::Maestro | Self::Hipercard => "CVC",
            Self::AmericanExpress | Self::Discover => "CID",
            Self::UnionPay => "CVN",
            Self::Elo => "CVE",
            Self::Visa | Self::DinersClub | Self::Jcb | Self::Troy => "CVV",
        }
    }

    pub fn code_length(self) -> usize {
        if self == Self::AmericanExpress {
            return 4;
        }
        3
    }

    pub fn image(self) -> &'static str {
        match self {
            Self::Visa => images::VISA,
            Self::Mastercard => images::MASTERCARD,
            Self::AmericanExpress => images::AMERICAN_EXPRESS,
            Self::DinersClub => images::DINERS_CLUB,
            Self::Discover => images::DISCOVER,
            Self::Jcb => images::JCB,
            Self::UnionPay => images::UNION_PAY,
            Self::Hipercard => images::HIPERCARD,
            Self::Troy => images::TROY,
            Self::Maestro | Self::Elo => images::PLACEHOLDER,
        }
    }

    fn lengths(self) -> &'static [usize] {
        match self {
            Self::Visa => &[16, 18, 19],
            Self::DinersClub => &[14, 16, 19],
            Self::Discover => &[16, 19],
            Self::Jcb => &[16, 17, 18, 19],
            Self::UnionPay => &[14, 15, 16, 17, 18, 19],
            Self::Maestro => &[12, 13, 14, 15, 16, 17, 18, 19],
            Self::AmericanExpress => &[15],
            Self::Mastercard | Self::Elo | Self::Hipercard | Self::Troy => &[16],
        }
    }

    fn starts(self) -> &'static [Start] {
        match self {
            Self::Visa => VISA_STARTS,
            Self::Mastercard => MASTERCARD_STARTS,
            Self::AmericanExpress => AMERICAN_EXPRESS_STARTS,
            Self::DinersClub => DINERS_CLUB_STARTS,
            Self::Discover => DISCOVER_STARTS,
            Self::Jcb => JCB_STARTS,
            Self::UnionPay => UNION_PAY_STARTS,
            Self::Maestro => MAESTRO_STARTS,
            Self::Elo => ELO_STARTS,
            Self::Hipercard => HIPERCARD_STARTS,
            Self::Troy => TROY_STARTS,
        }
    }

    fn is_start_of(self, value: &str) -> bool {
        let starts = self.starts();
        starts.iter().any(|start| start.is_start_of(value))
    }
}

impl Start {
    fn is_start_of(self, value: &str) -> bool {
        match self {
            Self::Exact(prefix) => value.starts_with(prefix),
            Self::Range(low, high) => starts_in_range(value, low, high),
            Self::OtherThan(prefix, refused) => is_followed_by_other(value, prefix, refused),
            Self::NotBefore(prefix, refused) => is_not_before(value, prefix, refused),
        }
    }
}

fn starts_in_range(value: &str, low: &str, high: &str) -> bool {
    let width = low.len();
    let Some(head) = value.get(..width) else {
        return false;
    };
    let is_digits = head.bytes().all(|byte| byte.is_ascii_digit());
    if !is_digits {
        return false;
    }
    let is_above_low = head >= low;
    let is_below_high = head <= high;
    is_above_low && is_below_high
}

fn is_followed_by_other(value: &str, prefix: &str, refused: char) -> bool {
    let Some(rest) = value.strip_prefix(prefix) else {
        return false;
    };
    let next = rest.chars().next();
    next.is_some_and(|next| next != refused)
}

fn is_not_before(value: &str, prefix: &str, refused: &str) -> bool {
    let Some(rest) = value.strip_prefix(prefix) else {
        return false;
    };
    !rest.starts_with(refused)
}

pub fn card_type_of(value: &str) -> Option<CardType> {
    CARD_TYPES.into_iter().find(|card| card.is_start_of(value))
}

pub fn cvc_placeholder_of(card: Option<CardType>) -> &'static str {
    let Some(card) = card else {
        return CVC_FIELD.placeholder;
    };
    card.code_name()
}

pub fn without_whitespace(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn js_length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

fn is_numeric(key: &str) -> bool {
    key.bytes().all(|byte| byte.is_ascii_digit())
}

fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

fn close_group(groups: &mut Vec<String>, current: &mut String) {
    if current.is_empty() {
        return;
    }
    let group = std::mem::take(current);
    groups.push(group);
}

fn digit_groups_of(text: &str, size: usize) -> Vec<String> {
    let mut groups = Vec::new();
    let mut current = String::new();
    for character in text.chars() {
        let is_digit = character.is_ascii_digit();
        if !is_digit {
            close_group(&mut groups, &mut current);
            continue;
        }
        current.push(character);
        let is_full = current.len() == size;
        if is_full {
            close_group(&mut groups, &mut current);
        }
    }
    close_group(&mut groups, &mut current);
    groups
}

fn first_digit_run_of(text: &str) -> &str {
    let start = text.find(|character: char| character.is_ascii_digit());
    let Some(start) = start else {
        return "";
    };
    let from_start = &text[start..];
    let end = from_start.find(|character: char| !character.is_ascii_digit());
    let length = end.unwrap_or(from_start.len());
    &from_start[..length]
}

fn american_express_groups_of(card_number: &str) -> String {
    let joined = card_number.replace(' ', "");
    let mut rest = first_digit_run_of(&joined);
    if rest.is_empty() {
        return card_number.to_string();
    }
    let mut groups = Vec::new();
    for size in AMERICAN_EXPRESS_GROUPS {
        let end = size.min(rest.len());
        let (group, after) = rest.split_at(end);
        if !group.is_empty() {
            groups.push(group);
        }
        rest = after;
    }
    groups.join(" ")
}

pub fn format_card_number(card_number: &str) -> String {
    let card = card_type_of(card_number);
    let Some(card) = card else {
        return digits_of(card_number);
    };
    if card == CardType::AmericanExpress {
        return american_express_groups_of(card_number);
    }
    let groups = digit_groups_of(card_number, NUMBER_GROUP);
    groups.join(" ")
}

pub fn caret_after_format(formatted: &str, caret: usize) -> usize {
    let Some(before) = caret.checked_sub(1) else {
        return caret;
    };
    let units: Vec<u16> = formatted.encode_utf16().collect();
    let previous = units.get(before);
    let space = u16::from(b' ');
    let is_after_space = previous == Some(&space);
    if is_after_space {
        return caret + 1;
    }
    caret
}

fn is_lone_late_digit(text: &str) -> bool {
    let bytes = text.as_bytes();
    let is_one = bytes.len() == 1;
    let is_late = bytes
        .first()
        .is_some_and(|byte| (b'2'..=b'9').contains(byte));
    is_one && is_late
}

fn is_past_twelve(text: &str) -> bool {
    let is_two = js_length_of(text) == 2;
    let is_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let is_pair = is_two && is_digits;
    if !is_pair {
        return false;
    }
    let number = text.parse::<u32>();
    number.is_ok_and(|number| number > 12)
}

fn month_split_of(digits: &str) -> String {
    let (head, tail) = digits.split_at(1);
    format!("0{head}/{tail}")
}

fn is_one_and_separator(text: &str) -> bool {
    let is_slash = text == "1/";
    let is_dash = text == "1-";
    is_slash || is_dash
}

fn month_and_year_of(parts: &[String]) -> String {
    let digits = parts.concat();
    let length = digits.len();
    let has_both = length >= 4;
    if !has_both {
        return DATE_SEPARATOR.to_string();
    }
    let month = &digits[..2];
    let year_start = length - 2;
    let year = &digits[year_start..];
    format!("{month}{DATE_SEPARATOR}{year}")
}

pub fn format_expiry(value: &str, inserts_text: bool) -> String {
    let previous = value.replace(DATE_SEPARATOR, "/");
    if previous.is_empty() {
        return String::new();
    }
    let mut expiry = previous.clone();
    if is_lone_late_digit(&expiry) {
        expiry = format!("0{expiry}");
    }
    if is_past_twelve(&previous) {
        expiry = month_split_of(&previous);
    }
    if is_one_and_separator(&expiry) {
        return format!("01{DATE_SEPARATOR}");
    }
    let parts = digit_groups_of(&expiry, DATE_PART);
    let part_count = parts.len();
    if part_count == 1 {
        let part = &parts[0];
        let has_separator = previous.contains('/');
        let removes_separator = !inserts_text && has_separator;
        if removes_separator {
            return part.clone();
        }
        let is_month = part.len() == DATE_PART;
        if is_month {
            return format!("{part}{DATE_SEPARATOR}");
        }
    }
    if part_count > 2 {
        return month_and_year_of(&parts);
    }
    parts.join(DATE_SEPARATOR)
}

fn has_reached_max_length(card_number: &str) -> bool {
    let Some(card) = card_type_of(card_number) else {
        return false;
    };
    let lengths = card.lengths();
    let Some(&longest) = lengths.last() else {
        return false;
    };
    let length = js_length_of(card_number);
    length >= longest
}

pub fn refuses_card_number_key(key: &str, value: &str) -> bool {
    if key == ENTER {
        return false;
    }
    let is_digit = is_numeric(key);
    let card_number = without_whitespace(value);
    let is_full = has_reached_max_length(&card_number);
    !is_digit || is_full
}

pub fn refuses_expiry_date_key(key: &str, value: &str) -> bool {
    if key == ENTER {
        return false;
    }
    let is_digit = is_numeric(key);
    let expiry_date = value.replacen(DATE_SEPARATOR, "", 1);
    let length = js_length_of(&expiry_date);
    let is_full = length >= MOST_CHARACTERS;
    !is_digit || is_full
}

pub fn refuses_cvc_key(key: &str, value: &str, card: Option<CardType>) -> bool {
    if key == ENTER {
        return false;
    }
    let is_digit = is_numeric(key);
    let cvc = value.replacen(DATE_SEPARATOR, "", 1);
    let length = js_length_of(&cvc);
    let is_card_code_full = card.is_some_and(|card| length >= card.code_length());
    let is_full = length >= MOST_CHARACTERS;
    !is_digit || is_card_code_full || is_full
}

pub fn steps_back(key: &str, value: &str) -> bool {
    let is_backspace = key == BACKSPACE;
    let is_empty = value.is_empty();
    is_backspace && is_empty
}

fn luhn_value_of(digit: u32, is_doubled: bool) -> u32 {
    if !is_doubled {
        return digit;
    }
    let doubled = digit * 2;
    if doubled > 9 {
        let units = doubled % 10;
        return units + 1;
    }
    doubled
}

fn passes_luhn(card_number: &str) -> bool {
    let mut sum = 0;
    for (index, character) in card_number.chars().rev().enumerate() {
        let Some(digit) = character.to_digit(10) else {
            return false;
        };
        let is_doubled = index % 2 == 1;
        let value = luhn_value_of(digit, is_doubled);
        sum += value;
    }
    sum % 10 == 0
}

pub fn card_number_error(card_number: &str) -> Option<&'static str> {
    if card_number.is_empty() {
        return Some(EMPTY_CARD_NUMBER);
    }
    let raw = without_whitespace(card_number);
    let Some(card) = card_type_of(&raw) else {
        return Some(INVALID_CARD_NUMBER);
    };
    let length = js_length_of(&raw);
    let has_length = card.lengths().contains(&length);
    if !has_length {
        return Some(INVALID_CARD_NUMBER);
    }
    let is_valid = passes_luhn(&raw);
    if !is_valid {
        return Some(INVALID_CARD_NUMBER);
    }
    None
}

fn leading_number_of(text: &str) -> Option<i32> {
    let end = text.find(|character: char| !character.is_ascii_digit());
    let length = end.unwrap_or(text.len());
    let digits = &text[..length];
    digits.parse().ok()
}

pub fn expiry_date_error(expiry_date: &str, today: CalendarDate) -> Option<&'static str> {
    if expiry_date.is_empty() {
        return Some(EMPTY_EXPIRY_DATE);
    }
    let without_separator = expiry_date.replacen(DATE_SEPARATOR, "", 1);
    let raw = without_separator.replacen('/', "", 1);
    let has_four = raw.len() == 4;
    let is_ascii = raw.is_ascii();
    let is_complete = has_four && is_ascii;
    if !is_complete {
        return Some(INVALID_EXPIRY_DATE);
    }
    let (month, year_digits) = raw.split_at(2);
    let is_month = starts_in_range(month, FIRST_MONTH, LAST_MONTH);
    if !is_month {
        return Some(MONTH_OUT_OF_RANGE);
    }
    let year_text = format!("{CENTURY}{year_digits}");
    let Some(year) = leading_number_of(&year_text) else {
        return Some(YEAR_OUT_OF_RANGE);
    };
    let this_year = today.year();
    if year < this_year {
        return Some(YEAR_OUT_OF_RANGE);
    }
    let Some(month_number) = leading_number_of(month) else {
        return Some(MONTH_OUT_OF_RANGE);
    };
    let this_month = today.month();
    let is_this_year = year == this_year;
    let is_past_month = u32::try_from(month_number).is_ok_and(|month| month < this_month);
    let has_ended = is_this_year && is_past_month;
    if has_ended {
        return Some(DATE_OUT_OF_RANGE);
    }
    None
}
