//! Small functions of the web edition that run a script: what the runtime does in their place.

use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::visit::{self, Visit};
use syn::{Block, Expr, Pat, Stmt};

use super::super::index::{Entry, Function};
use super::super::infer::given_name;
use super::super::markup::Part;
use super::print::words_of;
use super::{Writer, text_of};

const CAPTURE: &str = "PointerCapture(";
const RECEIVED: &str = "await dioxus.recv()";
const NEXT_FRAME: &str = "await new Promise((resolve) => requestAnimationFrame(resolve));";

/// A script being put together: its text and what goes in its slots.
#[derive(Clone)]
pub struct Script {
    text: String,
    slots: Vec<(String, Expr)>,
    by_hand: Option<ScriptByHand>,
}

/// The function of `pieces/` that does the same: `FOLLOW_KEYS` is `follow_keys_script`.
#[derive(Clone)]
struct ScriptByHand {
    path: syn::Path,
    /// How many values it takes. A name that only scoped the script to its item is left out.
    arity: usize,
    /// It gives a `Script`, which the item sends to and hears from.
    talks: bool,
}

/// What a script does once its element is found.
#[derive(Clone, Copy, PartialEq)]
enum Verb {
    Focus,
    Select,
    CaretAtEnd,
    SelectRange,
    Reveal,
    Click,
    ScrollToTop,
}

/// What an element is looked for with.
enum Name {
    Id(Expr),
    Selector(Expr),
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_' || letter == '$'
}

/// Splits a script outside of its quotes and brackets.
fn split_code(code: &str, separator: char) -> Vec<String> {
    let mut depth = 0;
    let mut open = None;
    let mut parts = vec![String::new()];
    for letter in code.chars() {
        match (open, letter) {
            (Some(quote), _) if quote == letter => open = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => open = Some(letter),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, _) if letter == separator && depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        parts
            .last_mut()
            .expect("there is a first part")
            .push(letter);
    }
    let trimmed = parts.into_iter().map(|part| part.trim().to_string());
    trimmed.filter(|part| !part.is_empty()).collect()
}

/// `requestAnimationFrame(() => { .. })` is what it holds: the runtime waits for the next draw.
fn unwrapped(statement: &str) -> Option<&str> {
    let inside = statement.strip_prefix("requestAnimationFrame(() =>")?;
    let inside = inside.strip_suffix(')')?.trim();
    let block = inside
        .strip_prefix('{')
        .and_then(|inside| inside.strip_suffix('}'));
    Some(block.unwrap_or(inside).trim())
}

/// `if (!field) { return; }`: the runtime does nothing when nothing is found.
fn is_guard(statement: &str) -> bool {
    let is_negated = statement.starts_with("if (!");
    let leaves = statement.ends_with("return") || statement.ends_with("{ return; }");
    is_negated && leaves
}

/// A guard and the statement behind its block are one part of `split_code`.
fn without_guard(statement: &str) -> &str {
    let is_negated = statement.starts_with("if (!");
    let end = statement.find("{ return; }");
    match (is_negated, end) {
        (true, Some(end)) => statement[end + "{ return; }".len()..].trim(),
        _ => statement,
    }
}

fn argument_at(code: &str, start: usize) -> Option<String> {
    let mut depth = 1;
    let mut open = None;
    let mut given = String::new();
    for letter in code[start..].chars() {
        match (open, letter) {
            (Some(quote), _) if quote == letter => open = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => open = Some(letter),
            (None, '(') => depth += 1,
            (None, ')') => {
                depth -= 1;
                if depth == 0 {
                    return Some(given.trim().trim_end_matches(',').to_string());
                }
            }
            _ => {}
        }
        given.push(letter);
    }
    None
}

struct Reading {
    /// `const field = document.getElementById(id)`
    names: Vec<(String, String)>,
    /// What came through `dioxus.recv()`.
    received: Vec<(String, Expr)>,
    steps: Vec<String>,
}

impl Reading {
    fn of(script: &str, sent: Option<&Expr>) -> Option<Self> {
        let mut reading = Self {
            names: Vec::new(),
            received: Vec::new(),
            steps: Vec::new(),
        };
        let script = script.replace(NEXT_FRAME, "");
        reading.read(&script, sent)?;
        Some(reading)
    }

