//! `cargo xtask sync-merge` writes the class groups that `cn` merges with,
//! `crates/core/src/merge/generated.rs`, from:
//!
//! - the default config of tailwind-merge, at the version ndekoui's
//!   `pnpm-lock.yaml` locks, read from its npm tarball;
//! - the extension that ndekoui's `registry/ndeko/lib/utils.ts` gives it, at
//!   the commit `parity.json` follows: the ten hairline classes.
//!
//! The config is read as tailwind-merge writes it, with the scales and the
//! theme values put in place, so the groups keep its order: a later group
//! takes a class that two groups list, and an earlier validator is tried
//! first.
//!
//! With `--check`, nothing is written, and the task fails when the file
//! differs.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::literal::{self, Element, Expr};
use crate::npm::{self, Tarball};
use crate::upstream::Upstream;
use crate::workspace::{self, is_unchanged};

pub const PACKAGE: &str = "tailwind-merge";
const LOCK_FILE: &str = "pnpm-lock.yaml";
const UTILS_FILE: &str = "registry/ndeko/lib/utils.ts";
const DEFAULT_CONFIG: &str = "package/src/lib/default-config.ts";
const TARGET: &str = "crates/core/src/merge/generated.rs";
const EXTEND_CALL: &str = "extendTailwindMerge";
const VALIDATOR_MODULE: &str = "./validators";
const THEME_MODULE: &str = "./from-theme";
const TYPE_MODULE: &str = "./types";
const THEME_GETTER: &str = "fromTheme";
/// Scales call other scales, and theme values could name other theme values.
/// The default config nests two deep.
const MAX_DEPTH: usize = 8;

/// The validators `crates/core` ports, by their name in tailwind-merge.
const VALIDATORS: [&str; 25] = [
    "isAny",
    "isAnyNonArbitrary",
    "isArbitraryFamilyName",
    "isArbitraryImage",
    "isArbitraryLength",
    "isArbitraryNumber",
    "isArbitraryPosition",
    "isArbitraryShadow",
    "isArbitrarySize",
    "isArbitraryValue",
    "isArbitraryVariable",
    "isArbitraryVariableFamilyName",
    "isArbitraryVariableImage",
    "isArbitraryVariableLength",
    "isArbitraryVariablePosition",
    "isArbitraryVariableShadow",
    "isArbitraryVariableSize",
    "isArbitraryVariableWeight",
    "isArbitraryWeight",
    "isFraction",
    "isInteger",
    "isNamedContainerQuery",
    "isNumber",
    "isPercent",
    "isTshirtSize",
];

