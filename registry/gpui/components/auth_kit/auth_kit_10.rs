use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{LockIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::Field;
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const REDIRECT_MS: u64 = 1600;

const ORGANIZATION: &str = "Fernhollow";

const EMAIL: &str = "joel.banza@fernhollow.example";

const METHODS: [Method; 3] = [
    Method {
        name: "Fernhollow single sign-on",
        is_allowed: true,
    },
    Method {
        name: "Password",
        is_allowed: false,
    },
    Method {
        name: "Email code",
        is_allowed: false,
    },
];

#[derive(Clone)]
struct Method {
    name: &'static str,
    is_allowed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Notice,
    Redirecting,
    Asking,
    Asked,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Notice | Step::Redirecting => "notice",
        Step::Asking => "asking",
        Step::Asked => "asked",
        Step::Done => "done",
    }
}

fn state_of(is_allowed: bool) -> &'static str {
    if is_allowed {
        return "Required";
    }
    "Turned off"
}

fn name_look_of(is_allowed: bool) -> Look {
    if is_allowed {
        return Look::new()
            .min_w_0()
            .flex_1()
            .truncate()
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .flex_1()
        .truncate()
}

struct MethodRow {
    key: Key,
    index: usize,
}

component!(MethodRow);

impl MethodRow {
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

impl RenderOnce for MethodRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, .. } = self;

        let method = &METHODS[index];
        div()
            .look(Look::new().flex().items_center().gap_3().px_3().py_2p5())
            .map(|parent| {
                if method.is_allowed {
                    return parent.child(
                        ShieldCheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    );
                }
                parent.child(
                    LockIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
            })
            .child(
                div()
                    .look(name_look_of(method.is_allowed))
                    .child(method.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(state_of(method.is_allowed)),
            )
    }
}

pub struct AuthKit10 {
    key: Key,
}

component!(AuthKit10);
ndekoui_gpui::default_new!(AuthKit10);

#[allow(dead_code)]
impl AuthKit10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reason_id = use_id(window, cx);
        let step = use_signal(window, cx, || Step::Notice);
        let reason = use_signal(window, cx, String::new);
        use_after(
            window,
            cx,
            {
                let step = step.clone();
                move || step() == Step::Redirecting
            },
            REDIRECT_MS,
            {
                let step = step.clone();
                move || step.set(Step::Done)
            },
        );
        let submit = {
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
                step.set(Step::Redirecting);
            }
        };
        let go_back = {
            let step = step.clone();
            move |_: ()| step.set(Step::Notice)
        };
        let ask = {
            let reason = reason.clone();
            let step = step.clone();
            move |_: ()| {
                reason.set(String::new());
                step.set(Step::Asking);
            }
        };
        let send = {
            let step = step.clone();
            move |_: ClickEvent| step.set(Step::Asked)
        };

        let current = step();
        let is_redirecting = current == Step::Redirecting;
        let has_no_reason = reason.read().trim().is_empty();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Notice | Step::Redirecting => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    CompanyMark::new()
                                        .seed(ORGANIZATION)
                                        .size(CompanyMarkSize::Lg)
                                        .into_any_element(),
                                )
                                .title(format!("{ORGANIZATION} asks for single sign-on"))
                                .child(
                                    "An administrator chose how people sign in. Your password still exists, it no longer opens this workspace.",
                                ),
                        )
                        .child(AccountChip::new().name("Joel Banza").email(EMAIL))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .ring(theme().hairline, theme().border)
                                        .children_look(|look| {
                                            look
                                                .not_last(|look| {
                                                    look.border_b(px(1.0)).border_color(theme().border)
                                                })
                                        })
                                        .rounded(theme().radius_lg)
                                        .text_size(px(13.0)),
                                )
                                .role(Role::List)
                                .aria_label("Ways to sign in")
                                .children(
                                    (0..METHODS.len())
                                        .map(|index| MethodRow::new().key(index).index(index)),
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .child(
                                        SubmitButton::new()
                                            .label(format!("Continue with {ORGANIZATION}"))
                                            .working_label(format!("Opening {ORGANIZATION}"))
                                            .is_working(is_redirecting),
                                    ),
                            ),
                        )
                        .child(
                            StepAction::new()
                                .is_quiet(true)
                                .disabled(is_redirecting)
                                .on_action(ask.clone())
                                .child("Ask for an exception"),
                        )
                        .into_any_element()
                }
                Step::Asking => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Ask for an exception")
                                .child(
                                    "Your administrators see this message with your name and email.",
                                ),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().gap_0())
                                .child(
                                    Label::new()
                                        .look(Look::new().mb_1p5())
                                        .r#for(reason_id.clone())
                                        .child("Why single sign-on does not work for you"),
                                )
                                .child(
                                    Textarea::new()
                                        .look(Look::new().min_h_24())
                                        .id(reason_id.clone())
                                        .value(reason())
                                        .on_value_change({
                                            let reason = reason.clone();
                                            move |text: String| reason.set(text)
                                        })
                                        .placeholder("I am a contractor without a staff account"),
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
                                        .disabled(has_no_reason)
                                        .on_click(send.clone())
                                        .child("Send to administrators"),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(go_back.clone())
                                        .child("Back"),
                                ),
                        )
                        .into_any_element()
                }
                Step::Asked => {
                    DoneStep::new()
                        .title("Request sent")
                        .action("Back to sign in")
                        .on_action(go_back.clone())
                        .child("You get an email at ")
                        .child(
                            div()
                                .look(Look::new().text_color(theme().foreground))
                                .child(EMAIL),
                        )
                        .child(" when an administrator answers.")
                        .into_any_element()
                }
                Step::Done => {
                    DoneStep::new()
                        .title(format!("Welcome to {ORGANIZATION}"))
                        .action("Sign out")
                        .on_action(go_back.clone())
                        .child("Signed in through your staff account.")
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
