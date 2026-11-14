//! Reads the small part of TypeScript that tailwind-merge's default config
//! and ndekoui's `cn` are written in: imports, `const` bindings, arrow
//! functions without parameters, calls, spreads, `as const`, `satisfies`,
//! and literals of strings, numbers, arrays and objects. Anything else stops
//! the task, so a new construct in a later version is reported instead of
//! misread.

/// An expression of that subset.
pub enum Expr {
    Text(String),
    /// A number, whose value no config needs.
    Number,
    Name(String),
    Call(String, Vec<Expr>),
    /// `() => body`
    Arrow(Box<Expr>),
    Array(Vec<Element>),
    Object(Vec<(String, Expr)>),
}

/// An element of an array literal.
pub enum Element {
    Item(Expr),
    /// `...expression`
    Spread(Expr),
}

/// A module that imports names, then exports one function without
/// parameters, whose body binds constants and returns an expression.
pub struct FunctionModule {
    /// Each imported name, with the module it comes from.
    pub imports: Vec<(String, String)>,
    pub bindings: Vec<(String, Expr)>,
    pub returned: Expr,
}

#[derive(PartialEq, Eq)]
enum Token {
    Name(String),
    Text(String),
    Number,
    Symbol(&'static str),
}

/// Longest first, so `...` is not read as three dots.
const SYMBOLS: [&str; 14] = [
    "...", "=>", "{", "}", "[", "]", "(", ")", ",", ":", ";", "=", "<", ">",
];

/// Reads `export const name = () => { const ...; return ... }` after its
/// imports.
pub fn parse_function_module(text: &str) -> Result<FunctionModule, String> {
    let mut parser = Parser::new(text, 0);
    let mut imports = Vec::new();
    while parser.eat_name("import")? {
        let names = parser.import_names()?;
        parser.expect_name("from")?;
        let source = parser.text()?;
        parser.eat_symbol(";")?;
        for name in names {
            imports.push((name, source.clone()));
        }
    }

    parser.expect_name("export")?;
    parser.expect_name("const")?;
    parser.name()?;
    parser.expect_symbol("=")?;
    parser.expect_symbol("(")?;
    parser.expect_symbol(")")?;
    parser.expect_symbol("=>")?;
    parser.expect_symbol("{")?;

    let mut bindings = Vec::new();
    while parser.eat_name("const")? {
        let name = parser.name()?;
        parser.expect_symbol("=")?;
        let value = parser.expression()?;
        parser.eat_symbol(";")?;
        bindings.push((name, value));
    }
    parser.expect_name("return")?;
    let returned = parser.expression()?;
    parser.eat_symbol(";")?;
    parser.expect_symbol("}")?;
    parser.eat_symbol(";")?;
    parser.expect_end()?;

    Ok(FunctionModule {
        imports,
        bindings,
        returned,
    })
}

/// The only argument of the first call to `callee` in `text`.
pub fn only_argument(text: &str, callee: &str) -> Result<Expr, String> {
    let opening = format!("{callee}(");
    let mut search_from = 0;
    loop {
        let found = text[search_from..].find(&opening);
        let Some(offset) = found else {
            return Err(format!("No call to {callee} was found"));
        };
        let start = search_from + offset;
        let before = text[..start].chars().next_back();
        let is_inside_name = before.is_some_and(is_name_character);
        if is_inside_name {
            search_from = start + opening.len();
            continue;
        }
        let after_opening = start + opening.len();
        let mut parser = Parser::new(text, after_opening);
        let argument = parser.expression()?;
        parser.eat_symbol(",")?;
        parser.expect_symbol(")")?;
        return Ok(argument);
    }
}

fn is_name_start(character: char) -> bool {
    let is_letter = character.is_ascii_alphabetic();
    let is_mark = character == '_' || character == '$';
    is_letter || is_mark
}

fn is_name_character(character: char) -> bool {
    let is_start = is_name_start(character);
    let is_digit = character.is_ascii_digit();
    is_start || is_digit
}

struct Lexer<'a> {
    text: &'a str,
    position: usize,
}

