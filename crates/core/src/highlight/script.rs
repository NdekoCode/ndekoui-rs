//! TypeScript and JavaScript, with JSX where the language allows it: the
//! scopes of the TextMate grammar Shiki reads, coloured as the GitHub
//! themes paint them.

use super::{Piece, Tone, is_inline_space, quoted_end, run_end};

const KEYWORDS: [&str; 52] = [
    "import",
    "export",
    "from",
    "as",
    "const",
    "let",
    "var",
    "function",
    "return",
    "if",
    "else",
    "for",
    "while",
    "do",
    "switch",
    "case",
    "default",
    "break",
    "continue",
    "new",
    "class",
    "extends",
    "implements",
    "interface",
    "type",
    "enum",
    "async",
    "await",
    "throw",
    "try",
    "catch",
    "finally",
    "in",
    "of",
    "instanceof",
    "typeof",
    "void",
    "delete",
    "yield",
    "static",
    "public",
    "private",
    "protected",
    "readonly",
    "abstract",
    "declare",
    "namespace",
    "keyof",
    "satisfies",
    "get",
    "set",
    "constructor",
];

const LANGUAGE_CONSTANTS: [&str; 8] = [
    "true",
    "false",
    "null",
    "undefined",
    "this",
    "super",
    "NaN",
    "Infinity",
];

const PRIMITIVES: [&str; 11] = [
    "string",
    "number",
    "boolean",
    "any",
    "unknown",
    "never",
    "void",
    "object",
    "symbol",
    "bigint",
    "undefined",
];

/// Keywords after which an expression starts, so a `/` opens a regular
/// expression and a `<` a JSX element.
const EXPRESSION_KEYWORDS: [&str; 14] = [
    "return",
    "typeof",
    "case",
    "do",
    "else",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "yield",
    "await",
    "instanceof",
];

/// Operators, longest first.
const OPERATORS: [&str; 47] = [
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=",
    "<=", ">=", "&&", "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=",
    "**", "<<", ">>", "=", "<", ">", "+", "-", "*", "/", "%", "!", "~", "&", "|", "^", "?",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Space,
    Newline,
    Comment,
    Quoted,
    Template,
    Number,
    BigInt,
    Word,
    Punct,
    Regex,
    JsxPunct,
    JsxName,
    JsxAttribute,
    JsxText,
}

#[derive(Clone, Debug)]
struct Lexeme {
    text: String,
    kind: Kind,
    in_template: bool,
}

impl Lexeme {
    fn is(&self, kind: Kind, text: &str) -> bool {
        self.kind == kind && self.text == text
    }

    fn is_punct(&self, text: &str) -> bool {
        self.is(Kind::Punct, text)
    }

    fn is_word(&self, text: &str) -> bool {
        self.is(Kind::Word, text)
    }

    fn is_any_word(&self, words: &[&str]) -> bool {
        words.iter().any(|word| self.is_word(word))
    }

    fn is_significant(&self) -> bool {
        let is_layout = matches!(self.kind, Kind::Space | Kind::Newline | Kind::Comment);
        !is_layout
    }
}

fn is_identifier_start(character: char) -> bool {
    let is_letter = character.is_alphabetic();
    let is_sign = "_$".contains(character);
    is_letter || is_sign
}

fn is_number_part(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_separator = character == '_' || character == '.';
    is_alphanumeric || is_separator
}

fn is_digit_part(character: char) -> bool {
    let is_digit = character.is_ascii_digit();
    let is_separator = character == '_';
    is_digit || is_separator
}

/// What may follow a `<` that opens a JSX tag: a name, or `>` for a
/// fragment.
fn opens_tag_name(character: char) -> bool {
    let is_letter = character.is_alphabetic();
    let closes_fragment = character == '>';
    is_letter || closes_fragment
}

fn is_tag_name_part(character: char) -> bool {
    let is_identifier = is_identifier_part(character);
    let is_separator = ".-:".contains(character);
    is_identifier || is_separator
}

fn is_attribute_part(character: char) -> bool {
    let is_identifier = is_identifier_part(character);
    let is_separator = "-:".contains(character);
    is_identifier || is_separator
}

/// A character of an all-caps name after its first letter.
fn is_constant_part(character: char) -> bool {
    let is_upper = character.is_ascii_uppercase();
    let is_digit = character.is_ascii_digit();
    let is_separator = character == '_' || character == '$';
    is_upper || is_digit || is_separator
}

