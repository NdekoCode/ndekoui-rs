//! CSS lengths and numbers, `calc()` included, as Rust expressions.

use super::context::Context;
use super::text::{argument, as_f32, call, float, split_outside};

const REM: f32 = 16.0;
/// Width of a digit in the system font, for the `ch` unit.
const DIGIT: f32 = 0.6;
const NEAR: f32 = 0.0005;

/// A Rust expression. A lazy one reads `vars`, so it runs when the element is laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub code: String,
    pub lazy: bool,
}

impl Expr {
    pub fn now(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            lazy: false,
        }
    }

    pub fn lazy(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            lazy: true,
        }
    }
}

/// A sum: a share of the parent, pixels, rems, and what only Rust knows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Length {
    pub share: f32,
    pub px: f32,
    pub rem: f32,
    /// More shares, as `f32` expressions.
    shares: Vec<String>,
    /// More pixels, as `Pixels` expressions.
    pixels: Vec<String>,
    /// The whole value is this expression, of a type the caller chose.
    given: Option<String>,
    pub auto: bool,
    lazy: bool,
}

impl Length {
    pub fn rem(rem: f32) -> Self {
        Self {
            rem,
            ..Self::default()
        }
    }

    pub fn px(px: f32) -> Self {
        Self {
            px,
            ..Self::default()
        }
    }

    pub fn share(share: f32) -> Self {
        Self {
            share,
            ..Self::default()
        }
    }

    pub fn auto() -> Self {
        Self {
            auto: true,
            ..Self::default()
        }
    }

    fn pixels(expr: Expr) -> Self {
        Self {
            pixels: vec![expr.code],
            lazy: expr.lazy,
            ..Self::default()
        }
    }

    pub fn negated(self) -> Self {
        self.times(-1.0)
    }

    fn times(mut self, factor: f32) -> Self {
        let is_whole = factor == 1.0;
        if is_whole {
            return self;
        }
        self.share *= factor;
        self.px *= factor;
        self.rem *= factor;
        for code in self.shares.iter_mut().chain(self.pixels.iter_mut()) {
            *code = scaled(code, factor);
        }
        self.given = self.given.map(|code| scaled(&code, factor));
        self
    }

    fn plus(mut self, other: Self) -> Option<Self> {
        let is_opaque = self.given.is_some() || other.given.is_some();
        let is_auto = self.auto || other.auto;
        if is_opaque || is_auto {
            return None;
        }
        self.share += other.share;
        self.px += other.px;
        self.rem += other.rem;
        self.shares.extend(other.shares);
        self.pixels.extend(other.pixels);
        self.lazy = self.lazy || other.lazy;
        Some(self)
    }

    fn has_share(&self) -> bool {
        self.share != 0.0 || !self.shares.is_empty()
    }

    fn has_pixels(&self) -> bool {
        self.px != 0.0 || self.rem != 0.0 || !self.pixels.is_empty()
    }

    /// A share and pixels together: GPUI has no such length.
    pub fn is_mixed(&self) -> bool {
        self.has_share() && self.has_pixels()
    }

    /// The share alone, as an `f32`.
    pub fn share_code(&self) -> Expr {
        let mut terms = self.shares.clone();
        let is_needed = self.share != 0.0 || terms.is_empty();
        if is_needed {
            terms.insert(0, float(self.share));
        }
        Expr {
            code: sum(&terms),
            lazy: self.lazy,
        }
    }

    /// The absolute part alone: `Pixels` or `Rems`.
    pub fn absolute_code(&self) -> Expr {
        let is_plain = self.pixels.is_empty();
        let only_rem = self.px == 0.0 && self.rem != 0.0;
        if is_plain && only_rem {
            return Expr::now(format!("rems({})", float(self.rem)));
        }
        self.pixels_code()
    }

    /// The absolute part as `Pixels`, for the settings that take nothing else.
    pub fn pixels_code(&self) -> Expr {
        let mut terms = self.pixels.clone();
        let fixed = self.px + self.rem * REM;
        let is_needed = fixed != 0.0 || terms.is_empty();
        if is_needed {
            terms.push(format!("px({})", float(fixed)));
        }
        Expr {
            code: sum(&terms),
            lazy: self.lazy,
        }
    }

