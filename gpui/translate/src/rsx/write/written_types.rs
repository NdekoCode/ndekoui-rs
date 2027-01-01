//! The types of the source, as they are written here.

use quote::{format_ident, quote};
use syn::GenericArgument;

use super::super::types::{Node, TextKind, Type};
use super::names::event_type;
use super::{Writer, text_of};

impl Writer<'_> {
    fn looks_of(&self, kind: Option<Type>) -> bool {
        kind.is_some_and(|kind| self.types.role_of(kind).is_look())
    }

    fn argument_kind(&self, kind: Option<Type>, position: usize) -> Option<Type> {
        match self.types.node(kind?) {
            Node::Data(_, items) => items.get(position).copied(),
            Node::Ref(inner) => self.argument_kind(Some(*inner), position),
            _ => None,
        }
    }

    pub(super) fn written_type(&mut self, written: &syn::Type, kind: Option<Type>) -> syn::Type {
        match written {
            syn::Type::Reference(reference) => {
                let is_text =
                    matches!(&*reference.elem, syn::Type::Path(path) if path.path.is_ident("str"));
                if is_text {
                    return self.written_text(written, kind);
                }
                let inner = match kind.map(|kind| self.types.node(kind).clone()) {
                    Some(Node::Ref(inner)) => Some(inner),
                    _ => kind,
                };
                let mut reference = reference.clone();
                let elem = self.written_type(&reference.elem, inner);
                reference.elem = Box::new(elem);
                syn::Type::Reference(reference)
            }
            syn::Type::Slice(slice) => {
                let inner = self.argument_kind(kind, 0);
                let elem = self.written_type(&slice.elem, inner);
                syn::parse_quote!([#elem])
            }
            syn::Type::Array(array) => {
                let inner = self.argument_kind(kind, 0);
                let elem = self.written_type(&array.elem, inner);
                let length = &array.len;
                syn::parse_quote!([#elem; #length])
            }
            syn::Type::Tuple(tuple) => {
                let kinds = match kind.map(|kind| self.types.bare_node(kind).clone()) {
                    Some(Node::Tuple(items)) => items,
                    _ => Vec::new(),
                };
                let mut tuple = tuple.clone();
                for (position, elem) in tuple.elems.iter_mut().enumerate() {
                    *elem = self.written_type(elem, kinds.get(position).copied());
                }
                syn::Type::Tuple(tuple)
            }
            syn::Type::BareFn(function) => self.written_function(function, kind),
            syn::Type::ImplTrait(written) => {
                let mut written = written.clone();
                self.written_bounds(&mut written.bounds, kind);
                syn::Type::ImplTrait(written)
            }
            syn::Type::TraitObject(written) => {
                let mut written = written.clone();
                self.written_bounds(&mut written.bounds, kind);
                syn::Type::TraitObject(written)
            }
            syn::Type::Paren(inner) => {
                let elem = self.written_type(&inner.elem, kind);
                syn::parse_quote!((#elem))
            }
            syn::Type::Path(path) => self.written_path(path, kind),
            _ => written.clone(),
        }
    }

    fn written_text(&mut self, written: &syn::Type, kind: Option<Type>) -> syn::Type {
        if !self.looks_of(kind) {
            return written.clone();
        }
        self.check_role(kind, written);
        let is_held = kind.and_then(|kind| self.types.text_kind(kind)) == Some(TextKind::Given);
        if is_held {
            return syn::parse_quote!(fn() -> Look);
        }
        syn::parse_quote!(Look)
    }

    fn check_role(&mut self, kind: Option<Type>, written: &syn::Type) {
        let role = kind
            .map(|kind| self.types.role_of(kind))
            .unwrap_or_default();
        if role.is_text {
            let written = text_of(written);
            self.stop(format!("a {written} is both a look and a shown text"));
        }
    }

    fn written_function(&mut self, function: &syn::TypeBareFn, kind: Option<Type>) -> syn::Type {
        let is_icon = text_of(function) == "fn (IconProps) -> Element";
        if is_icon {
            return syn::parse_quote!(Icon);
        }
        let (inputs, output) = match kind.map(|kind| self.types.bare_node(kind).clone()) {
            Some(Node::Func(inputs, output)) => (inputs, Some(output)),
            _ => (Vec::new(), None),
        };
        let mut function = function.clone();
        for (position, input) in function.inputs.iter_mut().enumerate() {
            input.ty = self.written_type(&input.ty, inputs.get(position).copied());
        }
        if let syn::ReturnType::Type(_, written) = &mut function.output {
            // What a function gives is drawn at once.
            let is_field = std::mem::take(&mut self.is_field);
            **written = self.written_type(written, output);
            self.is_field = is_field;
        }
        syn::Type::BareFn(function)
    }

    pub(super) fn written_bounds(
        &mut self,
        bounds: &mut syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>,
        kind: Option<Type>,
    ) {
        let (inputs, output) = match kind.map(|kind| self.types.bare_node(kind).clone()) {
            Some(Node::Func(inputs, output)) => (inputs, Some(output)),
            Some(Node::Data(_, items)) => (Vec::new(), items.first().copied()),
            _ => (Vec::new(), kind),
        };
        for bound in bounds {
            let syn::TypeParamBound::Trait(bound) = bound else {
                continue;
            };
            for segment in &mut bound.path.segments {
                match &mut segment.arguments {
                    syn::PathArguments::Parenthesized(arguments) => {
                        for (position, input) in arguments.inputs.iter_mut().enumerate() {
                            *input = self.written_type(input, inputs.get(position).copied());
                        }
                        if let syn::ReturnType::Type(_, written) = &mut arguments.output {
                            **written = self.written_type(written, output);
                        }
                    }
                    syn::PathArguments::AngleBracketed(arguments) => {
                        for argument in &mut arguments.args {
                            match argument {
                                GenericArgument::AssocType(found) => {
                                    found.ty = self.written_type(&found.ty, output);
                                }
                                GenericArgument::Type(found) => {
                                    *found = self.written_type(found, kind);
                                }
                                _ => {}
                            }
                        }
                    }
                    syn::PathArguments::None => {}
                }
            }
        }
    }

    fn written_path(&mut self, path: &syn::TypePath, kind: Option<Type>) -> syn::Type {
        let Some(last) = path.path.segments.last() else {
            return syn::Type::Path(path.clone());
        };
        let name = last.ident.to_string();
        let is_text = matches!(name.as_str(), "String" | "Cow" | "SharedString");
        if is_text && self.looks_of(kind) {
            let written = syn::Type::Path(path.clone());
            self.check_role(kind, &written);
            return syn::parse_quote!(Look);
        }
        let is_task = text_of(&path.path) == "dioxus :: core :: Task";
        if is_task {
            return syn::parse_quote!(ndekoui_gpui::state::Task);
        }
        match name.as_str() {
            "Element" if self.is_field => return syn::parse_quote!(Drawing),
            "Element" => return syn::parse_quote!(AnyElement),
            "Eval" => return syn::parse_quote!(Script),
            "Attribute" => self.stop("a list of attributes handed on"),
            "ReadOnlySignal" => return self.renamed_type(path, kind, "ReadSignal"),
            "Key" if self.is_foreign(path) => return syn::parse_quote!(WebKey),
            "IconProps" => self.stop("IconProps handed on"),
            "VisibleEvent" | "TouchEvent" => self.stop(format!("event: {name}")),
            _ => {}
        }
        let is_event = event_type(&name).is_some() && self.is_foreign(path);
        if let (true, Some(given)) = (is_event, event_type(&name)) {
            return syn::parse_str(given).expect("the names of events are types");
        }
        let is_pointer_to_event = matches!(name.as_str(), "Rc" | "Event")
            && text_of(&last.arguments).contains("MountedData");
        if is_pointer_to_event {
            return syn::parse_quote!(FocusHandle);
        }
        let event = super::super::index::event_with(&last.arguments);
        let event = event.filter(|_| name == "Event").and_then(event_type);
        if let Some(given) = event {
            return syn::parse_str(given).expect("the names of events are types");
        }
        let shown = name.clone();
        self.renamed_type(path, kind, &shown)
    }

    fn renamed_type(&mut self, path: &syn::TypePath, kind: Option<Type>, name: &str) -> syn::Type {
        let mut path = path.clone();
        let is_pointer = super::super::types::is_pointer(name);
        let Some(last) = path.path.segments.last_mut() else {
            return syn::Type::Path(path);
        };
        last.ident = format_ident!("{}", name);
        if let syn::PathArguments::AngleBracketed(arguments) = &mut last.arguments {
            let mut position = 0;
            for argument in &mut arguments.args {
                let GenericArgument::Type(written) = argument else {
                    continue;
                };
                let inner = match is_pointer {
                    true => self.argument_kind(kind, 0),
                    false => self.argument_kind(kind, position),
                };
                *written = self.written_type(written, inner);
                position += 1;
            }
        }
        syn::Type::Path(path)
    }

    /// A name of Dioxus, not of the registry.
    fn is_foreign(&self, path: &syn::TypePath) -> bool {
        self.resolved(&path.path).is_none()
    }

    pub(super) fn returned_type(
        &mut self,
        output: &syn::ReturnType,
        kind: Type,
    ) -> syn::ReturnType {
        let syn::ReturnType::Type(arrow, written) = output else {
            return output.clone();
        };
        let written = self.written_type(written, Some(kind));
        // Every handler is an `Fn` here.
        let written = text_of(&written).replace("FnMut", "Fn");
        let written: syn::Type = syn::parse_str(&written).expect("a type stays one");
        let tokens = quote!(#arrow #written);
        syn::parse_quote!(#tokens)
    }
}