fn is_identifier_part(character: char) -> bool {
    let is_letter_or_digit = character.is_alphanumeric();
    let is_sign = "_$".contains(character);
    is_letter_or_digit || is_sign
}

/// Cuts the code into lexemes, reading templates, regular expressions and
/// JSX where they start.
struct Lexer<'a> {
    characters: &'a [char],
    at: usize,
    lexemes: Vec<Lexeme>,
    template_depth: usize,
    allows_jsx: bool,
}

impl Lexer<'_> {
    fn peek(&self, offset: usize) -> Option<char> {
        self.characters.get(self.at + offset).copied()
    }

    fn push_from(&mut self, start: usize, kind: Kind) {
        let text: String = self.characters[start..self.at].iter().collect();
        if text.is_empty() {
            return;
        }
        let in_template = self.template_depth > 0;
        self.lexemes.push(Lexeme {
            text,
            kind,
            in_template,
        });
    }

    fn previous_significant(&self) -> Option<&Lexeme> {
        self.lexemes
            .iter()
            .rev()
            .find(|lexeme| lexeme.is_significant())
    }

    fn expression_may_start(&self) -> bool {
        let Some(previous) = self.previous_significant() else {
            return true;
        };
        match previous.kind {
            Kind::Punct | Kind::JsxPunct => {
                let closes = matches!(previous.text.as_str(), ")" | "]" | "}" | "++" | "--");
                !closes
            }
            Kind::Word => EXPRESSION_KEYWORDS.contains(&previous.text.as_str()),
            Kind::Template => previous.text.ends_with("${"),
            _ => false,
        }
    }

    /// Reads script until the end, or until the `}` that closes the
    /// expression it was called for, which it leaves unread.
    fn script(&mut self, stops_at_brace: bool) {
        let mut depth = 0usize;
        while let Some(character) = self.peek(0) {
            let is_brace = character == '}';
            let is_outermost = depth == 0;
            let ends_expression = stops_at_brace && is_outermost;
            let is_closing = is_brace && ends_expression;
            if is_closing {
                return;
            }
            if character == '{' {
                depth += 1;
            }
            let is_nested_closing = character == '}' && depth > 0;
            if is_nested_closing {
                depth -= 1;
            }
            self.lexeme(character);
        }
    }

    fn lexeme(&mut self, character: char) {
        let start = self.at;
        let next = self.peek(1);
        if character == '\n' {
            self.at += 1;
            self.push_from(start, Kind::Newline);
            return;
        }
        if character.is_whitespace() {
            self.at = run_end(self.characters, start, is_inline_space);
            self.push_from(start, Kind::Space);
            return;
        }
        let is_line_comment = character == '/' && next == Some('/');
        if is_line_comment {
            self.at = run_end(self.characters, start, |c| c != '\n');
            self.push_from(start, Kind::Comment);
            return;
        }
        let is_block_comment = character == '/' && next == Some('*');
        if is_block_comment {
            self.block_comment();
            return;
        }
        let is_quote = character == '\'' || character == '"';
        if is_quote {
            self.at = quoted_end(self.characters, start);
            self.push_from(start, Kind::Quoted);
            return;
        }
        if character == '`' {
            self.template();
            return;
        }
        let next_is_digit = next.is_some_and(|c| c.is_ascii_digit());
        let is_fraction = character == '.' && next_is_digit;
        if character.is_ascii_digit() || is_fraction {
            self.number();
            return;
        }
        if is_identifier_start(character) {
            self.at = run_end(self.characters, start, is_identifier_part);
            self.push_from(start, Kind::Word);
            return;
        }
        let may_open_regex = character == '/' && self.expression_may_start();
        if may_open_regex && self.regex() {
            return;
        }
        let next_opens_tag = next.is_some_and(opens_tag_name);
        let is_angle = character == '<';
        let may_be_jsx = self.allows_jsx && next_opens_tag;
        let opens_jsx = is_angle && may_be_jsx;
        if opens_jsx && self.expression_may_start() {
            self.jsx_element();
            return;
        }
        self.punct();
    }

    fn block_comment(&mut self) {
        let start = self.at;
        self.at += 2;
        while self.at < self.characters.len() {
            let is_end = self.peek(0) == Some('*') && self.peek(1) == Some('/');
            if is_end {
                self.at += 2;
                break;
            }
            self.at += 1;
        }
        self.push_from(start, Kind::Comment);
    }

    fn number(&mut self) {
        let start = self.at;
        self.at = run_end(self.characters, start, is_number_part);
        let text: String = self.characters[start..self.at].iter().collect();
        let digits = text.strip_suffix('n');
        let is_big_int = digits.is_some_and(|digits| digits.chars().all(is_digit_part));
        if !is_big_int {
            self.push_from(start, Kind::Number);
            return;
        }
        let end = self.at;
        self.at = end - 1;
        self.push_from(start, Kind::Number);
        let suffix_start = self.at;
        self.at = end;
        self.push_from(suffix_start, Kind::BigInt);
    }

    fn punct(&mut self) {
        let start = self.at;
        let rest: String = self.characters[start..].iter().take(4).collect();
        let operator = OPERATORS
            .iter()
            .find(|operator| rest.starts_with(*operator));
        let length = operator.map_or(1, |operator| operator.chars().count());
        self.at += length;
        self.push_from(start, Kind::Punct);
    }

    fn template(&mut self) {
        let mut start = self.at;
        self.at += 1;
        while let Some(character) = self.peek(0) {
            if character == '\\' {
                self.at += 2;
                continue;
            }
            if character == '`' {
                self.at += 1;
                self.push_from(start, Kind::Template);
                return;
            }
            let opens_expression = character == '$' && self.peek(1) == Some('{');
            if !opens_expression {
                self.at += 1;
                continue;
            }
            self.at += 2;
            self.push_from(start, Kind::Template);
            self.template_depth += 1;
            self.script(true);
            self.template_depth -= 1;
            start = self.at;
            self.at += 1;
        }
        self.at = self.characters.len();
        self.push_from(start, Kind::Template);
    }

    /// Reads a regular expression, or nothing when the line ends first.
    fn regex(&mut self) -> bool {
        let start = self.at;
        let mut at = start + 1;
        let mut is_in_class = false;
        loop {
            let Some(&character) = self.characters.get(at) else {
                return false;
            };
            if character == '\n' {
                return false;
            }
            if character == '\\' {
                at += 2;
                continue;
            }
            if character == '[' {
                is_in_class = true;
            }
            if character == ']' {
                is_in_class = false;
            }
            at += 1;
            let closes = character == '/' && !is_in_class;
            if closes {
                break;
            }
        }
        self.at = run_end(self.characters, at, |c| c.is_ascii_alphabetic());
        self.push_from(start, Kind::Regex);
        true
    }

    fn jsx_expression(&mut self) {
        let start = self.at;
        self.at += 1;
        self.push_from(start, Kind::JsxPunct);
        self.script(true);
        let has_closing = self.peek(0) == Some('}');
        if !has_closing {
            return;
        }
        let closing = self.at;
        self.at += 1;
        self.push_from(closing, Kind::JsxPunct);
    }

    /// Reads a tag, and returns whether it closes an element or closes
    /// itself.
    fn jsx_tag(&mut self) -> bool {
        let start = self.at;
        self.at += 1;
        let is_closing_tag = self.peek(0) == Some('/');
        if is_closing_tag {
            self.at += 1;
        }
        self.push_from(start, Kind::JsxPunct);
        let name_start = self.at;
        self.at = run_end(self.characters, name_start, is_tag_name_part);
        self.push_from(name_start, Kind::JsxName);
        while let Some(character) = self.peek(0) {
            let attribute_start = self.at;
            if character == '>' {
                self.at += 1;
                self.push_from(attribute_start, Kind::JsxPunct);
                return is_closing_tag;
            }
            let closes_itself = character == '/' && self.peek(1) == Some('>');
            if closes_itself {
                self.at += 2;
                self.push_from(attribute_start, Kind::JsxPunct);
                return true;
            }
            if character == '{' {
                self.jsx_expression();
                continue;
            }
            let is_attribute_name = is_identifier_start(character);
            if is_attribute_name {
                self.at = run_end(self.characters, attribute_start, is_attribute_part);
                self.push_from(attribute_start, Kind::JsxAttribute);
                continue;
            }
            self.lexeme(character);
        }
        true
    }

    fn jsx_element(&mut self) {
        let is_done = self.jsx_tag();
        if is_done {
            return;
        }
        while let Some(character) = self.peek(0) {
            if character == '<' {
                let closes = self.peek(1) == Some('/');
                if closes {
                    self.jsx_tag();
                    return;
                }
                self.jsx_element();
                continue;
            }
            if character == '{' {
                self.jsx_expression();
                continue;
            }
            let start = self.at;
            if character == '\n' {
                self.at += 1;
                self.push_from(start, Kind::Newline);
                continue;
            }
            self.at = run_end(self.characters, start, |c| !"<{\n".contains(c));
            self.push_from(start, Kind::JsxText);
        }
    }
}