    /// The value for a setter that takes any length. None when it is mixed.
    pub fn code(&self) -> Option<Expr> {
        if self.auto {
            return Some(Expr::now("auto()"));
        }
        if let Some(code) = &self.given {
            return Some(Expr::now(code.clone()));
        }
        if self.is_mixed() {
            return None;
        }
        if self.has_share() {
            let share = self.share_code();
            return Some(Expr {
                code: format!("relative({})", share.code),
                lazy: share.lazy,
            });
        }
        Some(self.absolute_code())
    }

    /// GPUI's own name for this length, as in `w_3p5`: the end of the method and its sign.
    pub fn suffix(&self) -> Option<(bool, &'static str)> {
        if self.auto {
            return Some((false, "auto"));
        }
        let is_free = self.given.is_some() || !self.shares.is_empty() || !self.pixels.is_empty();
        if is_free || self.is_mixed() {
            return None;
        }
        let (table, value): (&[(f32, &str)], f32) = if self.share != 0.0 {
            (&SHARES, self.share)
        } else if self.px != 0.0 && self.rem == 0.0 {
            (&[(1.0, "px")], self.px)
        } else if self.px == 0.0 {
            (&REMS, self.rem)
        } else {
            return None;
        };
        let is_negative = value < 0.0;
        let size = value.abs();
        let found = table.iter().find(|(known, _)| (known - size).abs() < NEAR);
        found.map(|(_, name)| (is_negative, *name))
    }
}

const REMS: [(f32, &str); 28] = [
    (0.0, "0"),
    (0.125, "0p5"),
    (0.25, "1"),
    (0.375, "1p5"),
    (0.5, "2"),
    (0.625, "2p5"),
    (0.75, "3"),
    (0.875, "3p5"),
    (1.0, "4"),
    (1.25, "5"),
    (1.5, "6"),
    (1.75, "7"),
    (2.0, "8"),
    (2.25, "9"),
    (2.5, "10"),
    (2.75, "11"),
    (3.0, "12"),
    (4.0, "16"),
    (5.0, "20"),
    (6.0, "24"),
    (8.0, "32"),
    (10.0, "40"),
    (12.0, "48"),
    (14.0, "56"),
    (16.0, "64"),
    (18.0, "72"),
    (20.0, "80"),
    (24.0, "96"),
];

const SHARES: [(f32, &str); 12] = [
    (1.0, "full"),
    (0.5, "1_2"),
    (1.0 / 3.0, "1_3"),
    (2.0 / 3.0, "2_3"),
    (0.25, "1_4"),
    (0.75, "3_4"),
    (0.2, "1_5"),
    (0.4, "2_5"),
    (0.6, "3_5"),
    (0.8, "4_5"),
    (1.0 / 6.0, "1_6"),
    (5.0 / 6.0, "5_6"),
];

fn sum(terms: &[String]) -> String {
    terms.join(" + ")
}

fn scaled(code: &str, factor: f32) -> String {
    let is_sum = code.contains(' ');
    let code = if is_sum {
        format!("({code})")
    } else {
        code.to_string()
    };
    let is_turned = factor == -1.0;
    if is_turned {
        return format!("-{code}");
    }
    format!("{code} * {}", float(factor))
}

/// A number, a length, or a variable whose nature depends on what surrounds it.
#[derive(Clone, Debug)]
enum Value {
    Number(Number),
    Length(Length),
    Variable {
        name: String,
        fallback: Option<String>,
    },
}

#[derive(Clone, Debug)]
struct Number {
    known: Option<f32>,
    expr: Expr,
}

impl Number {
    fn known(value: f32) -> Self {
        Self {
            known: Some(value),
            expr: Expr::now(float(value)),
        }
    }

    fn free(expr: Expr) -> Self {
        Self { known: None, expr }
    }
}

impl Value {
    fn number(self) -> Option<Number> {
        match self {
            Self::Number(number) => Some(number),
            Self::Length(_) => None,
            Self::Variable { name, fallback } => {
                let code = match fallback {
                    Some(value) => {
                        let value: f32 = value.trim().parse().ok()?;
                        format!("vars.number_or(\"{name}\", {})", float(value))
                    }
                    None => format!("vars.number(\"{name}\")"),
                };
                Some(Number::free(Expr::lazy(code)))
            }
        }
    }

