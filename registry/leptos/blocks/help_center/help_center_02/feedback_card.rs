use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ThumbsDownIcon, ThumbsUpIcon};
use ndekoui_leptos::{cn, use_id};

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
    state: Signal<FeedbackState>,
    pressed: Signal<Option<&'static str>>,
    on_answer: Callback<Answer>,
    on_type: Callback<String>,
    on_send: Callback<()>,
    on_skip: Callback<()>,
    on_change: Callback<()>,
) -> impl IntoView {
    let question_id = StoredValue::new(use_id());
    let reason_id = StoredValue::new(use_id());
    let is_thanked =
        Memo::new(move |_| state.with(|state| state.status == FeedbackStatus::Thanked));
    let is_explaining =
        Memo::new(move |_| state.with(|state| state.status == FeedbackStatus::Explaining));
    let can_send = Memo::new(move |_| state.with(|state| !state.reason.trim().is_empty()));
    let cannot_send = Signal::derive(move || !can_send.get());
    let reason = Signal::derive(move || state.with(|state| state.reason.clone()));
    let has_note = Signal::derive(move || state.with(|state| state.has_note));
    let thanks_line = move || thanks_line_of(has_note.get());
    let is_asking = move || !is_thanked.get();
    let is_no_pressed = move || is_explaining.get().to_string();
    let yes_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("answer-yes");
        pressed_quiet_of(is_pressed).to_string()
    });
    let no_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("answer-no");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[NO_BUTTON, pressed_look])
    });
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    let thanks_class = cn(&[THANKS_TITLE, FOCUS_RING]);
    let change_class = cn(&[CHANGE_LINK, FOCUS_RING]);
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if can_send.get_untracked() {
            on_send.run(());
        }
    };
    view! {
        <section aria-labelledby=question_id.get_value() class=CARD>
            <AnimatedSize>
                <Show when=is_asking>
                    <div class="flex flex-col gap-4">
                        <div class="flex flex-wrap items-center gap-3">
                            <h2 id=question_id.get_value() class="flex-1 text-sm font-medium">
                                "Was this article helpful?"
                            </h2>
                            <div class="flex items-center gap-2">
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    class=yes_class
                                    on_click=move |_| on_answer.run(Answer::Yes)
                                    attr:data-answer-yes="true"
                                >
                                    <ThumbsUpIcon class="size-3.5" />
                                    "Yes"
                                </Button>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    class=no_class
                                    on_click=move |_| on_answer.run(Answer::No)
                                    attr:aria-pressed=is_no_pressed
                                >
                                    <ThumbsDownIcon class="size-3.5" />
                                    "No"
                                </Button>
                            </div>
                        </div>
                        <Fold open=is_explaining>
                            <form on:submit=send class="flex flex-col gap-2 pb-0.5">
                                <label for=reason_id.get_value() class="text-[13px] font-medium">
                                    "What was missing or wrong?"
                                </label>
                                <Textarea
                                    value=reason
                                    on_value_change=on_type
                                    attr:id=reason_id.get_value()
                                    attr:data-reason="true"
                                    attr:rows="2"
                                    attr:maxlength=REASON_LIMIT.to_string()
                                    attr:placeholder="A sentence is enough"
                                />
                                <div class="flex items-center gap-2">
                                    <Button
                                        r#type="submit"
                                        size=ButtonSize::Sm
                                        disabled=cannot_send
                                        class=send_class
                                    >
                                        "Send"
                                    </Button>
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::Sm
                                        on_click=move |_| on_skip.run(())
                                    >
                                        "Skip"
                                    </Button>
                                </div>
                            </form>
                        </Fold>
                    </div>
                </Show>
                <Show when=move || is_thanked.get()>
                    <div class="flex items-start gap-3 transition-opacity duration-200 starting:opacity-0">
                        <StatusOrb tone=StatusOrbTone::Success size=StatusOrbSize::Sm />
                        <div class="flex min-w-0 flex-col items-start gap-1">
                            <h2
                                id=question_id.get_value()
                                data-thanks="true"
                                tabindex="-1"
                                class=thanks_class.clone()
                            >
                                "Thanks for telling us"
                            </h2>
                            <p class="text-muted-foreground text-[13px] text-pretty">
                                {thanks_line}
                            </p>
                            <button
                                type="button"
                                on:click=move |_| on_change.run(())
                                class=change_class.clone()
                            >
                                "Change my answer"
                            </button>
                        </div>
                    </div>
                </Show>
            </AnimatedSize>
        </section>
    }
}
