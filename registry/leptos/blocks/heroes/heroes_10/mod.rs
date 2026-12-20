pub mod avatar_stack;
pub mod data;
pub mod email_form;
pub mod stack;

use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::text_pattern::is_email_shaped;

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
use self::stack::{initial_stack, with_demo_join, with_join};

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

/// A waitlist: one email field over the stack of the latest people who
/// joined and their count. Its demonstration adds people, then types an
/// address and joins; the first press inside ends it.
#[component]
pub fn Heroes10() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let status = RwSignal::new(MorphState::Idle);
    let error = RwSignal::new(None::<&'static str>);
    let has_tried_submit = RwSignal::new(false);
    let stack = RwSignal::new(initial_stack());
    let input_ref = NodeRef::<html::Input>::new();
    let (pressed, press) = use_press::<&'static str>();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_busy = status.get() == MorphState::Busy;
        if !is_busy {
            return;
        }
        let join = move || {
            status.set(MorphState::Done);
            let name = email.get_untracked();
            stack.update(|current| with_join(current, &name));
        };
        let timeout = start_timeout(join, JOIN_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    let focus_input = move || {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    let change_email = Callback::new(move |value: String| {
        let has_tried = has_tried_submit.get_untracked();
        if has_tried {
            error.set(email_error_of(&value));
        }
        email.set(value);
    });
    let submit = move || {
        let next_error = email.with_untracked(|value| email_error_of(value));
        has_tried_submit.set(true);
        error.set(next_error);
        if next_error.is_some() {
            focus_input();
            return;
        }
        status.set(MorphState::Busy);
    };
    let start_over = move || {
        email.set(String::new());
        status.set(MorphState::Idle);
        error.set(None);
        has_tried_submit.set(false);
    };
    let start_another = Callback::new(move |()| {
        start_over();
        focus_input();
    });
    let add_demo_member = move || stack.update(with_demo_join);
    let write_email = Callback::new(move |text: String| email.set(text));
    let mut steps = vec![
        AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
        AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
    ];
    let typing = typing_steps(DEMO_EMAIL, write_email, DEMO_TYPING);
    steps.extend(typing);
    steps.push(AutoplayStep::new(500.0, move || press.run(JOIN_KEY)));
    steps.push(AutoplayStep::new(PRESS_LEAD_MS as f64, submit));
    steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member));
    steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, hold));
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<html::Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    let has_joined = Signal::derive(move || stack.with(|current| current.count > BASE_COUNT));
    let is_pressed = Signal::derive(move || pressed.get() == Some(JOIN_KEY));
    let message = Signal::derive(move || {
        let announcement = announcement_of(error.get(), status.get());
        spoken_unless(is_autoplaying.get(), announcement).to_string()
    });
    let on_submit = Callback::new(move |()| submit());
    view! {
        <section class="@container">
            <div node_ref=autoplay.node_ref class="relative isolate">
                <Wash class="h-[28rem]" />
                <div class="mx-auto flex max-w-3xl flex-col items-center gap-6 px-4 py-16 text-center @2xl:px-6 @2xl:py-24">
                    <p class="text-primary-ink text-sm font-medium">{HERO.eyebrow}</p>
                    <h1 class="text-4xl font-semibold text-balance @2xl:text-5xl">{HERO.title}</h1>
                    <p class="text-muted-foreground max-w-xl text-base text-pretty">
                        {HERO.description}
                    </p>
                    <EmailForm
                        email=email
                        status=status
                        error=error
                        is_pressed=is_pressed
                        input_ref=input_ref
                        on_email_change=change_email
                        on_submit=on_submit
                        on_use_another=start_another
                    />
                    <AvatarStack stack=stack has_joined=has_joined />
                    <LiveRegion message=message />
                </div>
            </div>
        </section>
    }
}