/// What a pair of brackets holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupKind {
    Block,
    Object,
    TypeBody,
    Import,
    Params,
    Parens,
    Brackets,
}

#[derive(Clone, Copy, Debug)]
struct Group {
    kind: GroupKind,
    ternaries: usize,
    is_after_default: bool,
}

/// The code outside any bracket, which a stray closing bracket never
/// closes.
const ROOT: Group = Group {
    kind: GroupKind::Block,
    ternaries: 0,
    is_after_default: false,
};

/// Where a type annotation started, so it ends where it should.
#[derive(Clone, Copy, Debug)]
struct TypeContext {
    angle_depth: usize,
    group_depth: usize,
    is_generic: bool,
    is_alias: bool,
}

#[derive(Clone, Copy, Debug)]
struct Declaration {
    tone: Tone,
    group_depth: usize,
    is_after_equals: bool,
}

/// Gives each lexeme its tone, following the brackets, declarations and
/// type annotations around it.
struct Classifier<'a> {
    lexemes: &'a [Lexeme],
    tones: Vec<Tone>,
    groups: Vec<Group>,
    type_context: Option<TypeContext>,
    declaration: Option<Declaration>,
    pending_body: bool,
    pending_alias: bool,
    is_in_heritage: bool,
    closed_params: bool,
}