/// A value of the config, once the scales are called and the spreads spread.
enum Value {
    Text(String),
    Number,
    /// A validator, by its name in `crates/core`.
    Validator(String),
    /// A theme value, by its key.
    Theme(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// What a name of the config stands for.
enum Binding<'a> {
    Validator(String),
    ThemeGetter,
    Theme(String),
    Scale(&'a Expr),
}

/// One entry of a class group, as `crates/core` reads it.
enum Definition {
    Class(String),
    Value(String),
    Prefix(String, Vec<Definition>),
}

/// The parts of tailwind-merge's config that `cn` uses.
struct MergeConfig {
    class_groups: Vec<(String, Vec<Definition>)>,
    conflicting_class_groups: Vec<(String, Vec<String>)>,
    conflicting_class_group_modifiers: Vec<(String, Vec<String>)>,
    postfix_lookup_class_groups: Vec<String>,
    order_sensitive_modifiers: Vec<String>,
}

struct Settings {
    workspace: PathBuf,
    ndekoui: PathBuf,
    tailwind_merge: Option<PathBuf>,
    check: bool,
}

impl Settings {
    fn parse(options: &[String]) -> Result<Self, String> {
        let workspace = workspace::root()?;
        let mut ndekoui = workspace::default_ndekoui(&workspace)?;
        let mut tailwind_merge = None;
        let mut check = false;

        let mut remaining = options.iter();
        while let Some(option) = remaining.next() {
            match option.as_str() {
                "--check" => check = true,
                "--ndekoui" => {
                    let path = remaining.next().ok_or("--ndekoui needs a path")?;
                    ndekoui = PathBuf::from(path);
                }
                "--tailwind-merge" => {
                    let path = remaining.next().ok_or("--tailwind-merge needs a path")?;
                    tailwind_merge = Some(PathBuf::from(path));
                }
                _ => return Err(format!("Unknown option for sync-merge: {option}")),
            }
        }

        Ok(Self {
            workspace,
            ndekoui,
            tailwind_merge,
            check,
        })
    }
}

pub fn run(options: &[String]) -> Result<(), String> {
    let settings = Settings::parse(options)?;
    let upstream = Upstream::from_parity(&settings.workspace, settings.ndekoui)?;
    let lock = read_text(&upstream, LOCK_FILE)?;
    let locked = npm::locked(&lock, PACKAGE)?;
    let Some(tarball) = settings.tailwind_merge else {
        let url = locked.tarball_url();
        return Err(format!(
            "Pass the tarball ndekoui locks with --tailwind-merge <path>. Download it from {url}"
        ));
    };
    let Tarball {
        copyright,
        mut files,
    } = locked.open(&tarball, is_default_config)?;
    let source = files
        .remove(DEFAULT_CONFIG)
        .ok_or("The tarball has no src/lib/default-config.ts")?;
    let mut config = read_default_config(&source)?;
    let utils = read_text(&upstream, UTILS_FILE)?;
    let extension = read_extension(&utils)?;
    extend(&mut config, extension);

    let header = header(&locked.version, &copyright);
    let content = render(&header, &config)?;
    let path = settings.workspace.join(TARGET);
    if settings.check {
        return check(&path, &content);
    }
    let outcome = write(&path, &content)?;
    let group_count = config.class_groups.len();
    let version = &locked.version;
    let commit = upstream.commit();
    println!("{group_count} class groups from {PACKAGE} {version} and ndekoui {commit}, {outcome}");
    Ok(())
}

fn read_text(upstream: &Upstream, path: &str) -> Result<String, String> {
    let bytes = upstream.read(path)?;
    String::from_utf8(bytes).map_err(|error| format!("{path} is not UTF-8: {error}"))
}

fn is_default_config(path: &str) -> bool {
    path == DEFAULT_CONFIG
}

fn read_default_config(source: &str) -> Result<MergeConfig, String> {
    let module = literal::parse_function_module(source)
        .map_err(|error| format!("Cannot read default-config.ts. {error}"))?;
    let mut bindings = HashMap::new();
    for (name, from) in &module.imports {
        let binding = import_binding(name, from)?;
        if let Some(binding) = binding {
            bindings.insert(name.clone(), binding);
        }
    }
    for (name, expression) in &module.bindings {
        let binding = const_binding(name, expression, &bindings)?;
        bindings.insert(name.clone(), binding);
    }
    let returned = evaluate(&module.returned, &bindings, 0)?;
    config_of(returned)
}

fn import_binding(name: &str, from: &str) -> Result<Option<Binding<'static>>, String> {
    match from {
        VALIDATOR_MODULE => {
            let is_ported = VALIDATORS.contains(&name);
            if !is_ported {
                return Err(format!(
                    "The default config uses the validator {name}, which crates/core does not port yet. Port it first."
                ));
            }
            let core_name = name.strip_prefix("is").unwrap_or(name);
            let binding = Binding::Validator(core_name.to_string());
            Ok(Some(binding))
        }
        THEME_MODULE if name == THEME_GETTER => Ok(Some(Binding::ThemeGetter)),
        TYPE_MODULE => Ok(None),
        _ => Err(format!(
            "The default config imports {name} from {from}, which sync-merge does not read"
        )),
    }
}

/// A scale, `() => [...]`, or a theme value, `fromTheme('key')`.
fn const_binding<'a>(
    name: &str,
    expression: &'a Expr,
    bindings: &HashMap<String, Binding<'a>>,
) -> Result<Binding<'a>, String> {
    let unknown = format!("The default config binds {name} in a way sync-merge does not read");
    match expression {
        Expr::Arrow(body) => {
            let body: &Expr = body;
            Ok(Binding::Scale(body))
        }
        Expr::Call(callee, arguments) => {
            let binding = bindings.get(callee);
            let is_theme_getter = matches!(binding, Some(Binding::ThemeGetter));
            let [Expr::Text(key)] = arguments.as_slice() else {
                return Err(unknown);
            };
            if !is_theme_getter {
                return Err(unknown);
            }
            Ok(Binding::Theme(key.clone()))
        }
        _ => Err(unknown),
    }
}

