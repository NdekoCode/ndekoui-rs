use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ThumbsDownIcon, ThumbsUpIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

use super::session::{Answer, FeedbackState, FeedbackStatus};

const REASON_LIMIT: usize = 280;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NO_BUTTON: &str = "aria-pressed:bg-foreground/[0.06]";

const THANKS_TITLE: &str = "rounded-sm text-sm font-medium";

const CHANGE_LINK: &str =
    "text-primary-ink mt-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

fn thanks_line_of(has_note: bool) -> &'static str {
    if has_note {
        return "Your note goes to the team that writes these articles, and someone reads every one.";
    }
    "Your answer helps us decide which articles to rewrite first."
}

/// The question under an article. Yes thanks the reader at once; No first asks what was missing.
#[component]
pub fn FeedbackCard(
    state: FeedbackState,
    pressed: Option<&'static str>,
    on_answer: EventHandler<Answer>,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_skip: EventHandler<()>,
    on_change: EventHandler<()>,
) -> Element {
    let question_id = use_id();
    let reason_id = use_id();
    let is_thanked = state.status == FeedbackStatus::Thanked;
    let is_explaining = state.status == FeedbackStatus::Explaining;
    let reason = state.reason.trim();
    let can_send = !reason.is_empty();
    let is_yes_pressed = pressed == Some("answer-yes");
    let is_no_pressed = pressed == Some("answer-no");
    let is_send_pressed = pressed == Some("send");
    let yes_class = pressed_quiet_of(is_yes_pressed);
    let no_look = pressed_quiet_of(is_no_pressed);
    let no_class = cn(&[NO_BUTTON, no_look]);
    let send_class = pressed_solid_of(is_send_pressed);
    let thanks_class = cn(&[THANKS_TITLE, FOCUS_RING]);
    let change_class = cn(&[CHANGE_LINK, FOCUS_RING]);
    let thanks_line = thanks_line_of(state.has_note);
    let send = move |event: FormEvent| {
        event.prevent_default();
        if can_send {
            on_send.call(());
        }
    };
    rsx! {
        section { aria_labelledby: question_id.clone(), class: CARD,
            AnimatedSize {
                if !is_thanked {
                    div { class: "flex flex-col gap-4",
                        div { class: "flex flex-wrap items-center gap-3",
                            h2 {
                                id: question_id.clone(),
                                class: "flex-1 text-sm font-medium",
                                "Was this article helpful?"
                            }
                            div { class: "flex items-center gap-2",
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: yes_class,
                                    onclick: move |_| on_answer.call(Answer::Yes),
                                    "data-answer-yes": "true",
                                    ThumbsUpIcon { class: "size-3.5" }
                                    "Yes"
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: no_class,
                                    onclick: move |_| on_answer.call(Answer::No),
                                    aria_pressed: "{is_explaining}",
                                    ThumbsDownIcon { class: "size-3.5" }
                                    "No"
                                }
                            }
                        }
                        Fold { open: is_explaining,
                            form {
                                onsubmit: send,
                                class: "flex flex-col gap-2 pb-0.5",
                                label {
                                    r#for: reason_id.clone(),
                                    class: "text-[13px] font-medium",
                                    "What was missing or wrong?"
                                }
                                Textarea {
                                    id: reason_id.clone(),
                                    "data-reason": "true",
                                    rows: "2",
                                    maxlength: "{REASON_LIMIT}",
                                    placeholder: "A sentence is enough",
                                    value: state.reason.clone(),
                                    on_value_change: move |text: String| on_type.call(text),
                                }
                                div { class: "flex items-center gap-2",
                                    Button {
                                        r#type: "submit",
                                        size: ButtonSize::Sm,
                                        disabled: !can_send,
                                        class: send_class,
                                        "Send"
                                    }
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| on_skip.call(()),
                                        "Skip"
                                    }
                                }
                            }
                        }
                    }
                }
                if is_thanked {
                    div { class: "flex items-start gap-3 transition-opacity duration-200 starting:opacity-0",
                        StatusOrb {
                            tone: StatusOrbTone::Success,
                            size: StatusOrbSize::Sm,
                        }
                        div { class: "flex min-w-0 flex-col items-start gap-1",
                            h2 {
                                id: question_id.clone(),
                                "data-thanks": "true",
                                tabindex: "-1",
                                class: thanks_class,
                                "Thanks for telling us"
                            }
                            p { class: "text-muted-foreground text-[13px] text-pretty",
                                "{thanks_line}"
                            }
                            button {
                                r#type: "button",
                                onclick: move |_| on_change.call(()),
                                class: change_class,
                                "Change my answer"
                            }
                        }
                    }
                }
            }
        }
    }
}