fn is_all_caps(text: &str) -> bool {
    let mut characters = text.chars();
    let first = characters.next();
    let starts_upper = first.is_some_and(|c| c.is_ascii_uppercase());
    let rest_upper = characters.all(is_constant_part);
    starts_upper && rest_upper
}

impl<'a> Classifier<'a> {
    fn new(lexemes: &'a [Lexeme]) -> Self {
        Self {
            lexemes,
            tones: vec![Tone::Plain; lexemes.len()],
            groups: vec![ROOT],
            type_context: None,
            declaration: None,
            pending_body: false,
            pending_alias: false,
            is_in_heritage: false,
            closed_params: false,
        }
    }

    fn previous(&self, index: usize) -> Option<(usize, &'a Lexeme)> {
        let before = self.lexemes.get(..index)?;
        let found = before.iter().enumerate().rev();
        let mut significant = found.filter(|(_, lexeme)| lexeme.is_significant());
        significant.next()
    }

    fn next(&self, index: usize) -> Option<(usize, &'a Lexeme)> {
        let after = self.lexemes.get(index + 1..)?;
        let found = after.iter().enumerate();
        let mut significant = found.filter(|(_, lexeme)| lexeme.is_significant());
        let (offset, lexeme) = significant.next()?;
        Some((index + 1 + offset, lexeme))
    }

    fn group_kind(&self) -> Option<GroupKind> {
        self.groups.last().map(|group| group.kind)
    }

    fn is_in(&self, kind: GroupKind) -> bool {
        self.group_kind() == Some(kind)
    }

    fn push_group(&mut self, kind: GroupKind) {
        self.groups.push(Group {
            kind,
            ternaries: 0,
            is_after_default: false,
        });
    }

    fn pop_group(&mut self) -> Option<GroupKind> {
        let is_root = self.groups.len() <= 1;
        if is_root {
            return None;
        }
        let popped = self.groups.pop();
        let depth = self.groups.len();
        let ends_type = self
            .type_context
            .is_some_and(|context| context.group_depth > depth);
        if ends_type {
            self.type_context = None;
        }
        let ends_declaration = self
            .declaration
            .is_some_and(|declaration| declaration.group_depth > depth);
        if ends_declaration {
            self.declaration = None;
        }
        popped.map(|group| group.kind)
    }

    fn start_type(&mut self, is_generic: bool, is_alias: bool) {
        let angle_depth = usize::from(is_generic);
        self.type_context = Some(TypeContext {
            angle_depth,
            group_depth: self.groups.len(),
            is_generic,
            is_alias,
        });
    }

