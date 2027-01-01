use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{BotIcon, HandIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const EARLY: &str = "Almost. Keep holding until the button is full";

const ANSWERS: [&str; 3] = ["Harbor", "Heron", "Hammer"];

const RIGHT_ANSWER: &str = "Heron";

fn hold_button_look() -> Look {
    Look::new().h_12().w_full().select_none()
}

fn hold_content_look() -> Look {
    Look::new().flex().items_center().justify_center().gap_2()
}

fn fill_layer_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .pointer_events_none()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_inherit()
}

fn fill_by_clip_look() -> Look {
    Look::new()
        .clip(0.0, 1.0, 0.0, 0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("button", "filled", |look| {
            look.clip(0.0, 0.0, 0.0, 0.0)
                .transition_duration(2000)
                .transition_curve(Curve::Linear)
        })
}

fn fill_by_fade_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("button", "filled", |look| {
            look.opacity(1.0)
                .transition_duration(2000)
                .transition_curve(Curve::Linear)
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Hold,
    Question,
    Verified,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Hold => "hold",
        Step::Question => "question",
        Step::Verified => "verified",
    }
}

fn fill_motion_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return fill_by_fade_look();
    }
    fill_by_clip_look()
}

fn filled_mark_of(is_filled: bool) -> Option<&'static str> {
    is_filled.then_some("true")
}

fn is_hold_key(event: &KeyDownEvent) -> bool {
    let key = html::key_of(&event).to_string();
    HOLD_KEYS.contains(&key.as_str())
}

struct HoldButton {
    key: Key,
    on_held: EventHandler<()>,
    on_early: EventHandler<()>,
}

component!(HoldButton);

impl HoldButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_held: Callback::new(|_| {}),
            on_early: Callback::new(|_| {}),
        }
    }

    pub fn on_held(mut self, on_held: impl Fn(()) + 'static) -> Self {
        self.on_held = Callback::new(on_held);
        self
    }

    pub fn on_early(mut self, on_early: impl Fn(()) + 'static) -> Self {
        self.on_early = Callback::new(on_early);
        self
    }
}

impl RenderOnce for HoldButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            on_held, on_early, ..
        } = self;

        let is_holding = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let finish = {
            let is_holding = is_holding.clone();
            move || {
                is_holding.set(false);
                on_held.call(());
            }
        };
        use_after(
            window,
            cx,
            {
                let is_holding = is_holding.clone();
                move || *is_holding.read()
            },
            HOLD_MS,
            finish,
        );

        let release = {
            let is_holding = is_holding.clone();
            move || {
                let was_holding = *is_holding.peek();
                if !was_holding {
                    return;
                }
                is_holding.set(false);
                on_early.call(());
            }
        };
        let press_pointer = {
            let is_holding = is_holding.clone();
            move |event: PointerEvent| {
                let is_primary_button = event.trigger_button() == Some(MouseButton::Left);
                if is_primary_button {
                    is_holding.set(true);
                }
            }
        };
        let press_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                if !is_hold_key(&event) {
                    return;
                }
                prevent_default();
                if event.is_held {
                    return;
                }
                is_holding.set(true);
            }
        };
        let release_key = {
            let release = release.clone();
            move |event: KeyDownEvent| {
                if is_hold_key(&event) {
                    release();
                }
            }
        };
        let fill_motion = fill_motion_of(should_reduce_motion());
        Button::new()
            .look(hold_button_look())
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Lg)
            .data("filled", filled_mark_of(is_holding()).is_some())
            .on_pointer_down(press_pointer)
            .on_pointer_up({
                let release = release.clone();
                move |_| release()
            })
            .on_pointer_leave({
                let release = release.clone();
                move |_| release()
            })
            .on_pointer_cancel({
                let release = release.clone();
                move |_| release()
            })
            .on_key_down(press_key)
            .on_key_up(release_key)
            .on_blur(move |_| release())
            .on_context_menu(move |_: ClickEvent| prevent_default())
            .child(
                div()
                    .look(hold_content_look())
                    .child(HandIcon::new())
                    .child("Press and hold"),
            )
            .child(
                div()
                    .look(cn([fill_layer_look(), fill_motion]))
                    .data("aria-hidden", true)
                    .child(HandIcon::new())
                    .child("Press and hold"),
            )
    }
}

pub struct AuthKit24 {
    key: Key,
}

component!(AuthKit24);
ndekoui_gpui::default_new!(AuthKit24);

#[allow(dead_code)]
impl AuthKit24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Hold);
        let problem = use_signal(window, cx, || None::<String>);
        let open = {
            let problem = problem.clone();
            let step = step.clone();
            move |next: Step| {
                problem.set(None);
                step.set(next);
            }
        };
        let pick = {
            let open = open.clone();
            let problem = problem.clone();
            move |answer: &'static str| {
                if answer == RIGHT_ANSWER {
                    open(Step::Verified);
                    return;
                }
                let text = format!("{answer} is not a bird. Pick another word");
                problem.set(Some(text));
            }
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Hold => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new().child(BotIcon::new()).into_any_element(),
                                )
                                .title("One quick check")
                                .child(
                                    "Hold the button for two seconds. A finger, a mouse, the space bar or Enter all work.",
                                ),
                        )
                        .child(
                            div()
                                .child(
                                    HoldButton::new()
                                        .on_held({
                                            let open = open.clone();
                                            move |_| open(Step::Verified)
                                        })
                                        .on_early({
                                            let problem = problem.clone();
                                            move |_| problem.set(Some(EARLY.to_string()))
                                        }),
                                )
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::Status)
                                        .child(ErrorPresence::new().error(problem())),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .is_quiet(true)
                                .on_action({
                                    let open = open.clone();
                                    move |_| open(Step::Question)
                                })
                                .child("I cannot hold a button"),
                        )
                        .into_any_element()
                }
                Step::Question => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Which one is a bird")
                                .child("Pick one word instead of holding the button."),
                        )
                        .child(
                            div()
                                .child(
                                    div()
                                        .look(
                                            Look::new().grid().gap_2().sm(|look| look.grid_cols(3)),
                                        )
                                        .role(Role::Group)
                                        .aria_label("Answers")
                                        .children(
                                            ANSWERS
                                                .into_iter()
                                                .map(|answer| {
                                                    Button::new()
                                                        .key(answer)
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Lg)
                                                        .on_click({
                                                            let answer = answer;
                                                            let pick = pick.clone();
                                                            move |_| pick(answer)
                                                        })
                                                        .child(answer)
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::Status)
                                        .child(ErrorPresence::new().error(problem())),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .is_quiet(true)
                                .on_action({
                                    let open = open.clone();
                                    move |_| open(Step::Hold)
                                })
                                .child("Back to the button"),
                        )
                        .into_any_element()
                }
                Step::Verified => {
                    DoneStep::new()
                        .title("Thank you, you are through")
                        .action("Check again")
                        .on_action({
                            let open = open.clone();
                            move |_| open(Step::Hold)
                        })
                        .child(
                            "We look at how the check was done, never at who you are.",
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