fn evaluate(
    expression: &Expr,
    bindings: &HashMap<String, Binding>,
    depth: usize,
) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err("The scales of the default config call each other too deep".to_string());
    }
    match expression {
        Expr::Text(text) => Ok(Value::Text(text.clone())),
        Expr::Number => Ok(Value::Number),
        Expr::Name(name) => named_value(name, bindings),
        Expr::Call(callee, arguments) => {
            let binding = bindings.get(callee);
            let Some(Binding::Scale(body)) = binding else {
                return Err(format!("{callee}() is not a scale of the default config"));
            };
            let has_arguments = !arguments.is_empty();
            if has_arguments {
                return Err(format!("{callee}() takes no argument"));
            }
            evaluate(body, bindings, depth + 1)
        }
        Expr::Arrow(_) => Err("The default config holds a function without a name".to_string()),
        Expr::Array(elements) => array_value(elements, bindings, depth),
        Expr::Object(entries) => object_value(entries, bindings, depth),
    }
}

fn named_value(name: &str, bindings: &HashMap<String, Binding>) -> Result<Value, String> {
    let binding = bindings.get(name);
    match binding {
        Some(Binding::Validator(validator)) => Ok(Value::Validator(validator.clone())),
        Some(Binding::Theme(key)) => Ok(Value::Theme(key.clone())),
        _ => Err(format!("`{name}` is not a value sync-merge can read")),
    }
}

fn array_value(
    elements: &[Element],
    bindings: &HashMap<String, Binding>,
    depth: usize,
) -> Result<Value, String> {
    let mut values = Vec::new();
    for element in elements {
        match element {
            Element::Item(expression) => {
                let value = evaluate(expression, bindings, depth)?;
                values.push(value);
            }
            Element::Spread(expression) => {
                let spread = evaluate(expression, bindings, depth)?;
                let Value::Array(items) = spread else {
                    return Err(
                        "The default config spreads something other than an array".to_string()
                    );
                };
                values.extend(items);
            }
        }
    }
    Ok(Value::Array(values))
}

fn object_value(
    entries: &[(String, Expr)],
    bindings: &HashMap<String, Binding>,
    depth: usize,
) -> Result<Value, String> {
    let mut seen = HashSet::new();
    let mut values = Vec::new();
    for (key, expression) in entries {
        check_key(key)?;
        let is_new = seen.insert(key.as_str());
        if !is_new {
            return Err(format!("The key {key} appears twice in one object"));
        }
        let value = evaluate(expression, bindings, depth)?;
        values.push((key.clone(), value));
    }
    Ok(Value::Object(values))
}

/// JavaScript walks the keys that read as array indexes first, whatever the
/// written order. No config uses one, so one stops the task instead of being
/// walked out of order.
fn check_key(key: &str) -> Result<(), String> {
    let has_text = !key.is_empty();
    let has_only_digits = key.bytes().all(|byte| byte.is_ascii_digit());
    let is_index = has_text && has_only_digits;
    if is_index {
        return Err(format!(
            "The key {key} reads as an array index, which JavaScript walks first"
        ));
    }
    Ok(())
}