    fn read(&mut self, code: &str, sent: Option<&Expr>) -> Option<()> {
        for statement in split_code(code, ';') {
            if is_guard(&statement) {
                continue;
            }
            let statement = without_guard(&statement);
            if let Some(inside) = unwrapped(statement) {
                self.read(inside, sent)?;
                continue;
            }
            let is_named = statement.starts_with("const ") || statement.starts_with("let ");
            if !is_named {
                self.steps.push(statement.to_string());
                continue;
            }
            let (_, rest) = statement.split_once(' ')?;
            let (name, value) = rest.split_once(" = ")?;
            if value == RECEIVED {
                self.receive(name, sent?)?;
                continue;
            }
            self.names.push((name.to_string(), value.to_string()));
        }
        Some(())
    }

    fn receive(&mut self, name: &str, sent: &Expr) -> Option<()> {
        let list = name
            .strip_prefix('[')
            .and_then(|name| name.strip_suffix(']'));
        let Some(list) = list else {
            self.received.push((name.to_string(), sent.clone()));
            return Some(());
        };
        let given: Vec<&Expr> = match sent {
            Expr::Tuple(tuple) => tuple.elems.iter().collect(),
            Expr::Array(array) => array.elems.iter().collect(),
            _ => return None,
        };
        let names: Vec<&str> = list.split(',').map(str::trim).collect();
        if names.len() != given.len() {
            return None;
        }
        for (name, value) in names.into_iter().zip(given) {
            self.received.push((name.to_string(), value.clone()));
        }
        Some(())
    }

    /// An element with the names in its writing replaced by what they stand for.
    fn found(&self, element: &str) -> String {
        let start: String = element
            .chars()
            .take_while(|letter| is_word(*letter))
            .collect();
        let known = self.names.iter().rev().find(|(name, _)| *name == start);
        match known {
            Some((_, value)) => format!("{}{}", self.found(value), &element[start.len()..]),
            None => element.to_string(),
        }
    }
}

/// `field?.focus({ .. })` is `field`, `focus` and what is in its brackets.
fn step_of(statement: &str) -> Option<(String, String, String)> {
    let inside = statement.strip_suffix(')')?;
    let mut depth = 1;
    let mut open_at = None;
    for (at, letter) in inside.char_indices().rev() {
        match letter {
            ')' => depth += 1,
            '(' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            open_at = Some(at);
            break;
        }
    }
    let open_at = open_at?;
    let (before, given) = inside.split_at(open_at);
    let before = before.trim_end_matches("?.");
    let (element, verb) = before.rsplit_once('.')?;
    let element = element.trim_end_matches('?').to_string();
    Some((element, verb.to_string(), given[1..].trim().to_string()))
}

/// A place in the tree instead of a name: `.parentElement`, `.closest("form")`.
fn is_relative(path: &str) -> bool {
    [
        "parentElement",
        "Sibling",
        "Child",
        "closest(",
        "activeElement",
        "children",
    ]
    .iter()
    .any(|step| path.contains(step))
}

fn is_scope(part: &str) -> bool {
    let is_page = part == "[data-auth-page]";
    part.starts_with("[data-ndekoui-") || is_page
}

/// The last part of a selector that is not where to look.
fn without_scope(selector: &str) -> &str {
    let mut rest = selector.trim();
    while let Some((first, after)) = rest.split_once(' ') {
        if !is_scope(first) {
            break;
        }
        rest = after.trim();
    }
    let inside = rest
        .strip_prefix(":is(")
        .and_then(|rest| rest.strip_suffix(')'));
    inside.unwrap_or(rest)
}

fn is_tag(selector: &str) -> bool {
    selector.chars().all(|letter| letter.is_alphanumeric())
}

