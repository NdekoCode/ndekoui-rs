const HALF: u8 = 5;
const NINE: u8 = 9;
const POINT: char = '.';
const EXPONENT: char = 'e';

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Decimal {
    digits: Vec<u8>,
    point: i32,
}

impl Decimal {
    fn zero() -> Self {
        Self {
            digits: Vec::new(),
            point: 0,
        }
    }

    pub(super) fn of_magnitude(value: f64) -> Self {
        let magnitude = value.abs();
        let text = magnitude.to_string();
        let shortest = Self::parse(&text);
        if shortest.is_zero() {
            return shortest;
        }
        let precision = shortest.digits.len() - 1;
        let even_text = format!("{magnitude:.precision$e}");
        let even = Self::parse_scientific(&even_text);
        let is_other = even != shortest;
        let read_back = even_text.parse::<f64>();
        let reads_back = read_back == Ok(magnitude);
        let takes_even = is_other && reads_back;
        if takes_even {
            return even;
        }
        shortest
    }

    fn parse_scientific(text: &str) -> Self {
        let Some((mantissa, exponent_text)) = text.split_once(EXPONENT) else {
            return Self::parse(text);
        };
        let Ok(exponent) = exponent_text.parse::<i32>() else {
            return Self::parse(mantissa);
        };
        let mut digits = Vec::new();
        push_digits(&mut digits, mantissa);
        let point = exponent + 1;
        Self::normalized(digits, point)
    }

    fn parse(text: &str) -> Self {
        let (integer, fraction) = halves_of(text);
        let mut digits = Vec::new();
        push_digits(&mut digits, integer);
        push_digits(&mut digits, fraction);
        let point = integer.len() as i32;
        Self::normalized(digits, point)
    }

    fn normalized(mut digits: Vec<u8>, point: i32) -> Self {
        drop_trailing_zeros(&mut digits);
        let leading = leading_zeros_of(&digits);
        let kept = digits.split_off(leading);
        if kept.is_empty() {
            return Self::zero();
        }
        let shift = leading as i32;
        let moved_point = point - shift;
        Self {
            digits: kept,
            point: moved_point,
        }
    }

    pub(super) fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    pub(super) fn magnitude(&self) -> i32 {
        if self.is_zero() {
            return 0;
        }
        self.point - 1
    }

    pub(super) fn shifted(&self, places: i32) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let point = self.point + places;
        Self {
            digits: self.digits.clone(),
            point,
        }
    }

    pub(super) fn rounded_at(&self, magnitude: i32) -> Self {
        let kept = self.point - magnitude;
        let length = self.digits.len() as i32;
        let is_exact = kept >= length;
        if is_exact {
            return self.clone();
        }
        let is_below_half = kept < 0;
        if is_below_half {
            return Self::zero();
        }
        let kept_count = kept as usize;
        let first_dropped = self.digits[kept_count];
        let mut digits = self.digits[..kept_count].to_vec();
        let rounds_up = first_dropped >= HALF;
        if !rounds_up {
            return Self::normalized(digits, self.point);
        }
        let is_carried_past_first = carry_into(&mut digits);
        if is_carried_past_first {
            let point = self.point + 1;
            return Self {
                digits: vec![1],
                point,
            };
        }
        Self::normalized(digits, self.point)
    }

    pub(super) fn integer_text(&self) -> String {
        let mut text = String::new();
        for index in 0..self.point {
            let digit = self.digit_at(index);
            let character = character_of(digit);
            text.push(character);
        }
        text
    }

    pub(super) fn fraction_text(&self) -> String {
        let mut text = String::new();
        let length = self.digits.len() as i32;
        for index in self.point..length {
            let digit = self.digit_at(index);
            let character = character_of(digit);
            text.push(character);
        }
        text
    }

    fn digit_at(&self, index: i32) -> u8 {
        let Ok(position) = usize::try_from(index) else {
            return 0;
        };
        let Some(digit) = self.digits.get(position) else {
            return 0;
        };
        *digit
    }
}

fn halves_of(text: &str) -> (&str, &str) {
    let Some(halves) = text.split_once(POINT) else {
        return (text, "");
    };
    halves
}

fn push_digits(digits: &mut Vec<u8>, text: &str) {
    for character in text.chars() {
        let Some(value) = character.to_digit(10) else {
            continue;
        };
        let digit = value as u8;
        digits.push(digit);
    }
}

fn drop_trailing_zeros(digits: &mut Vec<u8>) {
    while digits.last() == Some(&0) {
        digits.pop();
    }
}

fn leading_zeros_of(digits: &[u8]) -> usize {
    let mut count = 0;
    for digit in digits {
        if *digit != 0 {
            break;
        }
        count += 1;
    }
    count
}

fn carry_into(digits: &mut Vec<u8>) -> bool {
    while let Some(last) = digits.pop() {
        let is_nine = last == NINE;
        if !is_nine {
            let raised = last + 1;
            digits.push(raised);
            return false;
        }
    }
    true
}

fn character_of(digit: u8) -> char {
    let code = b'0' + digit;
    char::from(code)
}