    /// The index of the bracket that closes the one at `index`.
    fn closing_of(&self, index: usize) -> Option<usize> {
        let mut depth = 0usize;
        for (offset, lexeme) in self.lexemes.get(index..)?.iter().enumerate() {
            let is_bracket = lexeme.kind == Kind::Punct;
            let opens = is_bracket && matches!(lexeme.text.as_str(), "(" | "[" | "{");
            let closes = is_bracket && matches!(lexeme.text.as_str(), ")" | "]" | "}");
            if opens {
                depth += 1;
            }
            if closes {
                depth -= 1;
            }
            let is_matched = closes && depth == 0;
            if is_matched {
                return Some(index + offset);
            }
        }
        None
    }

    /// Whether the parenthesis at `index` opens an arrow function's
    /// parameters.
    fn opens_arrow(&self, index: usize) -> bool {
        let Some(closing) = self.closing_of(index) else {
            return false;
        };
        let after = self.next(closing);
        after.is_some_and(|(_, lexeme)| lexeme.is_punct("=>"))
    }

    fn opens_params(&self, index: usize) -> bool {
        if self.opens_arrow(index) {
            return true;
        }
        let Some((previous_index, previous)) = self.previous(index) else {
            return false;
        };
        let is_function_keyword = previous.is_word("function") || previous.is_word("constructor");
        if is_function_keyword {
            return true;
        }
        let names_function = self
            .previous(previous_index)
            .is_some_and(|(_, before)| before.is_word("function"));
        let is_method = self.is_in(GroupKind::TypeBody) && previous.kind == Kind::Word;
        names_function || is_method
    }

    /// Whether the value after the `:` at `index` is a function.
    fn value_is_function(&self, index: usize) -> bool {
        let Some((value_index, value)) = self.next(index) else {
            return false;
        };
        let is_function = value.is_word("function") || value.is_word("async");
        let is_arrow = value.is_punct("(") && self.opens_arrow(value_index);
        is_function || is_arrow
    }

    fn brace_kind(&self, index: usize) -> GroupKind {
        if self.pending_body {
            return GroupKind::TypeBody;
        }
        let previous = self.previous(index).map(|(_, lexeme)| lexeme);
        let Some(previous) = previous else {
            return GroupKind::Block;
        };
        if let Some(context) = self.type_context {
            let opens_literal = matches!(previous.text.as_str(), ":" | "=" | "|" | "&" | "<" | ",");
            let is_type_literal = opens_literal || context.angle_depth > 0;
            if is_type_literal {
                return GroupKind::TypeBody;
            }
            return GroupKind::Block;
        }
        let opens_import = previous.is_any_word(&["import", "export", "type"]);
        if opens_import {
            return GroupKind::Import;
        }
        let is_binding = previous.is_any_word(&["const", "let", "var"]);
        if is_binding {
            return GroupKind::Object;
        }
        let is_value_keyword = previous.is_any_word(&["return", "yield", "await"]);
        if is_value_keyword {
            return GroupKind::Object;
        }
        let is_value_punct = previous.kind == Kind::Punct || previous.kind == Kind::JsxPunct;
        let ends_statement = matches!(previous.text.as_str(), ")" | "=>" | ";" | "}" | "]");
        let opens_value = is_value_punct && !ends_statement;
        if opens_value {
            return GroupKind::Object;
        }
        GroupKind::Block
    }

    fn classify(&mut self) {
        for index in 0..self.lexemes.len() {
            let lexeme = &self.lexemes[index];
            let tone = match lexeme.kind {
                Kind::Space => self.space_tone(index),
                Kind::Newline => self.newline_tone(index),
                Kind::Comment => Tone::Comment,
                Kind::Quoted | Kind::Template => Tone::String,
                Kind::Number => Tone::Constant,
                Kind::BigInt => Tone::Keyword,
                Kind::Word => self.word_tone(index),
                Kind::Punct => self.punct_tone(index),
                Kind::Regex => Tone::Regexp,
                Kind::JsxPunct | Kind::JsxText => Tone::Plain,
                Kind::JsxName => jsx_name_tone(&lexeme.text),
                Kind::JsxAttribute => Tone::Entity,
            };
            self.tones[index] = tone;
        }
    }

