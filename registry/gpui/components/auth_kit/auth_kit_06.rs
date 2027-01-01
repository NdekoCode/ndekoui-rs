use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{FingerprintIcon, Icon, LockIcon, MonitorSmartphoneIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const DEVICE_MS: u64 = 3200;

fn fact_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

fn ring_look() -> Look {
    Look::new()
        .border_color(theme().primary.opacity(0.4))
        .absolute()
        .inset_0()
        .animate(Animation::Ping)
        .rounded_full()
        .border_1()
        .motion_reduce(|look| look.hidden())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Intro,
    Waiting,
    Created,
    Failed,
}

struct Fact {
    icon: Icon,
    title: &'static str,
    detail: &'static str,
}

const FACTS: [Fact; 3] = [
    Fact {
        icon: FingerprintIcon,
        title: "Unlock like your phone",
        detail: "Your face, your fingerprint or the screen lock.",
    },
    Fact {
        icon: LockIcon,
        title: "Nothing to type or leak",
        detail: "The key stays on your device. We keep only its public half.",
    },
    Fact {
        icon: MonitorSmartphoneIcon,
        title: "Follows your devices",
        detail: "Your password manager can carry it to the next one.",
    },
];

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Intro => "intro",
        Step::Waiting => "waiting",
        Step::Created => "created",
        Step::Failed => "failed",
    }
}

struct FactRow {
    key: Key,
    index: usize,
}

component!(FactRow);

impl FactRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for FactRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, .. } = self;

        let fact = &FACTS[index];
        let glyph = (fact.icon).draw().into_any_element();
        div()
            .look(Look::new().flex().items_start().gap_3())
            .child(
                div()
                    .look(fact_tile_look())
                    .data("aria-hidden", true)
                    .child(glyph),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(fact.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(fact.detail),
                    ),
            )
    }
}

pub struct AuthKit06 {
    key: Key,
}

component!(AuthKit06);
ndekoui_gpui::default_new!(AuthKit06);

#[allow(dead_code)]
impl AuthKit06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Intro);
        use_after(
            window,
            cx,
            {
                let step = step.clone();
                move || step() == Step::Waiting
            },
            DEVICE_MS,
            {
                let step = step.clone();
                move || step.set(Step::Created)
            },
        );
        let ask_device = {
            let step = step.clone();
            move |_: ClickEvent| step.set(Step::Waiting)
        };
        let cancel = {
            let step = step.clone();
            move |_: ()| step.set(Step::Failed)
        };
        let go_back = {
            let step = step.clone();
            move |_: ()| step.set(Step::Intro)
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Intro => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new()
                                        .child(FingerprintIcon::new())
                                        .into_any_element(),
                                )
                                .title("Sign in without a password")
                                .child("A passkey replaces it on this device."),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .role(Role::List)
                                .children(
                                    (0..FACTS.len())
                                        .map(|index| FactRow::new().key(index).index(index)),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .r#type("button")
                                .size(ButtonSize::Lg)
                                .on_click(ask_device.clone())
                                .child("Create a passkey"),
                        )
                        .into_any_element()
                }
                Step::Waiting => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .relative()
                                                        .flex()
                                                        .size(rems(3.5))
                                                        .items_center()
                                                        .justify_center(),
                                                )
                                                .child(div().look(ring_look()).data("aria-hidden", true))
                                                .child(
                                                    FingerprintIcon::new()
                                                        .look(Look::new().text_color(theme().primary_ink).size_8()),
                                                )
                                                .into_any_element(),
                                        )
                                        .title("Waiting for your device")
                                        .child(
                                            "Follow the prompt from your browser, then unlock as usual.",
                                        ),
                                ),
                        )
                        .child(
                            StepAction::new().on_action(cancel.clone()).child("Cancel"),
                        )
                        .into_any_element()
                }
                Step::Created => {
                    DoneStep::new()
                        .title("Passkey created")
                        .action("Create another passkey")
                        .on_action(go_back.clone())
                        .child("Next time, choose your account and unlock this device.")
                        .into_any_element()
                }
                Step::Failed => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Alert)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Error)
                                                .into_any_element(),
                                        )
                                        .title("No passkey was created")
                                        .child(
                                            "The prompt was closed before it finished. Nothing changed on your account.",
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Button::new()
                                        .look(Look::new().w_full())
                                        .r#type("button")
                                        .size(ButtonSize::Lg)
                                        .on_click(ask_device.clone())
                                        .child("Try again"),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(go_back.clone())
                                        .child("Not now"),
                                ),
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
