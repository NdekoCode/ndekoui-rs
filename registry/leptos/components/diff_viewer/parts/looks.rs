#![allow(dead_code, reason = "an item uses only some of the helpers")]

use leptos::prelude::*;

use super::diff::Kind;

pub const CARD: &str = "bg-card hairline-ring ring-border flex w-full flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const HEAD: &str =
    "hairline-b border-border flex min-h-12 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2";

pub const NUMBER: &str =
    "text-muted-foreground w-10 shrink-0 pr-2 text-right tabular-nums select-none";

pub const CODE: &str = "font-mono text-xs leading-6";

pub fn row_class_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Same => "",
        Kind::Removed => "bg-destructive/[0.08]",
        Kind::Added => "bg-success/[0.1]",
    }
}

pub fn mark_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Same => " ",
        Kind::Removed => "-",
        Kind::Added => "+",
    }
}

pub fn mark_class_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Same => "w-5 shrink-0 text-center select-none",
        Kind::Removed => "text-destructive-ink w-5 shrink-0 text-center select-none",
        Kind::Added => "text-success-foreground w-5 shrink-0 text-center select-none",
    }
}

pub fn piece_class_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Same => "",
        Kind::Removed => "bg-destructive/20 rounded-xs",
        Kind::Added => "bg-success/25 rounded-xs",
    }
}

pub fn number_text_of(number: Option<usize>) -> String {
    number.map(|number| number.to_string()).unwrap_or_default()
}

#[component]
pub fn Counts(added: usize, removed: usize) -> impl IntoView {
    view! {
        <p class="flex gap-2 text-xs font-medium tabular-nums">
            <span class="text-success-foreground">
                <span class="sr-only">"Lines added: "</span>
                {format!("+{added}")}
            </span>
            <span class="text-destructive-ink">
                <span class="sr-only">"Lines removed: "</span>
                {format!("-{removed}")}
            </span>
        </p>
    }
}