    fn space_tone(&self, index: usize) -> Tone {
        let lexeme = &self.lexemes[index];
        let next = self.lexemes.get(index + 1);
        let comes_before_regex = next.is_some_and(|next| next.kind == Kind::Regex);
        if comes_before_regex {
            return Tone::Regexp;
        }
        if lexeme.in_template {
            return Tone::String;
        }
        Tone::Plain
    }

    fn newline_tone(&mut self, index: usize) -> Tone {
        let Some(context) = self.type_context else {
            return Tone::Plain;
        };
        let is_top = context.angle_depth == 0 && context.group_depth == self.groups.len();
        let next = self.next(index).map(|(_, lexeme)| lexeme);
        let continues = next.is_some_and(|next| next.is_punct("|") || next.is_punct("&"));
        let continues_alias = context.is_alias && continues;
        let ends = is_top && !continues_alias;
        if ends {
            self.type_context = None;
        }
        Tone::Plain
    }

    fn word_tone(&mut self, index: usize) -> Tone {
        let lexeme = &self.lexemes[index];
        let text = lexeme.text.as_str();
        let previous = self.previous(index).map(|(_, lexeme)| lexeme);
        let next = self.next(index).map(|(_, lexeme)| lexeme);
        let next_is = |wanted: &str| next.is_some_and(|next| next.is_punct(wanted));
        let follows_dot =
            previous.is_some_and(|previous| previous.is_punct(".") || previous.is_punct("?."));
        if follows_dot {
            return property_tone(text, next_is("("));
        }
        if self.is_in(GroupKind::Import) {
            let is_import_keyword = text == "type" || text == "as";
            if is_import_keyword {
                return Tone::Keyword;
            }
            return Tone::Plain;
        }
        if self.type_context.is_some() {
            return type_word_tone(text);
        }
        let is_keyword = KEYWORDS.contains(&text);
        let next_is_word = next.is_some_and(|next| next.kind == Kind::Word);
        let is_contextual = matches!(
            text,
            "type" | "constructor" | "get" | "set" | "as" | "from" | "of"
        );
        let is_used_as_keyword =
            !is_contextual || self.contextual_is_keyword(text, next_is_word, next_is("("));
        if is_keyword && is_used_as_keyword {
            self.after_keyword(text);
            return Tone::Keyword;
        }
        if LANGUAGE_CONSTANTS.contains(&text) {
            return Tone::Constant;
        }
        let names_entity = previous.is_some_and(|previous| {
            let declares = ["new", "class", "interface", "enum", "function", "type"];
            declares.iter().any(|keyword| previous.is_word(keyword))
        });
        if names_entity || self.is_in_heritage {
            self.pending_alias = previous.is_some_and(|previous| previous.is_word("type"));
            return Tone::Entity;
        }
        if let Some(declaration) = self.declaration {
            let is_binding = !declaration.is_after_equals;
            let is_default = self
                .groups
                .last()
                .is_some_and(|group| group.is_after_default);
            if is_binding && !is_default {
                return declaration.tone;
            }
        }
        if next_is("=>") {
            return Tone::Parameter;
        }
        let is_param = self
            .groups
            .last()
            .is_some_and(|group| group.kind == GroupKind::Params && !group.is_after_default);
        if is_param {
            return Tone::Parameter;
        }
        if next_is("(") {
            return Tone::Entity;
        }
        let is_member = next_is(":") || next_is("?");
        if self.is_in(GroupKind::TypeBody) && is_member {
            return Tone::Parameter;
        }
        let is_key = self.is_in(GroupKind::Object) && next_is(":");
        if is_key {
            let colon = self.next(index).map(|(colon, _)| colon);
            let holds_function = colon.is_some_and(|colon| self.value_is_function(colon));
            if holds_function {
                return Tone::Entity;
            }
            return Tone::Plain;
        }
        if is_all_caps(text) {
            return Tone::Constant;
        }
        Tone::Plain
    }

    fn contextual_is_keyword(&self, text: &str, next_is_word: bool, next_is_paren: bool) -> bool {
        match text {
            "type" => next_is_word,
            "constructor" => next_is_paren,
            "get" | "set" => next_is_word && self.is_in(GroupKind::TypeBody),
            _ => true,
        }
    }

