use gpui::{FocusHandle, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::LoaderCircleIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::text_pattern::is_email_shaped;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::NEWSLETTER;

const SUBMIT_DELAY_MS: u64 = 800;

const PANEL_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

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
    Subscribed,
}

fn email_error_of(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some("Enter an email address to subscribe");
    }
    let is_email_shaped = is_email_shaped(trimmed);
    if !is_email_shaped {
        return Some("Check the address, it should look like name@example.com");
    }
    None
}

fn submit_label_of(is_submitting: bool) -> &'static str {
    if is_submitting {
        return "Subscribing";
    }
    "Subscribe"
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

fn spinner_rows_of(is_busy: bool) -> Vec<&'static str> {
    if !is_busy {
        return Vec::new();
    }
    vec![SPINNER_KEY]
}

fn readonly_if(is_busy: bool) -> Option<bool> {
    if is_busy {
        return Some(true);
    }
    None
}

fn mark_subscribed(status: Signal<Status>) {
    status.set(Status::Subscribed);
}

#[derive(Clone, Copy, PartialEq)]
struct NewsletterState {
    email: Signal<String>,
    error: Signal<Option<&'static str>>,
    has_tried_submit: Signal<bool>,
    status: Signal<Status>,
}

impl NewsletterState {
    fn use_new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            email: use_signal(window, cx, String::new),
            error: use_signal(window, cx, || None),
            has_tried_submit: use_signal(window, cx, || false),
            status: use_signal(window, cx, || Status::Idle),
        }
    }

    fn change_email(self, next_email: String) {
        let next_error = email_error_of(&next_email);
        self.email.set(next_email);
        let has_tried_submit = *self.has_tried_submit.peek();
        if has_tried_submit {
            self.error.set(next_error);
        }
    }

    fn submit(self) -> bool {
        let next_error = email_error_of(&self.email.peek());
        self.has_tried_submit.set(true);
        self.error.set(next_error);
        if next_error.is_some() {
            return false;
        }
        self.status.set(Status::Submitting);
        true
    }

    fn start_over(self) {
        self.email.set(String::new());
        self.error.set(None);
        self.has_tried_submit.set(false);
        self.status.set(Status::Idle);
    }
}

struct SpinnerRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SpinnerRow);

impl SpinnerRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
        }
    }
}

impl RenderOnce for SpinnerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, motion, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(LoaderCircleIcon::new().look(Look::new().animate(Animation::Spin)))
            .carried(presence)
    }
}

struct ConfirmationPanel {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    form: NewsletterState,
}

component!(ConfirmationPanel);

impl ConfirmationPanel {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, form: NewsletterState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            form,
        }
    }
}

impl RenderOnce for ConfirmationPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            form,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let trimmed_email = use_hook(window, cx, || form.email.peek().trim().to_string());
        div()
            .look(cn([
                Look::new().flex().items_start().gap_3(),
                presence.look(),
            ]))
            .role(Role::Status)
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Success)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .items_start()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("You are subscribed"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("The next update goes to ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(trimmed_email),
                            )
                            .child("."),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().h_auto().px_0().py_0p5())
                            .variant(ButtonVariant::Link)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| form.start_over())
                            .child("Use another address"),
                    ),
            )
            .carried(presence)
    }
}

struct FormPanel {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    form: NewsletterState,
}

component!(FormPanel);

impl FormPanel {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, form: NewsletterState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            form,
        }
    }
}

impl RenderOnce for FormPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            form,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let spinner_motion = spinner_variants_of(reduce);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let email = form.email.cloned();
        let error = (form.error)();
        let status = (form.status)();
        let is_busy = status != Status::Idle;
        let has_error = error.is_some();
        let error_text = error.unwrap_or_default();
        let submit_label = submit_label_of(is_busy);
        let slide = use_layout_slide(window, cx);
        slide.follow(submit_label, &LABEL_TRANSITION, reduce);
        let spinner_keys = spinner_rows_of(is_busy);
        let spinners = use_presence_list(
            window,
            cx,
            &spinner_keys,
            |key: &&'static str| *key,
            PresenceMode::PopLayout,
        );
        let spinner_rows = spinners.rows();
        let submit = {
            let form = form.clone();
            let input_ref = input_ref.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_sending = form.submit();
                if is_sending {
                    return;
                }
                let Some(input) = input_ref.peek().clone() else {
                    return;
                };
                spawn(async move {
                    control::focus(&input);
                });
            }
        };
        control::form(
            submit,
            div()
                .look(presence.look())
                .child(
                    Field::new()
                        .invalid(has_error)
                        .child(FieldLabel::new().child(NEWSLETTER.label))
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .placeholder("you@example.com")
                                        .value(email)
                                        .on_value_change(move |text: String| {
                                            form.change_email(text)
                                        })
                                        .readonly(readonly_if(is_busy).is_some())
                                        .on_mounted(move |event: FocusHandle| {
                                            input_ref.set(Some(event))
                                        }),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .when_data("disabled", |look| look.opacity(1.0)),
                                        )
                                        .r#type("submit")
                                        .variant(ButtonVariant::Outline)
                                        .disabled(is_busy)
                                        .focusable_when_disabled(true)
                                        .children(spinner_rows.into_iter().map(|row| {
                                            SpinnerRow::new(row.presence, spinner_motion)
                                                .key(row.key)
                                        }))
                                        .child(div().child(submit_label)),
                                ),
                        )
                        .when(has_error, |parent| {
                            parent.child(
                                FieldError::new()
                                    .matching(ErrorMatch::Always)
                                    .child(error_text),
                            )
                        })
                        .when(!has_error, |parent| {
                            parent.child(FieldDescription::new().child(NEWSLETTER.description))
                        }),
                )
                .carried(presence),
        )
    }
}

pub struct NewsletterForm {
    key: Key,
}

component!(NewsletterForm);
ndekoui_gpui::default_new!(NewsletterForm);

#[allow(dead_code)]
impl NewsletterForm {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NewsletterForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let form = NewsletterState::use_new(window, cx);
        let status = form.status;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let panel_motion = panel_variants_of(should_reduce_motion());
        let is_subscribed = status() == Status::Subscribed;
        use_cleanup_effect(window, cx, move || {
            let is_submitting = status() == Status::Submitting;
            if !is_submitting {
                return;
            }
            let timeout = start_timeout(
                {
                    let status = status.clone();
                    move || mark_subscribed(status)
                },
                SUBMIT_DELAY_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        let panels = use_swap(window, cx, &is_subscribed, |is_subscribed: &bool| {
            *is_subscribed
        });
        let panel_rows = panels.rows();
        AnimatedSize::new()
            .look(Look::new().w_full().max_w_96())
            .content_look(Look::new().relative())
            .children(panel_rows.into_iter().map(|row| {
                if row.item {
                    return ConfirmationPanel::new(row.presence, panel_motion, form)
                        .key(row.key.to_string())
                        .into_any_element();
                }
                FormPanel::new(row.presence, panel_motion, form)
                    .key(row.key.to_string())
                    .into_any_element()
            }))
    }
}
