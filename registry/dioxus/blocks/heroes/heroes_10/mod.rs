pub mod avatar_stack;
pub mod data;
pub mod email_form;
pub mod stack;

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::text_pattern::is_email_shaped;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::MorphState;
use crate::components::ui::wash::Wash;

use self::avatar_stack::AvatarStack;
use self::data::{BASE_COUNT, DEMO_EMAIL, HERO};
use self::email_form::EmailForm;
use self::stack::{Stack, initial_stack, with_demo_join, with_join};

const JOIN_DELAY_MS: u64 = 900;

const NEW_MEMBER_EVERY_MS: f64 = 2400.0;

const LOOP_AFTER_MS: f64 = 600.0;

const JOIN_KEY: &str = "join";

const DEMO_TYPING: TypingOptions = TypingOptions {
    start_after: 700.0,
    character_ms: 55.0,
};

fn email_error_of(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(HERO.empty_error);
    }
    let is_email_shaped = is_email_shaped(trimmed);
    if !is_email_shaped {
        return Some(HERO.shape_error);
    }
    None
}

fn announcement_of(error: Option<&'static str>, status: MorphState) -> &'static str {
    if let Some(error) = error {
        return error;
    }
    if status == MorphState::Done {
        return HERO.done_announcement;
    }
    ""
}

/// The address joins the list once the wait is over.
fn finish_join(mut status: Signal<MorphState>, email: Signal<String>, mut stack: Signal<Stack>) {
    status.set(MorphState::Done);
    let name = email.peek().clone();
    stack.with_mut(|current| with_join(current, &name));
}

fn focus_input(input_ref: Signal<Option<Rc<MountedData>>>) {
    let Some(input) = input_ref.peek().clone() else {
        return;
    };
    spawn(async move {
        let _ = input.set_focus(true).await;
    });
}

/// A waitlist: one email field over the stack of the latest people who
/// joined and their count. Its demonstration adds people, then types an
/// address and joins; the first press inside ends it.
#[component]
pub fn Heroes10() -> Element {
    let mut email = use_signal(String::new);
    let mut status = use_signal(|| MorphState::Idle);
    let mut error = use_signal(|| None::<&'static str>);
    let mut has_tried_submit = use_signal(|| false);
    let mut stack = use_signal(initial_stack);
    let input_ref = use_signal(|| None::<Rc<MountedData>>);
    let (pressed, press) = use_press::<&'static str>();
    use_cleanup_effect(move || {
        let is_busy = status() == MorphState::Busy;
        if !is_busy {
            return;
        }
        let timeout = start_timeout(move || finish_join(status, email, stack), JOIN_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    let change_email = move |value: String| {
        let has_tried = *has_tried_submit.peek();
        if has_tried {
            error.set(email_error_of(&value));
        }
        email.set(value);
    };
    let mut submit = move || {
        let next_error = email_error_of(&email.peek());
        has_tried_submit.set(true);
        error.set(next_error);
        if next_error.is_some() {
            focus_input(input_ref);
            return;
        }
        status.set(MorphState::Busy);
    };
    let mut start_over = move || {
        email.set(String::new());
        status.set(MorphState::Idle);
        error.set(None);
        has_tried_submit.set(false);
    };
    let start_another = move |()| {
        start_over();
        focus_input(input_ref);
    };
    let add_demo_member = move || stack.with_mut(with_demo_join);
    let mut steps = vec![
        AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
        AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
    ];
    let typing = typing_steps(DEMO_EMAIL, move |text: String| email.set(text), DEMO_TYPING);
    steps.extend(typing);
    steps.push(AutoplayStep::new(500.0, move || press.call(JOIN_KEY)));
    steps.push(AutoplayStep::new(PRESS_LEAD_MS as f64, submit));
    steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member));
    steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, hold));
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let current_stack = stack();
    let has_joined = current_stack.count > BASE_COUNT;
    let is_pressed = pressed() == Some(JOIN_KEY);
    let announcement = announcement_of(error(), status());
    let message = spoken_unless(autoplay.is_autoplaying(), announcement);
    rsx! {
        section { class: "@container",
            div {
                "data-ndekoui-autoplay": autoplay.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    autoplay.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "relative isolate",
                Wash { class: "h-[28rem]" }
                div { class: "mx-auto flex max-w-3xl flex-col items-center gap-6 px-4 py-16 text-center @2xl:px-6 @2xl:py-24",
                    p { class: "text-primary-ink text-sm font-medium", "{HERO.eyebrow}" }
                    h1 { class: "text-4xl font-semibold text-balance @2xl:text-5xl",
                        "{HERO.title}"
                    }
                    p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                        "{HERO.description}"
                    }
                    EmailForm {
                        email: email(),
                        status: status(),
                        error: error(),
                        is_pressed,
                        input_ref,
                        on_email_change: change_email,
                        on_submit: move |()| submit(),
                        on_use_another: start_another,
                    }
                    AvatarStack { stack: current_stack, has_joined }
                    LiveRegion { message }
                }
            }
        }
    }
}