    fn after_keyword(&mut self, text: &str) {
        let depth = self.groups.len();
        match text {
            "const" => {
                self.declaration = Some(Declaration {
                    tone: Tone::Constant,
                    group_depth: depth,
                    is_after_equals: false,
                });
            }
            "let" | "var" => {
                self.declaration = Some(Declaration {
                    tone: Tone::Plain,
                    group_depth: depth,
                    is_after_equals: false,
                });
            }
            "of" | "in" => self.declaration = None,
            "class" | "interface" | "enum" => self.pending_body = true,
            "extends" | "implements" => self.is_in_heritage = self.pending_body,
            _ => {}
        }
    }

    fn punct_tone(&mut self, index: usize) -> Tone {
        let lexeme = &self.lexemes[index];
        let text = lexeme.text.as_str();
        let in_template = lexeme.in_template;
        let tone = self.structural_tone(index, text);
        let is_punctuation = tone == Tone::Plain;
        if in_template && is_punctuation {
            return Tone::String;
        }
        tone
    }

    fn structural_tone(&mut self, index: usize, text: &str) -> Tone {
        match text {
            "{" => {
                let kind = self.brace_kind(index);
                let opens_type_literal = kind == GroupKind::TypeBody && self.type_context.is_some();
                let ends_type = self.type_context.is_some() && !opens_type_literal;
                if ends_type {
                    self.type_context = None;
                }
                if opens_type_literal {
                    self.type_context = None;
                }
                self.pending_body = false;
                self.is_in_heritage = false;
                self.push_group(kind);
                Tone::Plain
            }
            "(" => {
                let kind = match self.opens_params(index) {
                    true => GroupKind::Params,
                    false => GroupKind::Parens,
                };
                self.push_group(kind);
                Tone::Plain
            }
            "[" => {
                self.push_group(GroupKind::Brackets);
                Tone::Plain
            }
            "}" | ")" | "]" => {
                let popped = self.pop_group();
                self.closed_params = popped == Some(GroupKind::Params);
                Tone::Plain
            }
            "," => {
                self.end_type_at_top();
                if let Some(group) = self.groups.last_mut() {
                    group.is_after_default = false;
                }
                Tone::Plain
            }
            ";" => {
                self.type_context = None;
                self.declaration = None;
                Tone::Plain
            }
            "." | "?." => Tone::Plain,
            ":" => self.colon_tone(index),
            "?" => {
                let next = self.lexemes.get(index + 1);
                let marks_optional = next.is_some_and(|next| next.is_punct(":"));
                let is_ternary = !marks_optional && self.type_context.is_none();
                if is_ternary && let Some(group) = self.groups.last_mut() {
                    group.ternaries += 1;
                }
                Tone::Keyword
            }
            "<" => self.angle_open_tone(index),
            ">" => self.angle_close_tone(),
            "=" => {
                self.equals();
                Tone::Keyword
            }
            "=>" => {
                self.type_context = None;
                Tone::Keyword
            }
            "*" => {
                let previous = self.previous(index).map(|(_, lexeme)| lexeme);
                let imports_all = previous.is_some_and(|previous| {
                    previous.is_word("import") || previous.is_word("export")
                });
                if imports_all {
                    return Tone::Constant;
                }
                Tone::Keyword
            }
            _ => {
                let is_operator = OPERATORS.contains(&text);
                if is_operator {
                    return Tone::Keyword;
                }
                Tone::Plain
            }
        }
    }

    fn end_type_at_top(&mut self) {
        let Some(context) = self.type_context else {
            return;
        };
        let is_top = context.angle_depth == 0 && context.group_depth == self.groups.len();
        if is_top {
            self.type_context = None;
        }
    }

    fn equals(&mut self) {
        let depth = self.groups.len();
        let ends_alias = self
            .type_context
            .is_some_and(|context| context.angle_depth == 0);
        if ends_alias {
            self.type_context = None;
        }
        if self.pending_alias {
            self.pending_alias = false;
            self.start_type(false, true);
            return;
        }
        if let Some(declaration) = self.declaration.as_mut() {
            let ends_binding = declaration.group_depth == depth;
            if ends_binding {
                declaration.is_after_equals = true;
                return;
            }
        }
        if let Some(group) = self.groups.last_mut() {
            group.is_after_default = true;
        }
    }