impl Lexer<'_> {
    fn line(&self) -> usize {
        let before = &self.text[..self.position];
        let breaks = before.matches('\n').count();
        breaks + 1
    }

    fn error(&self, message: &str) -> String {
        let line = self.line();
        format!("Line {line}: {message}")
    }

    fn next_token(&mut self) -> Result<Option<Token>, String> {
        self.skip_blank()?;
        let rest = &self.text[self.position..];
        let Some(first) = rest.chars().next() else {
            return Ok(None);
        };
        let is_quote = first == '\'' || first == '"';
        if is_quote {
            let text = self.quoted(first)?;
            return Ok(Some(Token::Text(text)));
        }
        if first.is_ascii_digit() {
            self.skip_number();
            return Ok(Some(Token::Number));
        }
        if is_name_start(first) {
            let name = self.take_while(is_name_character);
            return Ok(Some(Token::Name(name)));
        }
        for symbol in SYMBOLS {
            if rest.starts_with(symbol) {
                self.position += symbol.len();
                return Ok(Some(Token::Symbol(symbol)));
            }
        }
        Err(self.error(&format!("unexpected `{first}`")))
    }

    fn skip_blank(&mut self) -> Result<(), String> {
        loop {
            let rest = &self.text[self.position..];
            let trimmed = rest.trim_start();
            self.position += rest.len() - trimmed.len();
            if trimmed.starts_with("//") {
                let line_end = trimmed.find('\n').unwrap_or(trimmed.len());
                self.position += line_end;
                continue;
            }
            if trimmed.starts_with("/*") {
                let Some(comment_end) = trimmed.find("*/") else {
                    return Err(self.error("a comment is never closed"));
                };
                self.position += comment_end + 2;
                continue;
            }
            return Ok(());
        }
    }

    /// A string without escapes, which the configs never need.
    fn quoted(&mut self, quote: char) -> Result<String, String> {
        let start = self.position + 1;
        let rest = &self.text[start..];
        let Some(length) = rest.find(quote) else {
            return Err(self.error("a string is never closed"));
        };
        let content = &rest[..length];
        let has_escape = content.contains('\\');
        let has_line_break = content.contains('\n');
        if has_escape || has_line_break {
            return Err(self.error("a string with an escape or a line break"));
        }
        self.position = start + length + 1;
        Ok(content.to_string())
    }

    /// Digits, with a fraction when a digit follows the dot.
    fn skip_number(&mut self) {
        self.take_while(|character| character.is_ascii_digit());
        let rest = &self.text[self.position..];
        let starts_with_dot = rest.starts_with('.');
        let mut after_dot = rest.chars().skip(1);
        let next = after_dot.next();
        let next_is_digit = next.is_some_and(|character| character.is_ascii_digit());
        let is_fraction = starts_with_dot && next_is_digit;
        if is_fraction {
            self.position += 1;
            self.take_while(|character| character.is_ascii_digit());
        }
    }

    fn take_while(&mut self, accepts: fn(char) -> bool) -> String {
        let rest = &self.text[self.position..];
        let length = rest
            .find(|character| !accepts(character))
            .unwrap_or(rest.len());
        let taken = &rest[..length];
        self.position += length;
        taken.to_string()
    }
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    peeked: Option<Token>,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str, position: usize) -> Self {
        let lexer = Lexer { text, position };
        Self {
            lexer,
            peeked: None,
        }
    }

    fn peek(&mut self) -> Result<Option<&Token>, String> {
        if self.peeked.is_none() {
            self.peeked = self.lexer.next_token()?;
        }
        Ok(self.peeked.as_ref())
    }

    fn next(&mut self) -> Result<Token, String> {
        self.peek()?;
        let token = self.peeked.take();
        token.ok_or_else(|| self.lexer.error("the text ends too early"))
    }

    fn eat_symbol(&mut self, symbol: &str) -> Result<bool, String> {
        let next = self.peek()?;
        let is_symbol = matches!(next, Some(Token::Symbol(found)) if *found == symbol);
        if is_symbol {
            self.peeked = None;
        }
        Ok(is_symbol)
    }

    fn eat_name(&mut self, name: &str) -> Result<bool, String> {
        let next = self.peek()?;
        let is_name = matches!(next, Some(Token::Name(found)) if found == name);
        if is_name {
            self.peeked = None;
        }
        Ok(is_name)
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), String> {
        let found = self.eat_symbol(symbol)?;
        if found {
            return Ok(());
        }
        Err(self.lexer.error(&format!("expected `{symbol}`")))
    }

    fn expect_name(&mut self, name: &str) -> Result<(), String> {
        let found = self.eat_name(name)?;
        if found {
            return Ok(());
        }
        Err(self.lexer.error(&format!("expected `{name}`")))
    }

    fn expect_end(&mut self) -> Result<(), String> {
        let next = self.peek()?;
        if next.is_none() {
            return Ok(());
        }
        Err(self.lexer.error("expected the end of the text"))
    }

    fn name(&mut self) -> Result<String, String> {
        let token = self.next()?;
        let Token::Name(name) = token else {
            return Err(self.lexer.error("expected a name"));
        };
        Ok(name)
    }

    fn text(&mut self) -> Result<String, String> {
        let token = self.next()?;
        let Token::Text(text) = token else {
            return Err(self.lexer.error("expected a string"));
        };
        Ok(text)
    }

    /// `{ a, type B, c }`: the names a module imports, types included.
    fn import_names(&mut self) -> Result<Vec<String>, String> {
        self.expect_symbol("{")?;
        let mut names = Vec::new();
        loop {
            let is_closed = self.eat_symbol("}")?;
            if is_closed {
                return Ok(names);
            }
            let mut name = self.name()?;
            let is_type_keyword = name == "type";
            let next = self.peek()?;
            let names_a_type = matches!(next, Some(Token::Name(_)));
            if is_type_keyword && names_a_type {
                name = self.name()?;
            }
            names.push(name);
            let has_more = self.eat_symbol(",")?;
            if !has_more {
                self.expect_symbol("}")?;
                return Ok(names);
            }
        }
    }

    fn expression(&mut self) -> Result<Expr, String> {
        let expression = self.primary()?;
        self.skip_annotations()?;
        Ok(expression)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let token = self.next()?;
        match token {
            Token::Text(text) => Ok(Expr::Text(text)),
            Token::Number => Ok(Expr::Number),
            Token::Name(name) => self.name_or_call(name),
            Token::Symbol("[") => self.array(),
            Token::Symbol("{") => self.object(),
            Token::Symbol("(") => self.arrow(),
            Token::Symbol(symbol) => Err(self.lexer.error(&format!("unexpected `{symbol}`"))),
        }
    }

    fn name_or_call(&mut self, name: String) -> Result<Expr, String> {
        let is_call = self.eat_symbol("(")?;
        if !is_call {
            return Ok(Expr::Name(name));
        }
        let mut arguments = Vec::new();
        loop {
            let is_closed = self.eat_symbol(")")?;
            if is_closed {
                return Ok(Expr::Call(name, arguments));
            }
            let argument = self.expression()?;
            arguments.push(argument);
            let has_more = self.eat_symbol(",")?;
            if !has_more {
                self.expect_symbol(")")?;
                return Ok(Expr::Call(name, arguments));
            }
        }
    }

    /// `() => body`, the only function the configs write.
    fn arrow(&mut self) -> Result<Expr, String> {
        self.expect_symbol(")")?;
        self.expect_symbol("=>")?;
        let body = self.expression()?;
        let boxed = Box::new(body);
        Ok(Expr::Arrow(boxed))
    }

    fn array(&mut self) -> Result<Expr, String> {
        let mut elements = Vec::new();
        loop {
            let is_closed = self.eat_symbol("]")?;
            if is_closed {
                return Ok(Expr::Array(elements));
            }
            let is_spread = self.eat_symbol("...")?;
            let expression = self.expression()?;
            let element = if is_spread {
                Element::Spread(expression)
            } else {
                Element::Item(expression)
            };
            elements.push(element);
            let has_more = self.eat_symbol(",")?;
            if !has_more {
                self.expect_symbol("]")?;
                return Ok(Expr::Array(elements));
            }
        }
    }

    fn object(&mut self) -> Result<Expr, String> {
        let mut entries = Vec::new();
        loop {
            let is_closed = self.eat_symbol("}")?;
            if is_closed {
                return Ok(Expr::Object(entries));
            }
            let token = self.next()?;
            let key = match token {
                Token::Name(name) => name,
                Token::Text(text) => text,
                _ => return Err(self.lexer.error("expected a key")),
            };
            self.expect_symbol(":")?;
            let value = self.expression()?;
            entries.push((key, value));
            let has_more = self.eat_symbol(",")?;
            if !has_more {
                self.expect_symbol("}")?;
                return Ok(Expr::Object(entries));
            }
        }
    }

    /// `as const` and `satisfies Type<A, B>`, which change nothing at run time.
    fn skip_annotations(&mut self) -> Result<(), String> {
        loop {
            let is_as = self.eat_name("as")?;
            if is_as {
                self.expect_name("const")?;
                continue;
            }
            let is_satisfies = self.eat_name("satisfies")?;
            if is_satisfies {
                self.type_reference()?;
                continue;
            }
            return Ok(());
        }
    }

    fn type_reference(&mut self) -> Result<(), String> {
        self.name()?;
        let has_arguments = self.eat_symbol("<")?;
        if !has_arguments {
            return Ok(());
        }
        loop {
            self.type_reference()?;
            let has_more = self.eat_symbol(",")?;
            if !has_more {
                return self.expect_symbol(">");
            }
        }
    }
}
