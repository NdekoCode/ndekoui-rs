//! A thinking mark and its label in one status.

use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::shimmer_label::ShimmerLabel;

/// `sm` sits in a line of small text, `md` in a message, `lg` alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThinkingSize {
    Sm,
    #[default]
    Md,
    Lg,
}

pub const DEFAULT_LABEL: &str = "Thinking";

const STATUS: &str = "inline-flex max-w-full min-w-0 items-start align-top";

/// The mark is as tall as one line of its label, so a label that wraps
/// keeps the mark on its first line.
pub fn mark_box_of(size: ThinkingSize) -> &'static str {
    match size {
        ThinkingSize::Sm => "size-4",
        ThinkingSize::Md => "size-5",
        ThinkingSize::Lg => "size-6",
    }
}

fn label_type_of(size: ThinkingSize) -> &'static str {
    match size {
        ThinkingSize::Sm => "text-xs leading-4",
        ThinkingSize::Md => "text-[13px] leading-5",
        ThinkingSize::Lg => "text-sm leading-6",
    }
}

fn row_gap_of(size: ThinkingSize) -> &'static str {
    match size {
        ThinkingSize::Sm => "gap-1.5",
        ThinkingSize::Md => "gap-2",
        ThinkingSize::Lg => "gap-2.5",
    }
}

/// A mark and its label in one status, so a change of label or the end of
/// the work is said once.
#[component]
pub fn ThinkingStatus(
    /// The status the loop gate watches.
    root: NodeRef<Span>,
    label: Signal<String>,
    size: ThinkingSize,
    is_done: Signal<bool>,
    can_loop: Signal<bool>,
    is_playing: Signal<bool>,
    /// False for a mark shown alone: the label is still read by screen
    /// readers.
    #[prop(default = true)]
    shows_label: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The mark, hidden from screen readers.
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[STATUS, row_gap_of(size), &caller_classes])
    };
    let mark = children();
    let shimmer = shows_label.then(|| {
        view! {
            <ShimmerLabel
                text=label
                is_done=is_done
                can_loop=can_loop
                is_playing=is_playing
                class=label_type_of(size)
            />
        }
    });
    view! {
        <span node_ref=root role="status" class=classes>
            {mark}
            <span class="sr-only">{label}</span>
            {shimmer}
        </span>
    }
}
