use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::LoaderCircleIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::text_pattern::is_email_shaped;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::HERO;

const SUBMIT_DELAY_MS: u64 = 900;

const PANEL_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// The label's `layout` slide. Nothing slides under reduced motion.
const LABEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SPINNER_KEY: &str = "spinner";

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const PANEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: PANEL_HIDDEN,
    animate: SHOWN,
    exit: PANEL_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const SPINNER_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: SHOWN,
    exit: SPINNER_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Submitting,
    Confirmed,
}

fn email_error_of(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some("Enter your email address to join the beta");
    }
    let is_email_shaped = is_email_shaped(trimmed);
    if !is_email_shaped {
        return Some("Check the address, it should look like name@example.com");
    }
    None
}

fn submit_label_of(is_submitting: bool) -> &'static str {
    if is_submitting {
        return "Joining";
    }
    "Join the beta"
}

fn panel_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PANEL_VARIANTS
}

fn spinner_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SPINNER_VARIANTS
}

/// The spinner as the one row of its presence while the form is busy.
fn spinner_rows_of(is_busy: bool) -> Vec<&'static str> {
    if !is_busy {
        return Vec::new();
    }
    vec![SPINNER_KEY]
}

/// `readonly` only while busy, as React leaves it out otherwise.
fn readonly_if(is_busy: bool) -> Option<bool> {
    if is_busy {
        return Some(true);
    }
    None
}

fn mark_confirmed(mut status: Signal<Status>) {
    status.set(Status::Confirmed);
}

/// What the form holds, shared by its two panels.
#[derive(Clone, Copy, PartialEq)]
struct WaitlistState {
    email: Signal<String>,
    error: Signal<Option<&'static str>>,
    has_tried_submit: Signal<bool>,
    status: Signal<Status>,
}

impl WaitlistState {
    fn use_new() -> Self {
        Self {
            email: use_signal(String::new),
            error: use_signal(|| None),
            has_tried_submit: use_signal(|| false),
            status: use_signal(|| Status::Idle),
        }
    }

    /// Takes the new address, and checks it again once a send was tried.
    fn change_email(mut self, next_email: String) {
        let next_error = email_error_of(&next_email);
        self.email.set(next_email);
        let has_tried_submit = *self.has_tried_submit.peek();
        if has_tried_submit {
            self.error.set(next_error);
        }
    }

    /// Checks the address: false when it needs fixing, true when the form
    /// starts sending.
    fn submit(mut self) -> bool {
        let next_error = email_error_of(&self.email.peek());
        self.has_tried_submit.set(true);
        self.error.set(next_error);
        if next_error.is_some() {
            return false;
        }
        self.status.set(Status::Submitting);
        true
    }

    fn start_over(mut self) {
        self.email.set(String::new());
        self.error.set(None);
        self.has_tried_submit.set(false);
        self.status.set(Status::Idle);
    }
}

/// The spinner of the submit button, entering and leaving its place.
#[component]
fn SpinnerRow(presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            LoaderCircleIcon { class: "animate-spin" }
        }
    }
}

/// The confirmation, entering and leaving its place. It reads the address
/// once: it stays as sent while it leaves after Use another address.
#[component]
fn ConfirmationPanel(
    presence: PresenceRow,
    motion: PresenceMotion,
    form: WaitlistState,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let trimmed_email = use_hook(|| form.email.peek().trim().to_string());
    rsx! {
        div {
            role: "status",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex items-start gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            StatusOrb { tone: StatusOrbTone::Success }
            div { class: "flex min-w-0 flex-col items-start gap-1",
                p { class: "text-sm font-medium", "Check your inbox" }
                p { class: "text-muted-foreground text-[13px]",
                    "We sent a confirmation link to "
                    span { class: "text-foreground font-medium break-all", "{trimmed_email}" }
                    ". Open it to keep your place in the beta."
                }
                Button {
                    variant: ButtonVariant::Link,
                    size: ButtonSize::Sm,
                    class: "h-auto px-0 py-0.5",
                    onclick: move |_| form.start_over(),
                    "Use another address"
                }
            }
        }
    }
}

/// The form, entering and leaving its place. While it sends, and while it
/// leaves once sent, its field is read-only and its button shows the
/// spinner.
#[component]
fn FormPanel(presence: PresenceRow, motion: PresenceMotion, form: WaitlistState) -> Element {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let spinner_motion = spinner_variants_of(reduce);
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let email = form.email.cloned();
    let error = (form.error)();
    let status = (form.status)();
    let is_busy = status != Status::Idle;
    let has_error = error.is_some();
    let error_text = error.unwrap_or_default();
    let submit_label = submit_label_of(is_busy);
    let slide = use_layout_slide();
    // Measures the label before the spinner below changes the page.
    slide.follow(submit_label, &LABEL_TRANSITION, reduce);
    let spinner_keys = spinner_rows_of(is_busy);
    let spinners = use_presence_list(
        &spinner_keys,
        |key: &&'static str| *key,
        PresenceMode::PopLayout,
    );
    let spinner_rows = spinners.rows();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let is_sending = form.submit();
        if is_sending {
            return;
        }
        let Some(input) = input_ref.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = input.set_focus(true).await;
        });
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-2",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Field { invalid: has_error,
                FieldLabel { class: "sr-only", "Email address" }
                div { class: "flex flex-col gap-2 sm:flex-row",
                    Input {
                        size: ControlSize::Lg,
                        r#type: "email",
                        name: "email",
                        autocomplete: "email",
                        placeholder: "you@example.com",
                        value: email,
                        on_value_change: move |text: String| form.change_email(text),
                        readonly: readonly_if(is_busy),
                        onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Lg,
                        disabled: is_busy,
                        focusable_when_disabled: true,
                        class: "data-disabled:opacity-100",
                        for row in spinner_rows {
                            SpinnerRow {
                                key: "{row.key}",
                                presence: row.presence,
                                motion: spinner_motion,
                            }
                        }
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            "{submit_label}"
                        }
                    }
                }
                if has_error {
                    FieldError { matching: ErrorMatch::Always, "{error_text}" }
                }
            }
            p { class: "text-muted-foreground text-xs", "{HERO.note}" }
        }
    }
}

/// One email field that checks the address when sent, the focus going back
/// to it to fix it. Once sent, it gives way to a confirmation that can
/// start over.
#[component]
pub fn WaitlistForm() -> Element {
    let form = WaitlistState::use_new();
    let status = form.status;
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_motion = panel_variants_of(should_reduce_motion());
    let is_confirmed = status() == Status::Confirmed;
    use_cleanup_effect(move || {
        let is_submitting = status() == Status::Submitting;
        if !is_submitting {
            return;
        }
        let timeout = start_timeout(move || mark_confirmed(status), SUBMIT_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    let panels = use_swap(&is_confirmed, |is_confirmed: &bool| *is_confirmed);
    let panel_rows = panels.rows();
    rsx! {
        AnimatedSize { class: "w-full max-w-md", content_class: "relative",
            for row in panel_rows {
                if row.item {
                    ConfirmationPanel {
                        key: "{row.key}",
                        presence: row.presence,
                        motion: panel_motion,
                        form,
                    }
                } else {
                    FormPanel {
                        key: "{row.key}",
                        presence: row.presence,
                        motion: panel_motion,
                        form,
                    }
                }
            }
        }
    }
}