fn config_of(returned: Value) -> Result<MergeConfig, String> {
    let Value::Object(entries) = returned else {
        return Err("The default config does not return an object".to_string());
    };
    let mut theme = None;
    let mut class_groups = None;
    let mut conflicting_class_groups = None;
    let mut conflicting_class_group_modifiers = None;
    let mut postfix_lookup_class_groups = None;
    let mut order_sensitive_modifiers = None;
    for (key, value) in entries {
        match key.as_str() {
            "cacheSize" => {}
            "theme" => theme = Some(arrays_by_key(value, &key)?),
            "classGroups" => class_groups = Some(arrays_by_key(value, &key)?),
            "conflictingClassGroups" => conflicting_class_groups = Some(texts_by_key(value, &key)?),
            "conflictingClassGroupModifiers" => {
                conflicting_class_group_modifiers = Some(texts_by_key(value, &key)?);
            }
            "postfixLookupClassGroups" => postfix_lookup_class_groups = Some(texts(value, &key)?),
            "orderSensitiveModifiers" => order_sensitive_modifiers = Some(texts(value, &key)?),
            _ => {
                return Err(format!(
                    "The default config sets {key}, which sync-merge does not read"
                ));
            }
        }
    }

    let theme = theme.ok_or("The default config has no theme")?;
    let theme: HashMap<String, Vec<Value>> = theme.into_iter().collect();
    let raw_groups = class_groups.ok_or("The default config has no classGroups")?;
    let mut class_groups = Vec::new();
    for (id, values) in raw_groups {
        let definitions = definitions_of(&values, &theme, 0)?;
        class_groups.push((id, definitions));
    }
    Ok(MergeConfig {
        class_groups,
        conflicting_class_groups: conflicting_class_groups
            .ok_or("The default config has no conflictingClassGroups")?,
        conflicting_class_group_modifiers: conflicting_class_group_modifiers
            .ok_or("The default config has no conflictingClassGroupModifiers")?,
        postfix_lookup_class_groups: postfix_lookup_class_groups
            .ok_or("The default config has no postfixLookupClassGroups")?,
        order_sensitive_modifiers: order_sensitive_modifiers
            .ok_or("The default config has no orderSensitiveModifiers")?,
    })
}

/// An object whose values are arrays, such as `classGroups`.
fn arrays_by_key(value: Value, what: &str) -> Result<Vec<(String, Vec<Value>)>, String> {
    let Value::Object(entries) = value else {
        return Err(format!("{what} is not an object"));
    };
    let mut arrays = Vec::new();
    for (key, entry) in entries {
        let Value::Array(items) = entry else {
            return Err(format!("{key} in {what} is not an array"));
        };
        arrays.push((key, items));
    }
    Ok(arrays)
}

/// An object whose values are arrays of strings, such as
/// `conflictingClassGroups`.
fn texts_by_key(value: Value, what: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    let arrays = arrays_by_key(value, what)?;
    let mut lists = Vec::new();
    for (key, items) in arrays {
        let array = Value::Array(items);
        let list = texts(array, &key)?;
        lists.push((key, list));
    }
    Ok(lists)
}

fn texts(value: Value, what: &str) -> Result<Vec<String>, String> {
    let Value::Array(items) = value else {
        return Err(format!("{what} is not an array"));
    };
    let mut list = Vec::new();
    for item in items {
        let Value::Text(text) = item else {
            return Err(format!("{what} holds something other than a string"));
        };
        list.push(text);
    }
    Ok(list)
}