    fn length(self, context: &Context) -> Option<Length> {
        match self {
            Self::Length(length) => Some(length),
            Self::Number(number) => {
                let is_zero = number.known == Some(0.0);
                is_zero.then(Length::default)
            }
            Self::Variable { name, fallback } => {
                let code = match fallback {
                    Some(value) => {
                        let fallback = parse_length(&value, context)?.pixels_code();
                        format!("vars.px_or(\"{name}\", {})", fallback.code)
                    }
                    None => format!("vars.px(\"{name}\")"),
                };
                Some(Length::pixels(Expr::lazy(code)))
            }
        }
    }

    fn is_number(&self) -> bool {
        matches!(self, Self::Number(_))
    }

    fn is_length(&self) -> bool {
        matches!(self, Self::Length(_))
    }
}

/// Reads a length: `12px`, `50%`, `calc(100% - 1rem)`, `min(20rem, 100vw)`, `{size}px`.
pub fn parse_length(text: &str, context: &Context) -> Option<Length> {
    let text = text.trim();
    let is_auto = matches!(text, "auto" | "none");
    if is_auto {
        return Some(Length::auto());
    }
    if let Some(expression) = argument(text) {
        return Some(Length {
            given: Some(expression.to_string()),
            ..Length::default()
        });
    }
    value(text, context)?.length(context)
}

/// Reads a number that has no unit, `{opacity}` included.
pub fn parse_number(text: &str, context: &Context) -> Option<Expr> {
    let text = text.trim();
    if let Some(expression) = argument(text) {
        return Some(Expr::now(as_f32(expression)));
    }
    let number = value(text, context)?.number()?;
    Some(number.expr)
}

fn value(text: &str, context: &Context) -> Option<Value> {
    let tokens = tokens(text)?;
    let mut reader = Reader {
        tokens: &tokens,
        place: 0,
        context,
    };
    let value = reader.sum()?;
    let is_whole = reader.place == tokens.len();
    is_whole.then_some(value)
}

/// Cuts a sum into operands and operators. An operator needs spaces around it for `+` and `-`.
fn tokens(text: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let characters: Vec<char> = text.chars().collect();
    for (index, character) in characters.iter().copied().enumerate() {
        match character {
            '(' | '{' => depth += 1,
            ')' | '}' => depth -= 1,
            _ => {}
        }
        let is_inside = depth > 0;
        if is_inside {
            current.push(character);
            continue;
        }
        let ends_operand = is_operand(&current);
        let is_sign = matches!(character, '+' | '-');
        let is_operator = matches!(character, '*' | '/') || (is_sign && ends_operand);
        if is_operator {
            push(&mut tokens, &mut current);
            tokens.push(character.to_string());
            continue;
        }
        if character == ' ' {
            push(&mut tokens, &mut current);
            continue;
        }
        let is_lone_sign = is_sign && characters.get(index + 1) == Some(&' ');
        if is_lone_sign {
            tokens.push(character.to_string());
            continue;
        }
        current.push(character);
    }
    push(&mut tokens, &mut current);
    let is_filled = !tokens.is_empty();
    (is_filled && depth == 0).then_some(tokens)
}

fn push(tokens: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        tokens.push(std::mem::take(current));
    }
}

/// True once the text so far is a finished number, unit or call.
fn is_operand(current: &str) -> bool {
    let last = current.chars().last();
    last.is_some_and(|character| {
        character.is_ascii_alphanumeric() || matches!(character, ')' | '%' | '}')
    })
}

struct Reader<'a> {
    tokens: &'a [String],
    place: usize,
    context: &'a Context<'a>,
}

impl Reader<'_> {
    fn next_is(&mut self, operators: [&str; 2]) -> Option<String> {
        let token = self.tokens.get(self.place)?;
        if !operators.contains(&token.as_str()) {
            return None;
        }
        self.place += 1;
        Some(token.clone())
    }

    fn sum(&mut self) -> Option<Value> {
        let mut left = self.product()?;
        while let Some(operator) = self.next_is(["+", "-"]) {
            let right = self.product()?;
            let is_minus = operator == "-";
            left = add(left, right, is_minus, self.context)?;
        }
        Some(left)
    }

    fn product(&mut self) -> Option<Value> {
        let mut left = self.operand()?;
        while let Some(operator) = self.next_is(["*", "/"]) {
            let right = self.operand()?;
            let is_division = operator == "/";
            left = if is_division {
                divide(left, right, self.context)?
            } else {
                multiply(left, right, self.context)?
            };
        }
        Some(left)
    }

    fn operand(&mut self) -> Option<Value> {
        let token = self.tokens.get(self.place)?;
        self.place += 1;
        operand(token, self.context)
    }
}

