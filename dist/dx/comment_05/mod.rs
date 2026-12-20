use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon};

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use self::parts::comment_parts::CommentBlock;
use self::parts::motion_parts::Swap;
use self::parts::people::{CURRENT_USER_ID, actor_name_of};

const SECTION: &str =
    "bg-foreground/[0.025] w-full max-w-md rounded-xl p-3 transition-colors duration-200";

const RESOLVED_GLYPH: &str = "bg-success/15 text-success-foreground flex size-5 shrink-0 items-center justify-center rounded-full";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThreadState {
    Open,
    Resolved,
    Peeking,
}

fn thread() -> Vec<CommentItem> {
    vec![
        comment_of(
            "t1",
            "tomas",
            "2026-11-05T09:10:00",
            "Do we round amounts before or after the totals row? Rounding each line first can leave the total one cent off.",
        ),
        comment_of(
            "t2",
            "leo",
            "2026-11-05T09:26:00",
            "After. The totals use the raw values, and each line is rounded only when it is written.",
        ),
        comment_of(
            "t3",
            "sana",
            "2026-11-05T09:40:00",
            "That matches what finance does in the ledger. Good to resolve.",
        ),
    ]
}

fn section_class_of(is_folded: bool) -> String {
    if is_folded {
        return cn(&[SECTION, "bg-success/[0.06]"]);
    }
    SECTION.to_string()
}

fn footer_key_of(state: ThreadState) -> String {
    if state == ThreadState::Open {
        return "resolve".to_string();
    }
    "reopen".to_string()
}

fn resolved_by() -> String {
    let name = actor_name_of(CURRENT_USER_ID);
    format!("Resolved by {name}")
}

/// Moves the focus to the button that just mounted, once the person has
/// acted on the thread, as React's effect focuses it after each change.
fn focus_after_change(event: MountedEvent, has_acted: bool) {
    if !has_acted {
        return;
    }
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
fn ResolvedGlyph(#[props(default)] class: &'static str) -> Element {
    let classes = cn(&[RESOLVED_GLYPH, class]);
    rsx! {
        span { class: classes,
            CheckIcon { stroke_width: 2.75, class: "size-3" }
        }
    }
}

#[component]
fn ResolvedSummary(
    on_show: EventHandler<()>,
    on_button_mounted: EventHandler<MountedEvent>,
) -> Element {
    let comments = thread();
    let count = comments.len();
    let word = comment_word_of(count);
    let first_body = comments[0].body.clone();
    rsx! {
        div { class: "flex items-center gap-3",
            ResolvedGlyph {}
            div { class: "min-w-0 flex-1",
                p { class: "text-[13px] font-medium", {resolved_by()} }
                p { class: "text-muted-foreground truncate text-xs", "{count} {word} · {first_body}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| on_show.call(()),
                onmounted: move |event| on_button_mounted.call(event),
                "Show thread"
            }
        }
    }
}

#[component]
fn ThreadBody() -> Element {
    let comments = thread();
    rsx! {
        ul { class: "flex flex-col gap-3",
            for comment in comments {
                li { key: "{comment.id}",
                    CommentBlock { comment }
                }
            }
        }
    }
}

/// A discussion thread that folds into one line once resolved, and can be
/// peeked at or reopened.
#[component]
pub fn Comment05() -> Element {
    let mut state = use_signal(|| ThreadState::Open);
    let mut has_acted = use_signal(|| false);
    let current = state();
    let is_folded = current == ThreadState::Resolved;
    let is_peeking = current == ThreadState::Peeking;
    let is_open = current == ThreadState::Open;
    let mut move_to = move |next: ThreadState| {
        has_acted.set(true);
        state.set(next);
    };
    let toggle_resolved = move |_| {
        if is_open {
            move_to(ThreadState::Resolved);
            return;
        }
        move_to(ThreadState::Open);
    };
    let focus_mounted = move |event: MountedEvent| focus_after_change(event, *has_acted.peek());
    rsx! {
        section {
            aria_label: "Discussion thread",
            class: section_class_of(is_folded),
            AnimatedSize {
                if is_folded {
                    ResolvedSummary {
                        on_show: move |_| move_to(ThreadState::Peeking),
                        on_button_mounted: focus_mounted,
                    }
                } else {
                    div { class: "flex flex-col gap-3",
                        if is_peeking {
                            p { class: "text-muted-foreground flex items-center gap-2 text-xs",
                                ResolvedGlyph { class: "size-4" }
                                {resolved_by()}
                            }
                        }
                        ThreadBody {}
                        div { class: "flex items-center justify-end gap-1",
                            if is_peeking {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| move_to(ThreadState::Resolved),
                                    ChevronDownIcon { class: "rotate-180" }
                                    "Fold"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: toggle_resolved,
                                onmounted: focus_mounted,
                                AnimatedSize {
                                    r#as: AnimatedSizeAs::Span,
                                    axis: SizeAxis::Width,
                                    Swap { swap_key: footer_key_of(current),
                                        if is_open {
                                            span { class: "inline-flex items-center gap-2",
                                                CheckIcon {}
                                                "Resolve thread"
                                            }
                                        } else {
                                            "Reopen"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