/// The entries of a class group, with each theme value put in its place, as
/// tailwind-merge's class map reads it.
fn definitions_of(
    values: &[Value],
    theme: &HashMap<String, Vec<Value>>,
    depth: usize,
) -> Result<Vec<Definition>, String> {
    if depth > MAX_DEPTH {
        return Err("The theme values of the default config name each other too deep".to_string());
    }
    let mut definitions = Vec::new();
    for value in values {
        match value {
            Value::Text(class) => definitions.push(Definition::Class(class.clone())),
            Value::Validator(validator) => definitions.push(Definition::Value(validator.clone())),
            Value::Theme(key) => {
                // fromTheme gives an empty list for a key the theme lacks.
                let themed = theme.get(key);
                let themed_values = themed.map(Vec::as_slice).unwrap_or_default();
                let expanded = definitions_of(themed_values, theme, depth + 1)?;
                definitions.extend(expanded);
            }
            Value::Object(entries) => {
                for (prefix, nested) in entries {
                    let Value::Array(items) = nested else {
                        return Err(format!("The classes under {prefix} are not an array"));
                    };
                    let inner = definitions_of(items, theme, depth)?;
                    let definition = Definition::Prefix(prefix.clone(), inner);
                    definitions.push(definition);
                }
            }
            Value::Number | Value::Array(_) => {
                return Err("A class group holds a number or an array".to_string());
            }
        }
    }
    Ok(definitions)
}

/// The class groups ndekoui's `cn` adds to, from `extendTailwindMerge({ extend:
/// { classGroups } })`.
fn read_extension(utils: &str) -> Result<Vec<(String, Vec<Definition>)>, String> {
    let argument = literal::only_argument(utils, EXTEND_CALL)
        .map_err(|error| format!("Cannot read ndekoui's {UTILS_FILE}. {error}"))?;
    let no_bindings = HashMap::new();
    let value = evaluate(&argument, &no_bindings, 0)?;
    let extend = only_entry(value, "extend")?;
    let class_groups = only_entry(extend, "classGroups")?;
    let groups = arrays_by_key(class_groups, "the classGroups of ndekoui's cn")?;
    let no_theme = HashMap::new();
    let mut extension = Vec::new();
    for (id, values) in groups {
        let definitions = definitions_of(&values, &no_theme, 0)?;
        extension.push((id, definitions));
    }
    Ok(extension)
}

/// The value of an object that holds `key` alone: ndekoui's `cn` extends the
/// class groups only, and anything more needs porting first.
fn only_entry(value: Value, key: &str) -> Result<Value, String> {
    let refusal = format!("ndekoui's cn sets more than {key}, which sync-merge does not port yet");
    let Value::Object(mut entries) = value else {
        return Err(refusal);
    };
    let has_one_entry = entries.len() == 1;
    let first = entries.first();
    let first_key = first.map(|(found, _)| found.as_str());
    let is_key = first_key == Some(key);
    let is_only_key = has_one_entry && is_key;
    if !is_only_key {
        return Err(refusal);
    }
    let (_, entry) = entries.remove(0);
    Ok(entry)
}

/// tailwind-merge appends the classes of an extension to the group they
/// name, or adds the group last.
fn extend(config: &mut MergeConfig, extension: Vec<(String, Vec<Definition>)>) {
    for (id, definitions) in extension {
        let groups = config.class_groups.iter_mut();
        let mut matching = groups.filter(|(group, _)| *group == id);
        let existing = matching.next();
        match existing {
            Some((_, current)) => current.extend(definitions),
            None => config.class_groups.push((id, definitions)),
        }
    }
}

fn header(version: &str, copyright: &str) -> String {
    format!(
        "//! Generated by `cargo xtask sync-merge` from the default config of
//! tailwind-merge and the extension in ndekoui's
//! `registry/ndeko/lib/utils.ts`. Do not edit by hand.
//!
//! Class groups: `{PACKAGE}` {version}, MIT License, {copyright}.
//! THIRD_PARTY_NOTICES.md holds the full notice.
"
    )
}

