use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, CircleCheckIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{
    CODER, LineKind, NOTE_REPLY, OLD_REPLY, OLD_THREAD_LINE, PULL_REQUEST, REVIEWER_NAME,
    SUGGESTION, SUGGESTION_REPLY,
};
use super::session::{ReplyStatus, Thread};

const CHEVRON: &str = "text-muted-foreground ms-auto size-4 transition-transform duration-200 ease-(--ease-out-strong)";

pub fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Added => "+",
        LineKind::Removed => "-",
    }
}

pub fn line_tint_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "bg-success/10",
        LineKind::Removed => "bg-destructive/10",
    }
}

#[component]
fn CoderTile() -> Element {
    let color = series_color_of(CODER.series);

    rsx! {
        MeshTile { seed: CODER.name, color, class: "size-6 rounded-md" }
    }
}

#[component]
fn TypingDots() -> Element {
    rsx! {
        span { class: "flex h-6 items-center gap-1", role: "status",
            span { class: "sr-only", "Coder is writing a reply" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:160ms]" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:320ms]" }
        }
    }
}

/// The button shows idle until the work runs: once done, the line that
/// says where it landed takes its place.
fn morph_state_of(apply: MorphState) -> MorphState {
    if apply == MorphState::Busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

#[component]
fn SuggestionBlock(apply: MorphState, is_pressed: bool, on_apply: EventHandler<()>) -> Element {
    let is_applied = apply == MorphState::Done;
    let applied_key = is_applied.to_string();
    let morph_state = morph_state_of(apply);
    let apply_class = pressed_solid_of(is_pressed);

    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2",
            span { class: "text-muted-foreground px-1 text-xs", "Suggested change" }
            ol { class: "bg-card dark:bg-foreground/[0.04] overflow-hidden rounded-md py-1 font-mono text-xs leading-5",
                for line in SUGGESTION {
                    li {
                        key: "{line.key}",
                        class: cn(&["flex gap-2 px-2", line_tint_of(line.kind)]),
                        span {
                            "aria-hidden": "true",
                            class: "text-muted-foreground w-3 shrink-0 select-none",
                            {sign_of(line.kind)}
                        }
                        code { class: "break-all whitespace-pre-wrap", {line.text} }
                    }
                }
            }
            div { class: "flex min-h-7 items-center px-1",
                Swap { swap_key: applied_key,
                    if is_applied {
                        span { class: "text-success-foreground flex items-center gap-1.5 text-xs font-medium",
                            DrawnCheck {
                                tone: DrawnCheckTone::Success,
                                entrance: DrawnCheckEntrance::Draw,
                            }
                            "Applied in"
                            code { class: "font-mono", {PULL_REQUEST.commit} }
                        }
                    } else {
                        MorphButton {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            state: morph_state,
                            labels: MorphLabels::new("Apply suggestion", "Applying", "Applied"),
                            onclick: move |_| on_apply.call(()),
                            class: apply_class,
                        }
                    }
                }
            }
        }
    }
}

fn reply_text_of(thread: &Thread) -> &'static str {
    if thread.line_key == OLD_THREAD_LINE {
        return OLD_REPLY;
    }
    if thread.reply == ReplyStatus::Suggestion {
        return SUGGESTION_REPLY;
    }
    NOTE_REPLY
}

fn chevron_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "rotate-0";
    }
    "rotate-180"
}

/// A conversation on a line: the comment, the agent's reply with its
/// suggested change, and once resolved, a header that folds it.
#[component]
pub fn ReviewThread(
    thread: Thread,
    pressed: Option<&'static str>,
    on_apply: EventHandler<&'static str>,
    on_resolve: EventHandler<&'static str>,
    on_toggle_fold: EventHandler<&'static str>,
) -> Element {
    let line_key = thread.line_key;
    let is_typing = thread.reply == ReplyStatus::Typing;
    let has_suggestion = thread.reply == ReplyStatus::Suggestion;
    let is_open = !thread.is_folded;
    let reply_text = reply_text_of(&thread);
    let is_apply_pressed = pressed == Some("apply");
    let is_resolve_pressed = pressed == Some("resolve");
    let resolve_class = pressed_quiet_of(is_resolve_pressed);
    let chevron_class = cn(&[CHEVRON, chevron_of(thread.is_folded)]);
    let comment = thread.comment.clone();

    rsx! {
        div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] rounded-lg font-sans shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            if thread.is_resolved {
                button {
                    r#type: "button",
                    "aria-expanded": "{is_open}",
                    onclick: move |_| on_toggle_fold.call(line_key),
                    class: "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-start text-xs outline-none focus-visible:ring-[3px]",
                    CircleCheckIcon { class: "text-success-foreground size-4 shrink-0" }
                    span { class: "font-medium", "Resolved conversation" }
                    span { class: "text-muted-foreground", "2 comments" }
                    ChevronDownIcon { class: chevron_class }
                }
            }
            Fold { open: is_open,
                div { class: "flex flex-col gap-3 p-3",
                    div { class: "flex gap-2.5",
                        Avatar { class: "size-6", seed: REVIEWER_NAME }
                        div { class: "flex min-w-0 flex-col",
                            span { class: "text-xs leading-6 font-medium", {REVIEWER_NAME} }
                            p { class: "text-[13px] leading-relaxed", "{comment}" }
                        }
                    }
                    div { class: "flex gap-2.5",
                        CoderTile {}
                        div { class: "flex min-w-0 flex-1 flex-col gap-2",
                            span { class: "text-xs leading-6 font-medium", {CODER.name} }
                            if is_typing {
                                TypingDots {}
                            } else {
                                p { class: "text-[13px] leading-relaxed transition-opacity duration-300 starting:opacity-0",
                                    {reply_text}
                                }
                            }
                            if has_suggestion {
                                SuggestionBlock {
                                    apply: thread.apply,
                                    is_pressed: is_apply_pressed,
                                    on_apply: move |_| on_apply.call(line_key),
                                }
                            }
                        }
                    }
                    if !thread.is_resolved {
                        div { class: "flex justify-end",
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                disabled: is_typing,
                                onclick: move |_| on_resolve.call(line_key),
                                class: resolve_class,
                                "Resolve conversation"
                            }
                        }
                    }
                }
            }
        }
    }
}
