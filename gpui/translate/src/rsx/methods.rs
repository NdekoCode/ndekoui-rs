//! The results of the methods of Rust and of Dioxus.

use syn::{Expr, ExprMethodCall};

use super::infer::Reader;
use super::types::{Node, TextKind, Type};

impl Reader<'_> {
    pub(super) fn built_in_method(
        &mut self,
        receiver: Type,
        name: &str,
        call: &ExprMethodCall,
    ) -> Type {
        let first = call.args.first();
        if name == "clone" {
            return self.behind_one_reference(receiver);
        }
        if matches!(name, "borrow" | "borrow_mut" | "as_ref" | "as_mut") {
            let is_option = self.types.is_named(receiver, "Option");
            if !is_option {
                return self.types.bare(receiver);
            }
        }
        match self.types.bare_node(receiver).clone() {
            Node::Text(kind, leaf) => self.text_method(receiver, kind, leaf, name, call),
            Node::Data(id, items) => match (&*id, items.len()) {
                ("Option", 1) => self.option_method(items[0], name, call),
                ("Result", 2) => self.result_method(items[0], items[1], name, call),
                ("Vec" | "VecDeque" | "Collected", 1) => {
                    self.list_method(receiver, items[0], name, call)
                }
                ("Iterator" | "Range", 1) => self.iterator_method(items[0], name, call),
                ("Signal" | "CopyValue", 1) => self.signal_method(items[0], name, call),
                ("Callback", 2) => {
                    if name == "call" {
                        self.given(first, Some(items[0]));
                        return items[1];
                    }
                    self.others(call);
                    self.types.open()
                }
                ("HashMap" | "BTreeMap", 2) => self.map_method(items[0], items[1], name, call),
                ("HashSet" | "BTreeSet", 1) => self.set_method(receiver, items[0], name, call),
                ("Guard" | "RefCell" | "Cell", 1) => {
                    self.others(call);
                    match name {
                        "get" | "lock" | "read" | "write" | "borrow" | "borrow_mut" => items[0],
                        _ => self.types.open(),
                    }
                }
                ("bool", _) if matches!(name, "then" | "then_some") => {
                    let inner = match (name, first) {
                        ("then", Some(maker)) => self.made_by(maker),
                        (_, Some(value)) => self.expr(value, None),
                        _ => self.types.open(),
                    };
                    self.types.data("Option", vec![inner])
                }
                (event, _) if is_event(event) => {
                    self.others(call);
                    self.event_method(event, name)
                }
                (other, _) if is_number(other) => {
                    self.others(call);
                    self.number_method(receiver, name)
                }
                _ => {
                    self.others(call);
                    self.common_method(receiver, name)
                }
            },
            Node::Func(_, output) if name == "call" => {
                self.others(call);
                output
            }
            _ => {
                self.others(call);
                self.common_method(receiver, name)
            }
        }
    }

    fn common_method(&mut self, receiver: Type, name: &str) -> Type {
        match name {
            "to_string" | "to_css" => self.types.text(TextKind::Owned),
            "len" | "count" => self.types.plain("usize"),
            "is_empty" | "is_some" | "is_none" | "contains" | "is_ascii_digit" => {
                self.types.plain("bool")
            }
            "to_owned" | "cloned" | "into" => self.types.bare(receiver),
            _ => self.types.open(),
        }
    }

    fn behind_one_reference(&mut self, kind: Type) -> Type {
        match self.types.node(kind).clone() {
            Node::Ref(inner) => inner,
            Node::Text(TextKind::Borrowed, leaf) => self.types.text_of(TextKind::Borrowed, leaf),
            _ => kind,
        }
    }

    fn given(&mut self, argument: Option<&Expr>, expected: Option<Type>) -> Type {
        let Some(argument) = argument else {
            return self.types.open();
        };
        let kind = self.expr(argument, expected);
        if let Some(expected) = expected {
            self.types.unify(expected, kind);
        }
        kind
    }

    fn others(&mut self, call: &ExprMethodCall) {
        for argument in &call.args {
            self.expr(argument, None);
        }
    }

    /// Reads a closure that takes these values, and gives what it returns.
    fn applied(&mut self, closure: Option<&Expr>, inputs: Vec<Type>) -> Type {
        let output = self.types.open();
        let hint = self.types.add(Node::Func(inputs, output));
        self.given(closure, Some(hint));
        output
    }

    fn reference(&mut self, kind: Type) -> Type {
        self.types.add(Node::Ref(kind))
    }

    fn text_method(
        &mut self,
        _receiver: Type,
        kind: TextKind,
        leaf: super::types::Leaf,
        name: &str,
        call: &ExprMethodCall,
    ) -> Type {
        match name {
            "to_string" | "to_owned" | "into" | "into_owned" | "into_string" => {
                return self.types.text_of(TextKind::Owned, leaf);
            }
            "as_str" | "as_ref" | "deref" | "borrow" => {
                let kind = match kind {
                    TextKind::Static => TextKind::Static,
                    _ => TextKind::Borrowed,
                };
                return self.types.text_of(kind, leaf);
            }
            "push_str" => {
                let given = self.expr(&call.args[0], None);
                if let Some(other) = self.types.leaf_of(given) {
                    self.types.join(leaf, other);
                }
                return self.types.unit();
            }
            _ => {}
        }
        for argument in &call.args {
            let is_closure = matches!(argument, Expr::Closure(_));
            if is_closure {
                let letter = self.types.plain("char");
                self.applied(Some(argument), vec![letter]);
                continue;
            }
            let given = self.expr(argument, None);
            self.mark_text(given);
        }
        match name {
            "trim" | "trim_start" | "trim_end" | "trim_start_matches" | "trim_end_matches"
            | "trim_matches" => {
                let kind = match kind {
                    TextKind::Static => TextKind::Static,
                    _ => TextKind::Borrowed,
                };
                self.types.text(kind)
            }
            "to_lowercase" | "to_uppercase" | "replace" | "replacen" | "repeat"
            | "to_ascii_lowercase" | "to_ascii_uppercase" => self.types.text(TextKind::Owned),
            "len" => self.types.plain("usize"),
            "chars" => {
                let item = self.types.plain("char");
                self.types.data("Iterator", vec![item])
            }
            "bytes" | "encode_utf16" => {
                let item = self.types.plain("int");
                self.types.data("Iterator", vec![item])
            }
            "char_indices" => {
                let index = self.types.plain("usize");
                let letter = self.types.plain("char");
                let item = self.types.add(Node::Tuple(vec![index, letter]));
                self.types.data("Iterator", vec![item])
            }
            "split" | "split_whitespace" | "lines" | "rsplit" | "splitn" | "split_inclusive"
            | "split_terminator" => {
                let kind = match kind {
                    TextKind::Static => TextKind::Static,
                    _ => TextKind::Borrowed,
                };
                let item = self.types.text(kind);
                self.types.data("Iterator", vec![item])
            }
            "split_once" | "rsplit_once" => {
                let before = self.types.text(TextKind::Borrowed);
                let after = self.types.text(TextKind::Borrowed);
                let pair = self.types.add(Node::Tuple(vec![before, after]));
                self.types.data("Option", vec![pair])
            }
            "split_at" => {
                let before = self.types.text(TextKind::Borrowed);
                let after = self.types.text(TextKind::Borrowed);
                self.types.add(Node::Tuple(vec![before, after]))
            }
            "strip_prefix" | "strip_suffix" | "get" => {
                let inner = self.types.text(TextKind::Borrowed);
                self.types.data("Option", vec![inner])
            }
            "find" | "rfind" => {
                let inner = self.types.plain("usize");
                self.types.data("Option", vec![inner])
            }
            "parse" => {
                let inner = match &call.turbofish {
                    Some(written) => match written.args.first() {
                        Some(syn::GenericArgument::Type(syn::Type::Path(path))) => {
                            let name = path.path.segments.last().map(|last| last.ident.to_string());
                            self.types.plain(&name.unwrap_or_default())
                        }
                        _ => self.types.open(),
                    },
                    None => self.types.open(),
                };
                let error = self.types.open();
                self.types.data("Result", vec![inner, error])
            }
            "push" | "insert" | "clear" | "truncate" | "insert_str" | "retain" => self.types.unit(),
            "cmp" => self.types.plain("Ordering"),
            _ => self.types.plain("bool"),
        }
    }

    fn option_method(&mut self, inner: Type, name: &str, call: &ExprMethodCall) -> Type {
        let first = call.args.first();
        let second = call.args.iter().nth(1);

        match name {
            "map" => {
                let made = self.applied(first, vec![inner]);
                self.types.data("Option", vec![made])
            }
            "and_then" => self.applied(first, vec![inner]),
            "inspect" => {
                let seen = self.reference(inner);
                self.applied(first, vec![seen]);
                self.types.data("Option", vec![inner])
            }
            "filter" => {
                let seen = self.reference(inner);
                self.applied(first, vec![seen]);
                self.types.data("Option", vec![inner])
            }
            "is_some_and" | "is_none_or" => {
                self.applied(first, vec![inner]);
                self.types.plain("bool")
            }
            "is_some" | "is_none" => self.types.plain("bool"),
            "map_or" => {
                let otherwise = self.given(first, None);
                let made = self.applied(second, vec![inner]);
                self.types.unify(otherwise, made);
                otherwise
            }
            "map_or_else" => {
                let otherwise = self.applied(first, Vec::new());
                let made = self.applied(second, vec![inner]);
                self.types.unify(otherwise, made);
                otherwise
            }
            "unwrap_or" => {
                self.given(first, Some(inner));
                inner
            }
            "unwrap_or_else" => {
                let made = self.applied(first, Vec::new());
                self.types.unify(inner, made);
                inner
            }
            "or" => {
                let given = self.given(first, None);
                let whole = self.types.data("Option", vec![inner]);
                self.types.unify(whole, given);
                whole
            }
            "or_else" => {
                let made = self.applied(first, Vec::new());
                let whole = self.types.data("Option", vec![inner]);
                self.types.unify(whole, made);
                whole
            }
            "unwrap" | "expect" | "unwrap_or_default" => {
                self.others(call);
                inner
            }
            "as_deref" => {
                let seen = match self.types.node(inner).clone() {
                    Node::Text(TextKind::Owned, leaf) => {
                        self.types.text_of(TextKind::Borrowed, leaf)
                    }
                    _ => {
                        let bare = self.types.bare(inner);
                        self.reference(bare)
                    }
                };
                self.types.data("Option", vec![seen])
            }
            "as_ref" | "as_mut" | "iter" => {
                let seen = self.reference(inner);
                let name = match name {
                    "iter" => "Iterator",
                    _ => "Option",
                };
                self.types.data(name, vec![seen])
            }
            "cloned" | "copied" => {
                let plain = self.behind_one_reference(inner);
                self.types.data("Option", vec![plain])
            }
            "take" | "replace" | "xor" => {
                self.given(first, Some(inner));
                self.types.data("Option", vec![inner])
            }
            "insert" | "get_or_insert" => {
                self.given(first, Some(inner));
                inner
            }
            "into_iter" => self.types.data("Iterator", vec![inner]),
            "flatten" => self.types.bare(inner),
            "zip" => {
                let other = self.given(first, None);
                let other = self.types.argument(other, "Option");
                let other = other.unwrap_or_else(|| self.types.open());
                let pair = self.types.add(Node::Tuple(vec![inner, other]));
                self.types.data("Option", vec![pair])
            }
            "ok_or" | "ok_or_else" => {
                self.others(call);
                let error = self.types.open();
                self.types.data("Result", vec![inner, error])
            }
            _ => {
                self.others(call);
                self.types.open()
            }
        }
    }

    fn result_method(
        &mut self,
        inner: Type,
        error: Type,
        name: &str,
        call: &ExprMethodCall,
    ) -> Type {
        let first = call.args.first();
        match name {
            "ok" => self.types.data("Option", vec![inner]),
            "err" => self.types.data("Option", vec![error]),
            "is_ok" | "is_err" => self.types.plain("bool"),
            "map" => {
                let made = self.applied(first, vec![inner]);
                self.types.data("Result", vec![made, error])
            }
            "unwrap_or" => {
                self.given(first, Some(inner));
                inner
            }
            "unwrap" | "expect" | "unwrap_or_default" => {
                self.others(call);
                inner
            }
            "unwrap_or_else" => {
                let made = self.applied(first, vec![error]);
                self.types.unify(inner, made);
                inner
            }
            "is_ok_and" => {
                self.applied(first, vec![inner]);
                self.types.plain("bool")
            }
            _ => {
                self.others(call);
                self.types.open()
            }
        }
    }

    fn list_method(
        &mut self,
        receiver: Type,
        item: Type,
        name: &str,
        call: &ExprMethodCall,
    ) -> Type {
        let first = call.args.first();
        let second = call.args.iter().nth(1);
        let seen = self.reference(item);
        match name {
            "iter" | "iter_mut" => self.types.data("Iterator", vec![seen]),
            "into_iter" => {
                let is_borrowed = matches!(self.types.node(receiver), Node::Ref(_));
                let item = match is_borrowed {
                    true => seen,
                    false => item,
                };
                self.types.data("Iterator", vec![item])
            }
            "drain" => {
                self.others(call);
                self.types.data("Iterator", vec![item])
            }
            "first" | "last" | "first_mut" | "last_mut" => self.types.data("Option", vec![seen]),
            "get" | "get_mut" => {
                let position = self.given(first, None);
                let is_range = self.types.is_named(position, "Range");
                if is_range {
                    let part = self.types.bare(receiver);
                    let part = self.types.add(Node::Ref(part));
                    return self.types.data("Option", vec![part]);
                }
                self.types.data("Option", vec![seen])
            }
            "to_vec" | "to_owned" | "into_vec" | "clone" => self.types.data("Vec", vec![item]),
            "as_slice" | "as_mut_slice" => self.types.bare(receiver),
            "len" => self.types.plain("usize"),
            "is_empty" => self.types.plain("bool"),
            "contains" | "starts_with" | "ends_with" => {
                self.others(call);
                self.types.plain("bool")
            }
            "push" | "push_back" | "push_front" => {
                self.given(first, Some(item));
                self.types.unit()
            }
            "insert" => {
                self.given(first, None);
                self.given(second, Some(item));
                self.types.unit()
            }
            "extend" | "extend_from_slice" | "append" => {
                let given = self.given(first, None);
                let other = self.item_of(given);
                self.types.unify(item, other);
                self.types.unit()
            }
            "pop" | "pop_front" | "pop_back" => {
                self.others(call);
                self.types.data("Option", vec![item])
            }
            "remove" | "swap_remove" => {
                self.others(call);
                match self.types.is_named(receiver, "VecDeque") {
                    true => self.types.data("Option", vec![item]),
                    false => item,
                }
            }
            "retain" | "retain_mut" => {
                self.applied(first, vec![seen]);
                self.types.unit()
            }
            "sort_by" | "sort_unstable_by" => {
                self.applied(first, vec![seen, seen]);
                self.types.unit()
            }
            "sort_by_key" | "dedup_by_key" => {
                self.applied(first, vec![seen]);
                self.types.unit()
            }
            "join" | "concat" => {
                self.others(call);
                match self.types.bare_node(item).clone() {
                    Node::Text(_, leaf) => self.types.text_of(TextKind::Owned, leaf),
                    Node::Data(..) => self.types.bare(item),
                    _ => self.types.text(TextKind::Owned),
                }
            }
            "split_at" => {
                self.others(call);
                let part = self.types.bare(receiver);
                let part = self.types.add(Node::Ref(part));
                self.types.add(Node::Tuple(vec![part, part]))
            }
            "split_first" | "split_last" => {
                let part = self.types.bare(receiver);
                let part = self.types.add(Node::Ref(part));
                let pair = self.types.add(Node::Tuple(vec![seen, part]));
                self.types.data("Option", vec![pair])
            }
            "windows" | "chunks" | "rchunks" | "chunks_exact" => {
                self.others(call);
                let part = self.types.bare(receiver);
                let part = self.types.add(Node::Ref(part));
                self.types.data("Iterator", vec![part])
            }
            "map" => {
                let made = self.applied(first, vec![item]);
                self.types.data("Vec", vec![made])
            }
            "truncate" | "clear" | "reverse" | "sort" | "swap" | "resize" | "rotate_left"
            | "rotate_right" | "fill" | "dedup" | "sort_unstable" => {
                self.others(call);
                self.types.unit()
            }
            "split_off" => {
                self.others(call);
                self.types.bare(receiver)
            }
            _ => {
                self.others(call);
                self.types.open()
            }
        }
    }

    fn iterator_method(&mut self, item: Type, name: &str, call: &ExprMethodCall) -> Type {
        let first = call.args.first();
        let second = call.args.iter().nth(1);
        let seen = self.reference(item);
        match name {
            "map" => {
                let made = self.applied(first, vec![item]);
                self.types.data("Iterator", vec![made])
            }
            "filter" | "take_while" | "skip_while" => {
                self.applied(first, vec![seen]);
                self.types.data("Iterator", vec![item])
            }
            "inspect" => {
                self.applied(first, vec![seen]);
                self.types.data("Iterator", vec![item])
            }
            "filter_map" | "map_while" => {
                let made = self.applied(first, vec![item]);
                let inner = self.types.argument(made, "Option");
                let inner = inner.unwrap_or_else(|| self.types.open());
                self.types.data("Iterator", vec![inner])
            }
            "flat_map" => {
                let made = self.applied(first, vec![item]);
                let inner = self.item_of(made);
                self.types.data("Iterator", vec![inner])
            }
            "flatten" => {
                let inner = self.item_of(item);
                self.types.data("Iterator", vec![inner])
            }
            "copied" | "cloned" => {
                let plain = self.behind_one_reference(item);
                self.types.data("Iterator", vec![plain])
            }
            "enumerate" => {
                let index = self.types.plain("usize");
                let pair = self.types.add(Node::Tuple(vec![index, item]));
                self.types.data("Iterator", vec![pair])
            }
            "zip" => {
                let other = self.given(first, None);
                let other = self.item_of(other);
                let pair = self.types.add(Node::Tuple(vec![item, other]));
                self.types.data("Iterator", vec![pair])
            }
            "chain" => {
                let other = self.given(first, None);
                let other = self.item_of(other);
                self.types.unify(item, other);
                self.types.data("Iterator", vec![item])
            }
            "peekable" | "rev" | "skip" | "take" | "step_by" | "into_iter" | "iter" | "by_ref"
            | "cycle" | "fuse" => {
                self.others(call);
                self.types.data("Iterator", vec![item])
            }
            "next" | "last" | "nth" | "next_back" | "max" | "min" | "peek" => {
                self.others(call);
                self.types.data("Option", vec![item])
            }
            "find" | "max_by_key" | "min_by_key" => {
                self.applied(first, vec![seen]);
                self.types.data("Option", vec![item])
            }
            "max_by" | "min_by" | "reduce" => {
                self.applied(first, vec![seen, seen]);
                self.types.data("Option", vec![item])
            }
            "find_map" => self.applied(first, vec![item]),
            "position" | "rposition" => {
                self.applied(first, vec![item]);
                let index = self.types.plain("usize");
                self.types.data("Option", vec![index])
            }
            "any" | "all" => {
                self.applied(first, vec![item]);
                self.types.plain("bool")
            }
            "count" => self.types.plain("usize"),
            "sum" | "product" => self.types.bare(item),
            "for_each" => {
                self.applied(first, vec![item]);
                self.types.unit()
            }
            "fold" => {
                let start = self.given(first, None);
                let made = self.applied(second, vec![start, item]);
                self.types.unify(start, made);
                start
            }
            "scan" => {
                self.others(call);
                self.types.open()
            }
            "unzip" => self.types.open(),
            "partition" => {
                self.applied(first, vec![seen]);
                let part = self.types.data("Vec", vec![item]);
                self.types.add(Node::Tuple(vec![part, part]))
            }
            "collect" => self.collected(item, call),
            "contains" | "is_empty" => {
                self.others(call);
                self.types.plain("bool")
            }
            "len" => self.types.plain("usize"),
            "clone" => self.types.data("Iterator", vec![item]),
            _ => {
                self.others(call);
                self.types.open()
            }
        }
    }

    /// `collect()` alone gives a list until its place says otherwise.
    fn collected(&mut self, item: Type, call: &ExprMethodCall) -> Type {
        let written = call.turbofish.as_ref().and_then(|found| found.args.first());
        let Some(syn::GenericArgument::Type(syn::Type::Path(path))) = written else {
            return self.types.data("Collected", vec![item]);
        };
        let name = path.path.segments.last().map(|last| last.ident.to_string());
        let name = name.unwrap_or_default();
        match name.as_str() {
            "String" => match self.types.leaf_of(item) {
                Some(leaf) => self.types.text_of(TextKind::Owned, leaf),
                None => self.types.text(TextKind::Owned),
            },
            "Option" | "Result" => self.types.open(),
            other => self.collected_as(other, item),
        }
    }

    fn signal_method(&mut self, inner: Type, name: &str, call: &ExprMethodCall) -> Type {
        let first = call.args.first();
        match name {
            "read" | "peek" | "write" | "cloned" | "take" | "get" | "read_unchecked" => inner,
            "set" => {
                self.given(first, Some(inner));
                self.types.unit()
            }
            "replace" => {
                self.given(first, Some(inner));
                inner
            }
            "try_read" | "try_peek" | "try_write" => {
                let error = self.types.open();
                self.types.data("Result", vec![inner, error])
            }
            "with" | "with_peek" | "with_mut" => {
                let seen = self.reference(inner);
                self.applied(first, vec![seen])
            }
            "toggle" => self.types.unit(),
            "push" => {
                let item = self.types.argument(inner, "Vec");
                self.given(first, item);
                self.types.unit()
            }
            _ => {
                let forwarded = self.built_in_method(inner, name, call);
                self.types.bare(forwarded)
            }
        }
    }

    fn map_method(&mut self, key: Type, value: Type, name: &str, call: &ExprMethodCall) -> Type {
        let first = call.args.first();
        let second = call.args.iter().nth(1);
        let seen = self.reference(value);
        let seen_key = self.reference(key);
        match name {
            "get" | "get_mut" => {
                self.given(first, None);
                self.types.data("Option", vec![seen])
            }
            "insert" => {
                self.given(first, Some(key));
                self.given(second, Some(value));
                self.types.data("Option", vec![value])
            }
            "remove" => {
                self.given(first, None);
                self.types.data("Option", vec![value])
            }
            "keys" => self.types.data("Iterator", vec![seen_key]),
            "values" | "values_mut" => self.types.data("Iterator", vec![seen]),
            "into_values" => self.types.data("Iterator", vec![value]),
            "into_keys" => self.types.data("Iterator", vec![key]),
            "iter" | "iter_mut" => {
                let pair = self.types.add(Node::Tuple(vec![seen_key, seen]));
                self.types.data("Iterator", vec![pair])
            }
            "into_iter" => {
                let pair = self.types.add(Node::Tuple(vec![key, value]));
                self.types.data("Iterator", vec![pair])
            }
            "entry" => {
                self.given(first, Some(key));
                self.types.data("Entry", vec![value])
            }
            "contains_key" | "is_empty" => {
                self.given(first, None);
                self.types.plain("bool")
            }
            "len" => self.types.plain("usize"),
            "extend" => {
                self.others(call);
                self.types.unit()
            }
            _ => {
                self.others(call);
                self.types.open()
            }
        }
    }

    fn set_method(
        &mut self,
        receiver: Type,
        item: Type,
        name: &str,
        call: &ExprMethodCall,
    ) -> Type {
        let first = call.args.first();
        match name {
            "insert" => {
                self.given(first, Some(item));
                self.types.plain("bool")
            }
            "contains" | "remove" | "is_subset" | "is_empty" => {
                self.others(call);
                self.types.plain("bool")
            }
            _ => self.list_method(receiver, item, name, call),
        }
    }

    fn number_method(&mut self, receiver: Type, name: &str) -> Type {
        match name {
            "to_string" => self.types.text(TextKind::Owned),
            "checked_sub" | "checked_add" | "checked_mul" | "checked_div" | "to_digit" => {
                let inner = self.types.bare(receiver);
                self.types.data("Option", vec![inner])
            }
            "cmp" | "total_cmp" => self.types.plain("Ordering"),
            "partial_cmp" => {
                let inner = self.types.plain("Ordering");
                self.types.data("Option", vec![inner])
            }
            name if name.starts_with("is_") || name == "eq" => self.types.plain("bool"),
            _ => self.types.bare(receiver),
        }
    }

    fn event_method(&mut self, event: &str, name: &str) -> Type {
        match (event, name) {
            ("FormEvent", "value") => self.types.text(TextKind::Owned),
            ("FormEvent" | "DragEvent", "files") => {
                let file = self.types.plain("FileData");
                self.types.data("Vec", vec![file])
            }
            ("KeyboardEvent", "key") => self.types.plain("Key"),
            ("KeyboardEvent", "code") => self.types.plain("Code"),
            (_, "is_composing" | "is_auto_repeating" | "is_primary" | "default_action_enabled") => {
                self.types.plain("bool")
            }
            (_, "modifiers") => self.types.plain("Modifiers"),
            (_, "client_coordinates" | "element_coordinates" | "page_coordinates") => {
                self.types.plain("Point")
            }
            ("PointerEvent", "pointer_type") => self.types.text(TextKind::Owned),
            ("PointerEvent", "pointer_id") => self.types.plain("i32"),
            ("MountedEvent", "data") => {
                let element = self.types.plain("MountedData");
                self.types.data("Rc", vec![element])
            }
            ("ScrollEvent", "scroll_top" | "scroll_left") => self.types.plain("f64"),
            (_, "prevent_default" | "stop_propagation") => self.types.unit(),
            _ => self.types.open(),
        }
    }
}

pub fn is_event(name: &str) -> bool {
    name.ends_with("Event") && !name.contains("::")
}

pub fn is_number(name: &str) -> bool {
    matches!(
        name,
        "f64"
            | "f32"
            | "i32"
            | "i64"
            | "u8"
            | "i8"
            | "u16"
            | "i16"
            | "u32"
            | "u64"
            | "usize"
            | "isize"
            | "int"
            | "char"
    )
}