/// The Rust file, laid out by rustfmt so `cargo fmt --check` accepts it.
fn render(header: &str, config: &MergeConfig) -> Result<String, String> {
    let mut source = String::from(header);
    source.push_str(
        "
use super::config::{Config, Definition as D};
use super::validators::Validator as V;

pub static CONFIG: Config = Config {
class_groups: &[
",
    );
    for (id, definitions) in &config.class_groups {
        let rendered = render_definitions(definitions);
        let line = format!("({id:?}, &[{rendered}]),\n");
        source.push_str(&line);
    }
    source.push_str("],\n");
    push_lists(
        &mut source,
        "conflicting_class_groups",
        &config.conflicting_class_groups,
    );
    push_lists(
        &mut source,
        "conflicting_class_group_modifiers",
        &config.conflicting_class_group_modifiers,
    );
    let postfix_groups = quoted_list(&config.postfix_lookup_class_groups);
    let postfix_line = format!("postfix_lookup_class_groups: &[{postfix_groups}],\n");
    source.push_str(&postfix_line);
    let modifiers = quoted_list(&config.order_sensitive_modifiers);
    let modifiers_line = format!("order_sensitive_modifiers: &[{modifiers}],\n");
    source.push_str(&modifiers_line);
    source.push_str("};\n");
    rustfmt(&source)
}

fn render_definitions(definitions: &[Definition]) -> String {
    let mut parts = Vec::new();
    for definition in definitions {
        let part = match definition {
            Definition::Class(class) => format!("D::Class({class:?})"),
            Definition::Value(validator) => format!("D::Value(V::{validator})"),
            Definition::Prefix(prefix, nested) => {
                let inner = render_definitions(nested);
                format!("D::Prefix({prefix:?}, &[{inner}])")
            }
        };
        parts.push(part);
    }
    parts.join(", ")
}

fn push_lists(source: &mut String, field: &str, lists: &[(String, Vec<String>)]) {
    let opening = format!("{field}: &[\n");
    source.push_str(&opening);
    for (id, groups) in lists {
        let quoted = quoted_list(groups);
        let line = format!("({id:?}, &[{quoted}]),\n");
        source.push_str(&line);
    }
    source.push_str("],\n");
}

fn quoted_list(texts: &[String]) -> String {
    let mut parts = Vec::new();
    for text in texts {
        let quoted = format!("{text:?}");
        parts.push(quoted);
    }
    parts.join(", ")
}

fn rustfmt(source: &str) -> Result<String, String> {
    let mut command = Command::new("rustfmt");
    command.args(["--edition", "2024", "--emit", "stdout"]);
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("Cannot run rustfmt: {error}"))?;
    let mut input = child.stdin.take().ok_or("rustfmt has no input")?;
    input
        .write_all(source.as_bytes())
        .map_err(|error| format!("Cannot write to rustfmt: {error}"))?;
    drop(input);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("rustfmt failed: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("rustfmt refused the generated file:\n{stderr}"));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("rustfmt wrote no UTF-8: {error}"))
}

fn write(path: &Path, content: &str) -> Result<&'static str, String> {
    if is_unchanged(path, content.as_bytes()) {
        return Ok("unchanged");
    }
    let folder = path.parent().ok_or("The target has no folder")?;
    let shown_folder = folder.display();
    fs::create_dir_all(folder).map_err(|error| format!("Cannot create {shown_folder}: {error}"))?;
    let shown = path.display();
    fs::write(path, content).map_err(|error| format!("Cannot write {shown}: {error}"))?;
    Ok("written")
}

fn check(path: &Path, content: &str) -> Result<(), String> {
    if is_unchanged(path, content.as_bytes()) {
        println!("{TARGET} matches tailwind-merge and ndekoui");
        return Ok(());
    }
    Err(format!(
        "{TARGET} is missing or differs from tailwind-merge and ndekoui.\nRun `cargo xtask sync-merge` to write it."
    ))
}