impl Writer<'_> {
    /// A script, whole or with some of its slots filled.
    fn script_in(&mut self, expr: &Expr) -> Option<Script> {
        match expr {
            Expr::Reference(reference) => self.script_in(&reference.expr),
            Expr::Paren(inner) => self.script_in(&inner.expr),
            Expr::Lit(literal) => {
                let syn::Lit::Str(text) = &literal.lit else {
                    return None;
                };
                let text = text.value();
                let is_script = text.contains("document.");
                is_script.then(|| Script {
                    text,
                    slots: Vec::new(),
                    by_hand: None,
                })
            }
            Expr::Path(path) => {
                if let Some(name) = path.path.get_ident()
                    && let Some(script) = self.scripts.get(&name.to_string())
                {
                    return Some(script.clone());
                }
                let Some(Entry::Value(_, id)) = self.resolved(&path.path) else {
                    return None;
                };
                let text = self.rules.scripts.get(&*id)?.clone();
                let by_hand = self.function_for_script(&id);
                Some(Script {
                    text,
                    slots: Vec::new(),
                    by_hand,
                })
            }
            Expr::Macro(found) => self.script_made(&found.mac),
            Expr::MethodCall(call) if call.method == "replace" => {
                let mut script = self.script_in(&call.receiver)?;
                let slot = self.known_text(call.args.first()?)?;
                let value = self.bare_value(call.args.get(1)?);
                script.slots.push((slot, value));
                Some(script)
            }
            Expr::MethodCall(call) => {
                let is_same = matches!(call.method.to_string().as_str(), "clone" | "as_str");
                is_same.then(|| self.script_in(&call.receiver))?
            }
            Expr::Call(call) => {
                let is_run = text_of(&call.func).ends_with("eval");
                is_run.then(|| self.script_in(call.args.first()?))?
            }
            _ => None,
        }
    }

    fn function_for_script(&self, id: &str) -> Option<ScriptByHand> {
        let (module, constant) = id.rsplit_once("::")?;
        let name = format!("{}_script", constant.to_lowercase());
        let pieces = self.rules.by_hand.of(module)?;
        let found = pieces.named(&name).into_iter().next()?;
        let syn::Item::Fn(function) = found else {
            return None;
        };
        let is_here = module == self.module;
        let path = match is_here {
            true => name,
            false => format!("{module}::{name}"),
        };
        let output = text_of(&function.sig.output);
        Some(ScriptByHand {
            path: syn::parse_str(&path).ok()?,
            arity: function.sig.inputs.len(),
            talks: output.ends_with("Script"),
        })
    }

    /// `document::eval(&SCRIPT.replace("__ID__", id))` is `script_script(id)`.
    pub(super) fn script_by_hand(&mut self, given: &Expr) -> Option<Expr> {
        let script = self.script_in(given)?;
        let by_hand = script.by_hand.clone()?;
        Some(self.call_by_hand(&by_hand, &script, None))
    }

    fn call_by_hand(
        &mut self,
        by_hand: &ScriptByHand,
        script: &Script,
        sent: Option<&Expr>,
    ) -> Expr {
        let mut given = script.slots.clone();
        if let Some(sent) = sent {
            given.extend(received_in(&script.text, sent));
        }
        if given.len() > by_hand.arity {
            given.retain(|(name, _)| !is_scope_name(name));
        }
        if given.len() != by_hand.arity {
            self.stop("a script by hand that takes other values");
        }
        let mut values = Vec::new();
        for (_, value) in &given {
            values.push(self.lent_script_value(value));
        }
        let path = &by_hand.path;
        syn::parse_quote!(#path(#(#values),*))
    }

    fn lent_script_value(&mut self, value: &Expr) -> Expr {
        let kind = self.type_of(value);
        let is_text = kind.is_some_and(|kind| self.types.leaf_of(kind).is_some());
        match is_text {
            true => self.lent_value(value),
            false => self.expr(value),
        }
    }

    /// `format!("document.getElementById({id:?})?.focus()")`
    fn script_made(&mut self, found: &syn::Macro) -> Option<Script> {
        if !found.path.is_ident("format") {
            return None;
        }
        let format = self.facts.format_of(found)?;
        let mut script = Script {
            text: String::new(),
            slots: Vec::new(),
            by_hand: None,
        };
        for part in &format.text.parts {
            match part {
                Part::Raw(raw) => script.text.push_str(raw),
                Part::Value { expr, .. } => {
                    let slot = format!("__HOLE{}__", script.slots.len());
                    script.text.push_str(&slot);
                    script.slots.push((slot, expr.clone()));
                }
            }
        }
        script.text.contains("document.").then_some(script)
    }

    fn known_text(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                syn::Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            Expr::Path(path) => match self.resolved(&path.path)? {
                Entry::Value(_, id) => self.rules.texts.get(&*id).cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    /// `&index.to_string()` is `index`, and `format!("{mark:?}")` is `mark`.
    fn bare_value(&mut self, expr: &Expr) -> Expr {
        match expr {
            Expr::Reference(reference) => self.bare_value(&reference.expr),
            Expr::MethodCall(call) if call.method == "to_string" => self.bare_value(&call.receiver),
            Expr::Path(path) => {
                let quoted = path.path.get_ident().map(|name| name.to_string());
                let quoted = quoted.and_then(|name| self.quoted_texts.get(&name).cloned());
                quoted.unwrap_or_else(|| expr.clone())
            }
            Expr::Macro(found) => self.quoted_name(&found.mac).unwrap_or_else(|| expr.clone()),
            _ => expr.clone(),
        }
    }

    /// `format!("{mark:?}")` is `mark` between quotes.
    fn quoted_name(&mut self, found: &syn::Macro) -> Option<Expr> {
        let is_format = found.path.is_ident("format");
        if !is_format {
            return None;
        }
        let format = self.facts.format_of(found)?;
        let [Part::Value { expr, format }] = format.text.parts.as_slice() else {
            return None;
        };
        format.contains('?').then(|| expr.clone())
    }

    /// Reads a statement that only prepares or runs a script. The inner list is what is left of
    /// it, empty for a preparation.
    pub(super) fn script_step(&mut self, statement: &Stmt) -> Option<Vec<Stmt>> {
        let value = match statement {
            Stmt::Local(local) => {
                let value = &*local.init.as_ref()?.expr;
                let Pat::Ident(name) = &local.pat else {
                    let is_ignored = matches!(local.pat, Pat::Wild(_));
                    return is_ignored.then(|| self.script_run(value))?;
                };
                let name = name.ident.to_string();
                let script = self.script_in(value);
                self.scripts.remove(&name);
                self.quoted_texts.remove(&name);
                if only_mounts(value) {
                    self.mounted_locals.insert(name);
                    return Some(Vec::new());
                }
                let fills_slot = self.replaced.contains(&name);
                if let (Expr::Macro(found), true) = (value, fills_slot)
                    && let Some(quoted) = self.quoted_name(&found.mac)
                {
                    self.quoted_texts.insert(name, quoted);
                    return Some(Vec::new());
                }
                let script = script?;
                let is_run = matches!(value, Expr::Call(_));
                let talks = script.by_hand.as_ref().is_some_and(|known| known.talks);
                if talks && is_run {
                    return None;
                }
                self.scripts.insert(name, script);
                return Some(Vec::new());
            }
            Stmt::Expr(value, _) => value,
            _ => return None,
        };
        self.script_run(value)
    }

    fn script_run(&mut self, value: &Expr) -> Option<Vec<Stmt>> {
        let (script, sent) = match value {
            // A script by hand is not told which item it runs for.
            Expr::MethodCall(call) if call.method == "send" && sends_mark(call) => {
                let Some(script) = self.script_in(&call.receiver) else {
                    return Some(Vec::new());
                };
                (script, call.args.first().cloned())
            }
            Expr::MethodCall(call) if call.method == "send" => {
                (self.script_in(&call.receiver)?, call.args.first().cloned())
            }
            Expr::Call(call) if text_of(&call.func).ends_with("eval") => {
                (self.script_in(value)?, None)
            }
            Expr::Call(call) => self.handed_script(call.args.iter())?,
            Expr::MethodCall(call) => self.handed_script(call.args.iter())?,
            _ => return None,
        };
        if let Some(by_hand) = script.by_hand.clone() {
            let waits = script.text.contains(RECEIVED) && sent.is_none();
            if by_hand.talks || waits {
                return None;
            }
            let run = self.call_by_hand(&by_hand, &script, sent.as_ref());
            return Some(vec![syn::parse_quote!(#run;)]);
        }
        let text = script.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let waits = text.contains("dioxus.recv") && sent.is_none();
        if waits {
            return None;
        }
        let Some(code) = self.script_written(&text, &script.slots, sent.as_ref()) else {
            let shown: String = text.chars().take(90).collect();
            self.stop(format!("script: {shown}"));
            return Some(Vec::new());
        };
        if code.is_empty() {
            return Some(Vec::new());
        }
        Some(vec![syn::parse_quote!(#code;)])
    }

    /// `run_on_field(FOCUS, id)`: the small function in between only runs what it is given.
    fn handed_script<'e>(
        &mut self,
        arguments: impl Iterator<Item = &'e Expr>,
    ) -> Option<(Script, Option<Expr>)> {
        let mut script = None;
        let mut others: Vec<Expr> = Vec::new();
        for argument in arguments {
            match self.script_in(argument) {
                Some(found) => script = Some(found),
                None => others.push(argument.clone()),
            }
        }
        let mut script = script?;
        let is_sent = script.text.contains("dioxus.recv");
        if is_sent {
            let sent = match others.len() {
                1 => others.remove(0),
                _ => syn::parse_quote!((#(#others),*)),
            };
            return Some((script, Some(sent)));
        }
        let slots = slots_in(&script.text);
        if let ([slot], [value]) = (slots.as_slice(), others.as_slice()) {
            script.slots.push((slot.clone(), self.bare_value(value)));
        }
        Some((script, None))
    }

    fn script_written(
        &mut self,
        script: &str,
        slots: &[(String, Expr)],
        sent: Option<&Expr>,
    ) -> Option<TokenStream> {
        if script.contains(CAPTURE) {
            // An element that hears the pointer move keeps it while it is pressed.
            return Some(TokenStream::new());
        }
        let reading = Reading::of(script, sent)?;
        if let [step] = reading.steps.as_slice() {
            match step.as_str() {
                "document.activeElement?.blur()" => return Some(quote!(page::blur())),
                "document.activeElement?.select?.()" => return Some(quote!(page::select_active())),
                // The web edition frees the address of a picked file. Here it is the file's path.
                // A picker opens anew each time, with nothing picked.
                step if step.ends_with(").value = ''") => return Some(TokenStream::new()),
                step if step.starts_with("URL.revokeObjectURL(") => {
                    return Some(TokenStream::new());
                }
                _ => {}
            }
        }
        let mut target: Option<String> = None;
        let mut verb = None;
        let mut range = None;
        for step in &reading.steps {
            let (element, name, given) = step_of(step)?;
            let element = reading.found(&element);
            if target.as_ref().is_some_and(|known| *known != element) {
                return None;
            }
            target = Some(element);
            let next = match name.as_str() {
                "focus" => Verb::Focus,
                "select" => Verb::Select,
                "setSelectionRange" => {
                    let (start, end) = given.split_once(',')?;
                    let start = start.trim();
                    let end = end.trim();
                    let is_end = start == end && reading.found(end).ends_with(".value.length");
                    match is_end {
                        true => Verb::CaretAtEnd,
                        false => {
                            range = Some((start.to_string(), end.to_string()));
                            Verb::SelectRange
                        }
                    }
                }
                "scrollIntoView" => Verb::Reveal,
                "click" => Verb::Click,
                "scrollTo" if given.contains("top: 0") => Verb::ScrollToTop,
                _ => return None,
            };
            verb = match (verb, next) {
                (None, next) => Some(next),
                // A field that is selected has the focus.
                (Some(Verb::Focus), next) => Some(next),
                (Some(known), Verb::Focus) => Some(known),
                (Some(known), next) if known == next => Some(known),
                _ => return None,
            };
        }
        let holes = Holes {
            slots,
            received: &reading.received,
        };
        let name = self.name_in(&target?, &holes)?;
        let (by, given) = match &name {
            Name::Id(given) => ("id", given),
            Name::Selector(given) => ("on", given),
        };
        let action = match verb? {
            Verb::Focus => "focus",
            Verb::Select => "select",
            Verb::CaretAtEnd => "caret_at_end",
            Verb::Reveal => "reveal",
            Verb::Click => "click",
            Verb::ScrollToTop => "scroll_to_top",
            Verb::SelectRange => {
                let (start, end) = range?;
                let start = holes.value(&start)?;
                let end = holes.value(&end)?;
                let start = self.expr(&start);
                let end = self.expr(&end);
                let act = format_ident!("select_range_{}", by);
                return Some(quote!(page::#act(#given, #start, #end)));
            }
        };
        let act = format_ident!("{}_{}", action, by);
        Some(quote!(page::#act(#given)))
    }

    fn name_in(&mut self, element: &str, holes: &Holes) -> Option<Name> {
        let by_selector = element.rfind("querySelector(");
        let by_id = element.rfind("getElementById(");
        let at = by_selector.max(by_id)?;
        let open = at + element[at..].find('(')? + 1;
        let given = argument_at(element, open)?;
        let after = &element[open + given.len()..];
        if is_relative(after) {
            return None;
        }
        let is_id = by_id > by_selector;
        if is_id {
            return Some(Name::Id(self.lent_name(&given, holes)?));
        }
        let before = &element[..at];
        let plain = given.trim_matches(['\'', '"', '`']);
        let is_inside_id = is_tag(plain) && before.contains("getElementById(");
        if is_inside_id && !is_relative(before) {
            // The first field of a named box: the box gives its focus to it.
            return self.name_in(before, holes);
        }
        if is_relative(before) && is_tag(plain) {
            return None;
        }
        Some(Name::Selector(self.lent_name(&given, holes)?))
    }

    /// A name as a `&str`.
    fn lent_name(&mut self, given: &str, holes: &Holes) -> Option<Expr> {
        let is_quoted = given.starts_with(['\'', '"', '`']);
        if !is_quoted {
            let value = holes.value(given)?;
            return Some(self.lent_value(&value));
        }
        let inside = &given[1..given.len() - 1];
        let inside = inside.replace("\\\"", "\"").replace("\\'", "'");
        let inside = without_scope(&inside).to_string();
        let mut literal = String::new();
        let mut values: Vec<Expr> = Vec::new();
        let mut rest = inside.as_str();
        while let Some((start, end, name)) = next_hole(rest) {
            literal.push_str(&rest[..start]);
            let value = holes.value(&name)?;
            literal.push_str("{}");
            values.push(value);
            rest = &rest[end..];
        }
        literal.push_str(rest);
        let is_lone = literal == "{}";
        match (values.len(), is_lone) {
            (0, _) => Some(syn::parse_quote!(#literal)),
            (_, true) => Some(self.lent_value(&values[0])),
            _ => {
                let mut shown = Vec::new();
                for value in &values {
                    let is_name =
                        matches!(value, Expr::Path(path) if path.path.get_ident().is_some());
                    let value = self.expr(value);
                    if is_name && matches!(&value, Expr::Path(_)) {
                        let name = text_of(&value);
                        literal = literal.replacen("{}", &format!("{{{name}}}"), 1);
                        continue;
                    }
                    literal = literal.replacen("{}", "{\u{0}}", 1);
                    shown.push(value);
                }
                let literal = literal.replace('\u{0}', "");
                Some(syn::parse_quote!(&format!(#literal #(, #shown)*)))
            }
        }
    }

    pub(super) fn lent_value(&mut self, value: &Expr) -> Expr {
        let kind = self.type_of(value);
        let is_static = kind.and_then(|kind| self.types.text_kind(kind));
        let is_static = is_static == Some(super::super::types::TextKind::Static);
        let is_lent = kind
            .is_some_and(|kind| self.types.is_borrowed_text(kind) || self.types.is_reference(kind));
        let is_literal = matches!(value, Expr::Lit(_));
        let written = self.expr(value);
        match is_static || is_lent || is_literal {
            true => written,
            false => syn::parse_quote!(&#written),
        }
    }

    fn script_behind(&self, block: &Block) -> Option<String> {
        let code = text_of(block);
        let is_script = code.contains("eval (");
        if !is_script {
            return None;
        }
        let mut found = Vec::new();
        for word in words_of(block) {
            let Some(Entry::Value(_, id)) = self.index.resolve(&self.module, &[word]) else {
                continue;
            };
            if let Some(script) = self.rules.scripts.get(&*id) {
                found.push(script.clone());
            }
        }
        match found.len() {
            1 => found.pop(),
            _ => None,
        }
    }

    /// The body of a function whose script answers something the runtime knows.
    pub(super) fn scripted(&mut self, function: &Function, block: &Block) -> Option<Block> {
        let script = self.script_behind(block)?;
        let script = script.split_whitespace().collect::<Vec<_>>().join(" ");
        let asks_visible =
            script.contains("return element !== null") && script.contains(":focus-visible");
        if asks_visible {
            return Some(syn::parse_quote!({ page::is_focus_visible() }));
        }
        let is_download = script.contains("link.download") && function.parameters.len() == 2;
        match is_download {
            true => self.download(block),
            false => None,
        }
    }

    /// `let file = (name, text); script.send(file);` becomes `page::download(&file.0, &file.1)`.
    fn download(&mut self, block: &Block) -> Option<Block> {
        let mut written = block.clone();
        let at = written
            .stmts
            .iter()
            .position(|statement| text_of(statement).contains("eval ("))?;
        written.stmts.truncate(at);
        let last = written.stmts.last()?;
        let syn::Stmt::Local(local) = last else {
            return None;
        };
        let Expr::Tuple(tuple) = &*local.init.as_ref()?.expr else {
            return None;
        };
        let [name, text] = tuple.elems.iter().collect::<Vec<_>>()[..] else {
            return None;
        };
        let name = self.receiver(name);
        let text = self.receiver(text);
        written.stmts.pop();
        self.rewrite_block(&mut written);
        written
            .stmts
            .push(syn::parse_quote!(page::download(#name, #text);));
        Some(written)
    }
}

/// The locals that go in the slots of a script: `SCRIPT.replace("__ID__", &id)`.
#[derive(Default)]
pub(super) struct Replaced {
    pub names: HashSet<String>,
}

impl<'ast> Visit<'ast> for Replaced {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let given = call.args.get(1).filter(|_| call.method == "replace");
        if let Some(Expr::Reference(given)) = given
            && let Some(name) = given_name(&given.expr)
        {
            self.names.insert(name);
        }
        visit::visit_expr_method_call(self, call);
    }
}

/// `onmounted(move |event| { presence.on_mounted(event); })`: the marks next to it say as much.
/// `move |event| { session.on_mounted(event.clone()); narrow.on_mounted(event); }`
pub(super) fn is_mounting(closure: &syn::ExprClosure) -> bool {
    let Expr::Block(body) = &*closure.body else {
        return false;
    };
    let statements = &body.block.stmts;
    let only_marks = statements.iter().all(|statement| {
        let Stmt::Expr(Expr::MethodCall(call), _) = statement else {
            return false;
        };
        call.method == "on_mounted"
    });
    only_marks && !statements.is_empty()
}

fn only_mounts(value: &Expr) -> bool {
    let Expr::Call(call) = value else {
        return false;
    };
    let is_attribute = text_of(&call.func)
        .replace(' ', "")
        .ends_with("events::onmounted");
    let Some(Expr::Closure(closure)) = call.args.first() else {
        return false;
    };
    is_attribute && is_mounting(closure)
}

/// `const [mark, id] = await dioxus.recv();`, with what was sent for each name.
fn received_in(script: &str, sent: &Expr) -> Vec<(String, Expr)> {
    let mut reading = Reading {
        names: Vec::new(),
        received: Vec::new(),
        steps: Vec::new(),
    };
    let statements = script.split([';', '\n']).map(str::trim);
    for statement in statements {
        let named = statement
            .strip_suffix(RECEIVED)
            .and_then(|start| start.trim_end().strip_suffix('='))
            .and_then(|start| start.strip_prefix("const "));
        if let Some(name) = named {
            let _ = reading.receive(name.trim(), sent);
            break;
        }
    }
    reading.received
}

fn sends_mark(call: &syn::ExprMethodCall) -> bool {
    let sent = call.args.first().and_then(given_name);
    sent.is_some_and(|name| is_scope_name(&name))
}

fn is_scope_name(name: &str) -> bool {
    let name = name.trim_matches('_').to_lowercase();
    name == "mark"
}

struct Holes<'a> {
    slots: &'a [(String, Expr)],
    received: &'a [(String, Expr)],
}

impl Holes<'_> {
    fn value(&self, name: &str) -> Option<Expr> {
        let name = name.trim();
        let mut known = self.slots.iter().chain(self.received);
        known
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.clone())
    }
}

/// The next `${name}` or `__NAME__`, with where it starts and ends.
fn next_hole(text: &str) -> Option<(usize, usize, String)> {
    let named = text.find("${");
    let slot = text.find("__");
    let is_named = named.is_some_and(|named| slot.is_none_or(|slot| named < slot));
    if is_named {
        let start = named?;
        let end = start + text[start..].find('}')?;
        let name = text[start + 2..end].to_string();
        return Some((start, end + 1, name));
    }
    let start = slot?;
    let end = start + 2 + text[start + 2..].find("__")? + 2;
    Some((start, end, text[start..end].to_string()))
}

fn slots_in(script: &str) -> Vec<String> {
    let mut slots: Vec<String> = Vec::new();
    let mut rest = script;
    while let Some(start) = rest.find("__") {
        let Some(length) = rest[start + 2..].find("__") else {
            break;
        };
        let end = start + 2 + length + 2;
        let slot = rest[start..end].to_string();
        if !slots.contains(&slot) {
            slots.push(slot);
        }
        rest = &rest[end..];
    }
    slots
}
