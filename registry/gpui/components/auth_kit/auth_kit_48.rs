use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, LaptopIcon, LoaderCircleIcon, MapPinIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::account_kit::email_problem_of;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const TASK_MS: u64 = 900;

const EMAIL: &str = "ines@fernhollow.example";

fn fact_look() -> Look {
    Look::new().flex().items_start().gap_3().px_3().py_2()
}

fn fact_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mt_px()
        .size_4()
        .flex_shrink_0()
}

const TASKS: [(&str, &str); 3] = [
    ("Signing that device out", "That device is signed out"),
    ("Closing its open sessions", "Its open sessions are closed"),
    ("Pausing your 2 API keys", "Your 2 API keys are paused"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Asking,
    Recognised,
    Securing(usize),
    Sent,
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Asking => "asking",
        Phase::Recognised => "recognised",
        Phase::Securing(_) => "securing",
        Phase::Sent => "sent",
    }
}

fn done_count_of(phase: Phase) -> usize {
    match phase {
        Phase::Securing(done) => done,
        _ => TASKS.len(),
    }
}

fn next_phase_of(phase: Phase) -> Option<Phase> {
    let Phase::Securing(done) = phase else {
        return None;
    };
    if done >= TASKS.len() {
        return None;
    }
    Some(Phase::Securing(done + 1))
}

fn task_text_of(index: usize, done: usize) -> &'static str {
    let (doing, finished) = TASKS[index];
    if index < done {
        return finished;
    }
    doing
}

fn task_tone_of(index: usize, done: usize) -> Look {
    if index <= done {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn email_mismatch_of(email: &str) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let is_same = email.trim().eq_ignore_ascii_case(EMAIL);
    if !is_same {
        return Some("This is not the email of the account".to_string());
    }
    None
}

struct SignInFacts {
    key: Key,
}

component!(SignInFacts);

impl SignInFacts {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SignInFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .py_1p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(LaptopIcon::new().look(fact_icon_look()))
                    .child(div().look(Look::new().sr_only()).child("Device"))
                    .child(div().child("Browser on a Windows computer")),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(MapPinIcon::new().look(fact_icon_look()))
                    .child(div().look(Look::new().sr_only()).child("Place"))
                    .child(div().look(Look::new()).child("Near Rotterdam, Netherlands")),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(ClockIcon::new().look(fact_icon_look()))
                    .child(div().look(Look::new().sr_only()).child("Time"))
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child("Today at 03:12, your time"),
                    ),
            )
    }
}

struct TaskList {
    key: Key,
    done: usize,
}

component!(TaskList);

impl TaskList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }
}

impl RenderOnce for TaskList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { done, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .text_size(px(13.0)),
            )
            .role(Role::List)
            .children((0..TASKS.len()).map(|index| {
                div()
                    .id(index)
                    .look(cn([
                        Look::new().flex().items_center().gap_2p5().transition(
                            Moves::COLORS,
                            200,
                            Curve::Default,
                        ),
                        task_tone_of(index, done),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .size_4()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .map(|parent| {
                                if index < done {
                                    return parent.child(CheckIcon::new().look(
                                        Look::new().text_color(theme().success_foreground).size_4(),
                                    ));
                                }
                                if index == done {
                                    return parent.child(
                                        LoaderCircleIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .animate(Animation::Spin),
                                        ),
                                    );
                                }
                                parent.child(
                                    div().look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.2))
                                            .size_1p5()
                                            .rounded_full(),
                                    ),
                                )
                            }),
                    )
                    .child(task_text_of(index, done))
            }))
    }
}

pub struct AuthKit48 {
    key: Key,
}

component!(AuthKit48);
ndekoui_gpui::default_new!(AuthKit48);

#[allow(dead_code)]
impl AuthKit48 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit48 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = use_signal(window, cx, || Phase::Asking);
        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let current = phase();
        let done = done_count_of(current);
        let is_secured = done == TASKS.len();
        let has_error = error.read().is_some();

        use_cleanup_effect(window, cx, {
            let phase = phase.clone();
            move || {
                let next = next_phase_of(phase());
                let Some(next) = next else {
                    return;
                };
                let timer = start_timeout(
                    {
                        let phase = phase.clone();
                        move || phase.set(next)
                    },
                    TASK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let send = {
            let email = email.clone();
            let error = error.clone();
            let phase = phase.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = email_mismatch_of(&email.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if !has_problem {
                    phase.set(Phase::Sent);
                }
            }
        };
        let ask_again = {
            let email = email.clone();
            let error = error.clone();
            let phase = phase.clone();
            move |_: ClickEvent| {
                email.set(String::new());
                error.set(None);
                phase.set(Phase::Asking);
            }
        };
        let step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Phase::Asking => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Was this you?")
                                .child(
                                    format!(
                                        "Someone signed in to {EMAIL} on a device we had not seen before."
                                    ),
                                ),
                        )
                        .child(SignInFacts::new())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Lg)
                                        .on_click({
                                            let phase = phase.clone();
                                            move |_| phase.set(Phase::Recognised)
                                        })
                                        .child("Yes, it was me"),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Lg)
                                        .on_click({
                                            let phase = phase.clone();
                                            move |_| phase.set(Phase::Securing(0))
                                        })
                                        .child("No, secure my account"),
                                ),
                        )
                        .into_any_element()
                }
                Phase::Recognised => {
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
                                        .child("Good, nothing changes"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "We remember this device and will not ask about it again.",
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let phase = phase.clone();
                                    move |_| phase.set(Phase::Securing(0))
                                })
                                .child("Wait, it was not me"),
                        )
                        .into_any_element()
                }
                Phase::Securing(_) => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Securing your account")
                                .child(
                                    "Then choose a new password, the old one no longer works.",
                                ),
                        )
                        .child(TaskList::new().done(done))
                        .child(
                            control::form(
                                send.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(has_error)
                                            .child(
                                                FieldLabel::new()
                                                    .look(Look::new().mb_1p5())
                                                    .child("Confirm your email"),
                                            )
                                            .child(
                                                Input::new()
                                                    .r#type("email")
                                                    .placeholder(EMAIL)
                                                    .value(email())
                                                    .on_value_change({
                                                        let email = email.clone();
                                                        let error = error.clone();
                                                        move |value: String| {
                                                            email.set(value);
                                                            error.set(None);
                                                        }
                                                    }),
                                            )
                                            .child(ErrorPresence::new().error(error())),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .size(ButtonSize::Lg)
                                            .disabled(!is_secured)
                                            .child("Send me a password link"),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                Phase::Sent => {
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
                                        .child("Your account is locked down"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            format!(
                                                "Open the link we sent to {EMAIL} to choose a new password. It works for 30 minutes."
                                            ),
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click(ask_again.clone())
                                .child("Back to the notice"),
                        )
                        .into_any_element()
                }
            }
            }
        });
        AuthCard::new()
            .footer(
                "The place comes from the network address and can be a few cities off."
                    .into_any_element(),
            )
            .child(
                StepSwap::new()
                    .step_key(step_key_of(current))
                    .content(move || step.clone()),
            )
    }
}