    fn colon_tone(&mut self, index: usize) -> Tone {
        if self.type_context.is_some() {
            return Tone::Keyword;
        }
        if let Some(group) = self.groups.last_mut() {
            let ends_ternary = group.ternaries > 0;
            if ends_ternary {
                group.ternaries -= 1;
                return Tone::Keyword;
            }
        }
        let previous = self.previous(index).map(|(_, lexeme)| lexeme);
        let follows_key = previous.is_some_and(|previous| {
            let is_name = matches!(previous.kind, Kind::Word | Kind::Quoted | Kind::Number);
            is_name || previous.is_punct("]")
        });
        let is_key = self.is_in(GroupKind::Object) && follows_key;
        if is_key {
            return Tone::Plain;
        }
        self.start_type(false, false);
        Tone::Keyword
    }

    fn angle_open_tone(&mut self, index: usize) -> Tone {
        if let Some(context) = self.type_context.as_mut() {
            context.angle_depth += 1;
            return Tone::Plain;
        }
        let previous = self.previous(index);
        let follows_name = previous.is_some_and(|(previous_index, lexeme)| {
            let is_adjacent = previous_index + 1 == index;
            let is_entity = self.tones[previous_index] == Tone::Entity;
            let is_word = lexeme.kind == Kind::Word;
            let follows_entity = is_adjacent && is_entity;
            is_word && follows_entity
        });
        if follows_name {
            self.start_type(true, false);
            return Tone::Plain;
        }
        Tone::Keyword
    }

    fn angle_close_tone(&mut self) -> Tone {
        let Some(context) = self.type_context.as_mut() else {
            return Tone::Keyword;
        };
        let is_open = context.angle_depth > 0;
        if !is_open {
            return Tone::Keyword;
        }
        context.angle_depth -= 1;
        let closes_generic = context.is_generic && context.angle_depth == 0;
        if closes_generic {
            self.type_context = None;
        }
        Tone::Plain
    }
}

fn property_tone(text: &str, is_called: bool) -> Tone {
    if is_called {
        return Tone::Entity;
    }
    let is_constant = is_all_caps(text) || text == "length";
    if is_constant {
        return Tone::Constant;
    }
    Tone::Plain
}

fn type_word_tone(text: &str) -> Tone {
    if PRIMITIVES.contains(&text) {
        return Tone::Constant;
    }
    let is_type_keyword = matches!(
        text,
        "keyof" | "typeof" | "readonly" | "extends" | "infer" | "is" | "in" | "as"
    );
    if is_type_keyword {
        return Tone::Keyword;
    }
    if LANGUAGE_CONSTANTS.contains(&text) {
        return Tone::Constant;
    }
    Tone::Entity
}

fn jsx_name_tone(text: &str) -> Tone {
    let starts_upper = text.chars().next().is_some_and(char::is_uppercase);
    if starts_upper {
        return Tone::Constant;
    }
    Tone::Tag
}

/// The pieces of a regular expression: its slashes, anchors, quantifiers,
/// classes and flags.
fn regex_pieces(text: &str, pieces: &mut Vec<Piece>) {
    let characters: Vec<char> = text.chars().collect();
    let closing = characters.iter().rposition(|c| *c == '/').unwrap_or(0);
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        let is_delimiter = at == 0 || at == closing;
        let is_flag = at > closing;
        let mut length = 1;
        let tone = match character {
            _ if is_delimiter => Tone::String,
            _ if is_flag => Tone::Keyword,
            '\\' => {
                length = 2;
                Tone::Constant
            }
            '^' | '$' | '+' | '*' | '?' | '|' | '{' | '}' => Tone::Keyword,
            _ => Tone::Regexp,
        };
        let end = (at + length).min(characters.len());
        let piece: String = characters[at..end].iter().collect();
        pieces.push(Piece { text: piece, tone });
        at = end;
    }
}

/// The pieces of a script, each with its tone.
pub(super) fn pieces_of(code: &str, allows_jsx: bool) -> Vec<Piece> {
    let characters: Vec<char> = code.chars().collect();
    let mut lexer = Lexer {
        characters: &characters,
        at: 0,
        lexemes: Vec::new(),
        template_depth: 0,
        allows_jsx,
    };
    lexer.script(false);
    let lexemes = lexer.lexemes;
    let mut classifier = Classifier::new(&lexemes);
    classifier.classify();
    let mut pieces = Vec::new();
    for (lexeme, tone) in lexemes.iter().zip(classifier.tones) {
        if lexeme.kind == Kind::Regex {
            regex_pieces(&lexeme.text, &mut pieces);
            continue;
        }
        pieces.push(Piece {
            text: lexeme.text.clone(),
            tone,
        });
    }
    pieces
}
