pub mod data;
pub mod email_form;
pub mod queue_card;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::SECTION;
use self::email_form::EmailForm;
use self::queue_card::QueueCard;
use self::session::{
    CtaAction, CtaState, FormStatus, LOOP_AFTER_MS, SEND_MS, SUBMIT, initial, reducer,
    resolved_count_of, resting, script,
};

fn spoken_line_of(state: &CtaState) -> String {
    match state.form {
        FormStatus::Invalid => "Enter an address like name@company.com".to_string(),
        FormStatus::Sending => "Sending your sign-in link".to_string(),
        FormStatus::Sent => format!("We sent a sign-in link to {}", state.sent_to),
        FormStatus::Idle => String::new(),
    }
}

/// A call to action on the brand surface: a work email form that sends a
/// sign-in link, beside a sample support queue that clears itself while
/// the visitor reads.
#[component]
pub fn Ctas03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let title_id = use_id();
    let is_sending = use_memo(move || {
        let state = session.state();
        state.form == FormStatus::Sending
    });
    use_cleanup_effect(move || {
        let should_send = is_sending();
        if !should_send {
            return;
        }
        let timeout = start_timeout(move || session.act(CtaAction::Sent), SEND_MS);
        on_cleanup(move || timeout.clear());
    });
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let resolved = resolved_count_of(&state);
    let line = spoken_line_of(&state);
    let message = spoken_unless(is_autoplaying, &line).to_string();
    let has_finished = session.is_finished();
    let can_replay = has_finished && !is_autoplaying;
    let is_pressed = session.pressed() == Some(SUBMIT);
    let labelled_by = title_id.clone();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[33rem]",
            section {
                "aria-labelledby": labelled_by,
                class: "px-4 py-12 @2xl:px-6 @2xl:py-16 @5xl:px-8",
                div { class: "surface-brand relative isolate mx-auto grid max-w-6xl grid-cols-1 gap-8 rounded-2xl p-6 @2xl:p-10 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,22rem)] @3xl:items-center @3xl:gap-12",
                    Wash {}
                    div { class: "flex flex-col gap-6",
                        div { class: "flex max-w-xl flex-col gap-2",
                            h2 {
                                id: title_id,
                                class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                                "{SECTION.title}"
                            }
                            p { class: "text-muted-foreground text-base text-pretty",
                                "{SECTION.description}"
                            }
                        }
                        EmailForm {
                            email: state.email.clone(),
                            form: state.form,
                            attempts: state.attempts,
                            sent_to: state.sent_to.clone(),
                            is_pressed,
                            on_type: move |value: String| session.act(CtaAction::Typed { value }),
                            on_submit: move |_| session.act(CtaAction::Submitted),
                            on_reset: move |_| session.act(CtaAction::Reset),
                        }
                        div { class: "flex",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay",
                            }
                        }
                    }
                    QueueCard { tasks: state.tasks.clone(), resolved }
                }
            }
            LiveRegion { message }
        }
    }
}