fn add(left: Value, right: Value, is_minus: bool, context: &Context) -> Option<Value> {
    let are_numbers = left.is_number() || right.is_number();
    let has_length = left.is_length() || right.is_length();
    if are_numbers && !has_length {
        let left = left.number()?;
        let right = right.number()?;
        return Some(Value::Number(add_numbers(&left, &right, is_minus)));
    }
    let left = left.length(context)?;
    let mut right = right.length(context)?;
    if is_minus {
        right = right.negated();
    }
    left.plus(right).map(Value::Length)
}

fn add_numbers(left: &Number, right: &Number, is_minus: bool) -> Number {
    if let (Some(a), Some(b)) = (left.known, right.known) {
        let total = if is_minus { a - b } else { a + b };
        return Number::known(total);
    }
    let sign = if is_minus { "-" } else { "+" };
    Number::free(Expr {
        code: format!("({} {sign} {})", left.expr.code, right.expr.code),
        lazy: left.expr.lazy || right.expr.lazy,
    })
}

fn multiply(left: Value, right: Value, context: &Context) -> Option<Value> {
    let is_turned = !left.is_length() && right.is_length();
    let (length, number) = if is_turned {
        (right, left)
    } else {
        (left, right)
    };
    let both_numbers = length.is_number() && !number.is_length();
    if both_numbers {
        let a = length.number()?;
        let b = number.number()?;
        return Some(Value::Number(multiply_numbers(&a, &b)));
    }
    let length = length.length(context)?;
    let number = number.number()?;
    stretch(length, &number, "*").map(Value::Length)
}

fn multiply_numbers(a: &Number, b: &Number) -> Number {
    if let (Some(a), Some(b)) = (a.known, b.known) {
        return Number::known(a * b);
    }
    Number::free(Expr {
        code: format!("{} * {}", a.expr.code, b.expr.code),
        lazy: a.expr.lazy || b.expr.lazy,
    })
}

fn divide(left: Value, right: Value, context: &Context) -> Option<Value> {
    let divisor = right.number()?;
    if left.is_number() {
        let left = left.number()?;
        if let (Some(a), Some(b)) = (left.known, divisor.known) {
            return Some(Value::Number(Number::known(a / b)));
        }
        return Some(Value::Number(Number::free(Expr {
            code: format!("{} / {}", left.expr.code, divisor.expr.code),
            lazy: left.expr.lazy || divisor.expr.lazy,
        })));
    }
    let length = left.length(context)?;
    stretch(length, &divisor, "/").map(Value::Length)
}

fn stretch(length: Length, number: &Number, operator: &str) -> Option<Length> {
    if let Some(known) = number.known {
        let is_division = operator == "/";
        let factor = if is_division { 1.0 / known } else { known };
        return Some(length.times(factor));
    }
    if length.has_share() {
        return None;
    }
    let pixels = length.pixels_code();
    let is_sum = pixels.code.contains(" + ");
    let code = if is_sum {
        format!("({})", pixels.code)
    } else {
        pixels.code
    };
    Some(Length::pixels(Expr {
        code: format!("{code} {operator} {}", number.expr.code),
        lazy: pixels.lazy || number.expr.lazy,
    }))
}

fn operand(token: &str, context: &Context) -> Option<Value> {
    if let Some(inner) = token.strip_prefix('-') {
        let is_call = inner.contains('(') || inner.starts_with('{');
        if is_call {
            let minus = Value::Number(Number::known(-1.0));
            return multiply(operand(inner, context)?, minus, context);
        }
    }
    if let Some((name, arguments)) = call(token) {
        return function(name, arguments, context);
    }
    if token.starts_with('{') {
        return with_argument(token);
    }
    unit(token)
}

