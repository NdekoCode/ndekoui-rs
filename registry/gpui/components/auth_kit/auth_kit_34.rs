use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{CheckIcon, EyeIcon, EyeOffIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SAVE_MS: u64 = 1200;

const CURRENT_PASSWORD: &str = "harbour-lamp-42";

const MIN_LENGTH: usize = 12;

fn rule_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn rule_mark_look() -> Look {
    Look::new()
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .svg_look(|look| look.size_3())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

type Rule = (&'static str, bool);

fn rules_of(next: &str, current: &str) -> [Rule; 3] {
    let is_long = next.chars().count() >= MIN_LENGTH;
    let has_letter = next.chars().any(char::is_alphabetic);
    let has_other = next.chars().any(|character| !character.is_alphabetic());
    let is_mixed = has_letter && has_other;
    let is_new = !next.is_empty() && next != current;
    [
        ("12 characters or more", is_long),
        ("Letters with a number or a symbol", is_mixed),
        ("Different from the current one", is_new),
    ]
}

fn passes_all(rules: [Rule; 3]) -> bool {
    rules.iter().all(|(_, is_met)| *is_met)
}

fn current_problem_of(current: &str) -> Option<String> {
    if current.is_empty() {
        return Some("Enter your current password".to_string());
    }
    if current != CURRENT_PASSWORD {
        return Some("This is not your current password".to_string());
    }
    None
}

fn rule_tone_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn mark_tone_of(is_met: bool) -> Look {
    if is_met {
        return Look::new()
            .bg(theme().success.opacity(0.15))
            .text_color(theme().success_foreground);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(transparent_black())
}

fn input_type_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide password";
    }
    "Show password"
}

fn saved_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Your 3 other devices are signed out. This one stays open.";
    }
    "Your other devices stay signed in."
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

#[allow(dead_code)]
struct PasswordInput {
    key: Key,
    value: String,
    autocomplete: &'static str,
    on_value_change: EventHandler<String>,
}

component!(PasswordInput);

#[allow(dead_code)]
impl PasswordInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            autocomplete: "",
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn autocomplete(mut self, autocomplete: &'static str) -> Self {
        self.autocomplete = autocomplete;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for PasswordInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let is_shown = use_signal(window, cx, || false);
        div()
            .look(Look::new().relative())
            .child(
                Input::new()
                    .look(Look::new().pr_9())
                    .r#type(input_type_of(is_shown()))
                    .value(value)
                    .on_value_change(move |next: String| on_value_change.call(next)),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0p5()
                            .my_auto(),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(reveal_label_of(is_shown()))
                    .on_click({
                        let is_shown = is_shown.clone();
                        move |_| is_shown.toggle()
                    })
                    .map(|parent| {
                        if is_shown() {
                            return parent.child(EyeOffIcon::new().look(Look::new().size_4()));
                        }
                        parent.child(EyeIcon::new().look(Look::new().size_4()))
                    }),
            )
    }
}

pub struct AuthKit34 {
    key: Key,
}

component!(AuthKit34);
ndekoui_gpui::default_new!(AuthKit34);

#[allow(dead_code)]
impl AuthKit34 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit34 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = use_signal(window, cx, String::new);
        let current_error = use_signal(window, cx, || None::<String>);
        let next = use_signal(window, cx, String::new);
        let signs_out = use_signal(window, cx, || true);
        let phase = use_signal(window, cx, || Phase::Editing);
        let timeouts = use_timeouts(window, cx);
        let checkbox_id = use_id(window, cx);
        let rules = rules_of(&next.read(), &current.read());
        let is_weak = !passes_all(rules.clone());
        let has_error = current_error.read().is_some();
        let submit = {
            let current = current.clone();
            let current_error = current_error.clone();
            let is_weak = is_weak.clone();
            let phase = phase.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = current_problem_of(&current.peek());
                let has_problem = problem.is_some();
                current_error.set(problem);
                let is_editing = *phase.peek() == Phase::Editing;
                let can_save = !has_problem && !is_weak && is_editing;
                if can_save {
                    phase.set(Phase::Saving);
                    timeouts.schedule(
                        {
                            let phase = phase.clone();
                            move || phase.set(Phase::Saved)
                        },
                        SAVE_MS,
                    );
                }
            }
        };
        let restart = {
            let current = current.clone();
            let next = next.clone();
            let phase = phase.clone();
            move |_: ClickEvent| {
                current.set(String::new());
                next.set(String::new());
                phase.set(Phase::Editing);
            }
        };
        let step = Drawing::new({
            let phase = phase.clone();
            move || {
                match phase() {
                Phase::Saved => {
                    Roots::new()
                        .child(
                            DrawnCheck::new()
                                .look(Look::new().self_center())
                                .tone(DrawnCheckTone::Success),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5().text_center())
                                .role(Role::Status)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("Password changed"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(saved_line_of(signs_out())),
                                ),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click(restart.clone())
                                .child("Change it again"),
                        )
                        .into_any_element()
                }
                _ => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Change your password")
                                .child("For this demo the current one is ")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground)
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(CURRENT_PASSWORD),
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(has_error)
                                            .child(
                                                FieldLabel::new()
                                                    .look(Look::new().mb_1p5())
                                                    .child("Current password"),
                                            )
                                            .child(
                                                PasswordInput::new()
                                                    .value(current())
                                                    .autocomplete("current-password")
                                                    .on_value_change({
                                                        let current = current.clone();
                                                        let current_error = current_error.clone();
                                                        move |value: String| {
                                                            current.set(value);
                                                            current_error.set(None);
                                                        }
                                                    }),
                                            )
                                            .child(ErrorPresence::new().error(current_error())),
                                    )
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_1p5())
                                            .child(FieldLabel::new().child("New password"))
                                            .child(
                                                PasswordInput::new()
                                                    .value(next())
                                                    .autocomplete("new-password")
                                                    .on_value_change({
                                                        let next = next.clone();
                                                        move |value: String| next.set(value)
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_1p5().pt_1p5())
                                                    .role(Role::List)
                                                    .children(
                                                        rules
                                                            .clone()
                                                            .into_iter()
                                                            .map(|(label, is_met)| {
                                                                div()
                                                                    .id(label)
                                                                    .look(cn([rule_look(), rule_tone_of(is_met)]))
                                                                    .child(
                                                                        div()
                                                                            .look(cn([rule_mark_look(), mark_tone_of(is_met)]))
                                                                            .child(CheckIcon::new()),
                                                                    )
                                                                    .child(label)
                                                                    .when(
                                                                        is_met,
                                                                        |parent| {
                                                                            parent
                                                                                .child(div().look(Look::new().sr_only()).child("done"))
                                                                        },
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .flex()
                                                    .cursor_pointer()
                                                    .items_start()
                                                    .gap_3()
                                                    .rounded(theme().radius_lg)
                                                    .p_3()
                                                    .text_size(px(13.0)),
                                            )
                                            .r#for(checkbox_id.clone())
                                            .child(
                                                Checkbox::new()
                                                    .id(checkbox_id.clone())
                                                    .checked(signs_out())
                                                    .on_checked_change({
                                                        let signs_out = signs_out.clone();
                                                        move |is_on: bool| signs_out.set(is_on)
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_0p5())
                                                    .child(
                                                        div()
                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                            .child("Sign out my 3 other devices"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Best if you think someone knows your password"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Change password")
                                            .working_label("Changing")
                                            .is_working(phase() == Phase::Saving)
                                            .disabled(is_weak),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
            }
            }
        });
        AuthCard::new().child(
            StepSwap::new()
                .step_key(step_key_of(phase()))
                .content(move || step.clone()),
        )
    }
}