fn function(name: &str, arguments: &str, context: &Context) -> Option<Value> {
    match name {
        "" | "calc" => value(arguments, context),
        "env" => Some(Value::Length(Length::default())),
        "var" => variable(arguments, context),
        "min" | "max" => bound(name, arguments, context),
        "clamp" => {
            let parts = split_outside(arguments, ',');
            let [low, middle, high] = parts.as_slice() else {
                return None;
            };
            let raised = format!("max({low}, {middle})");
            bound("min", &format!("{raised}, {high}"), context)
        }
        _ => None,
    }
}

fn variable(arguments: &str, context: &Context) -> Option<Value> {
    let mut parts = arguments.splitn(2, ',');
    let name = parts.next()?.trim().strip_prefix("--")?;
    let fallback = parts.next().map(str::to_string);
    if let Some(expr) = context.theme_length(name) {
        return Some(Value::Length(Length::pixels(expr)));
    }
    Some(Value::Variable {
        name: name.to_string(),
        fallback,
    })
}

fn bound(name: &str, arguments: &str, context: &Context) -> Option<Value> {
    let mut code = String::new();
    let mut lazy = false;
    for part in split_outside(arguments, ',') {
        let length = parse_length(part, context)?;
        if length.has_share() {
            return None;
        }
        let pixels = length.pixels_code();
        lazy = lazy || pixels.lazy;
        let is_first = code.is_empty();
        if is_first {
            let is_sum = pixels.code.contains(' ');
            code = if is_sum {
                format!("({})", pixels.code)
            } else {
                pixels.code
            };
            continue;
        }
        code = format!("{code}.{name}({})", pixels.code);
    }
    Some(Value::Length(Length::pixels(Expr { code, lazy })))
}

/// `{percent}%`, `{size}px`, `{size}`.
fn with_argument(token: &str) -> Option<Value> {
    let close = token.find('}')?;
    let expression = argument(&token[..=close])?;
    let number = as_f32(expression);
    let unit = &token[close + 1..];
    let length = match unit {
        "" => return Some(Value::Number(Number::free(Expr::now(number)))),
        "ms" | "deg" => return Some(Value::Number(Number::free(Expr::now(number)))),
        "s" => {
            let number = format!("{number} * 1000.0");
            return Some(Value::Number(Number::free(Expr::now(number))));
        }
        "%" => Length {
            shares: vec![format!("{number} / 100.0")],
            ..Length::default()
        },
        "px" => Length::pixels(Expr::now(format!("px({number})"))),
        "rem" => Length::pixels(Expr::now(format!("px({number} * {})", float(REM)))),
        "em" => Length::pixels(Expr::lazy(format!("vars.em({number})"))),
        "cqw" => Length::pixels(Expr::lazy(format!("vars.cqw({number})"))),
        "vw" => Length::pixels(Expr::now(format!("vw({number})"))),
        "vh" | "dvh" | "svh" => Length::pixels(Expr::now(format!("vh({number})"))),
        _ => return None,
    };
    Some(Value::Length(length))
}

fn unit(token: &str) -> Option<Value> {
    let end = token
        .find(|character: char| character.is_ascii_alphabetic() || character == '%')
        .unwrap_or(token.len());
    let number: f32 = token[..end].parse().ok()?;
    let length = match &token[end..] {
        "" | "deg" | "ms" => return Some(Value::Number(Number::known(number))),
        "s" => return Some(Value::Number(Number::known(number * 1000.0))),
        "px" => Length::px(number),
        "rem" => Length::rem(number),
        "%" => Length::share(number / 100.0),
        "em" => Length::pixels(Expr::lazy(format!("vars.em({})", float(number)))),
        "ch" => Length::pixels(Expr::lazy(format!("vars.em({})", float(number * DIGIT)))),
        "lh" => Length::pixels(Expr::lazy(format!("vars.lh({})", float(number)))),
        "cqw" | "cqi" => Length::pixels(Expr::lazy(format!("vars.cqw({})", float(number)))),
        "vw" | "dvw" => Length::pixels(Expr::now(format!("vw({})", float(number)))),
        "vh" | "dvh" | "svh" | "lvh" => Length::pixels(Expr::now(format!("vh({})", float(number)))),
        _ => return None,
    };
    Some(Value::Length(length))
}
