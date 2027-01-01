use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ChevronRightIcon, Icon, KeyIcon, LockIcon, MailIcon, UserShieldIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, StepSwap, SubmitButton, clock_of, use_countdown,
};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const LOCK_SECONDS: u32 = 45;

const WORK_MS: u64 = 900;

const TRIES: usize = 3;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

fn way_out_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WayOut {
    Link,
    Reset,
    Admin,
}

const WAYS_OUT: [WayOut; 3] = [WayOut::Link, WayOut::Reset, WayOut::Admin];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Locked,
    Password,
    Sent(WayOut),
    Done,
}

impl WayOut {
    fn icon(self) -> Icon {
        match self {
            WayOut::Link => MailIcon,
            WayOut::Reset => KeyIcon,
            WayOut::Admin => UserShieldIcon,
        }
    }

    fn title(self) -> &'static str {
        match self {
            WayOut::Link => "Email me an unlock link",
            WayOut::Reset => "Choose a new password",
            WayOut::Admin => "Ask an administrator",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            WayOut::Link => "Opens the account right away",
            WayOut::Reset => "If you forgot the old one",
            WayOut::Admin => "They can unlock it from their side",
        }
    }

    fn sent_line(self) -> &'static str {
        match self {
            WayOut::Link => "Open the email we just sent. The lock ends as soon as you do.",
            WayOut::Reset => "Follow the email we just sent to choose a new password.",
            WayOut::Admin => "Your administrators have your request. You hear back by email.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Locked => "locked",
        Step::Password => "password",
        Step::Sent(_) => "sent",
        Step::Done => "done",
    }
}

fn tries_line_of(tries: usize) -> String {
    if tries == 1 {
        return "Wrong password. One try left before the next lock".to_string();
    }
    format!("Wrong password. {tries} tries left")
}

struct WayOutRow {
    key: Key,
    way: WayOut,
    on_pick: EventHandler<WayOut>,
}

component!(WayOutRow);

impl WayOutRow {
    #[track_caller]
    pub fn new(way: WayOut) -> Self {
        Self {
            key: Key::here(),
            way,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(WayOut) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for WayOutRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { way, on_pick, .. } = self;

        let glyph = way
            .icon()
            .draw()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .flex_shrink_0(),
            )
            .into_any_element();
        div().child(
            html::button()
                .look(cn([way_out_look(), focus_ring()]))
                .on_click({
                    let way = way.clone();
                    move |_| on_pick.call(way)
                })
                .child(glyph)
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(way.title()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(way.detail()),
                        ),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                ),
        )
    }
}

pub struct AuthKit21 {
    key: Key,
}

component!(AuthKit21);
ndekoui_gpui::default_new!(AuthKit21);

#[allow(dead_code)]
impl AuthKit21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Locked);
        let seconds = use_countdown(window, cx);
        let has_started = use_signal(window, cx, || false);
        let tries = use_signal(window, cx, || TRIES);
        let password = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let is_checking = use_signal(window, cx, || false);

        let lock = {
            let error = error.clone();
            let password = password.clone();
            let seconds = seconds.clone();
            let step = step.clone();
            let tries = tries.clone();
            move || {
                seconds.set(LOCK_SECONDS);
                tries.set(TRIES);
                password.set(String::new());
                error.set(None);
                step.set(Step::Locked);
            }
        };
        use_effect(window, cx, {
            let has_started = has_started.clone();
            let lock = lock.clone();
            move || {
                lock();
                has_started.set(true);
            }
        });
        use_effect(window, cx, {
            let seconds = seconds.clone();
            let step = step.clone();
            move || {
                let is_locked = step() == Step::Locked;
                let is_over = seconds() == 0;
                let has_run_out = is_over && *has_started.peek();
                if is_locked && has_run_out {
                    step.set(Step::Password);
                }
            }
        });
        let check = {
            let error = error.clone();
            let is_checking = is_checking.clone();
            let lock = lock.clone();
            let password = password.clone();
            let step = step.clone();
            move || {
                is_checking.set(false);
                let is_right = password.peek().as_str() == PREVIEW_PASSWORD;
                if is_right {
                    step.set(Step::Done);
                    return;
                }
                let left = *tries.peek() - 1;
                if left == 0 {
                    lock();
                    return;
                }
                tries.set(left);
                error.set(Some(tries_line_of(left)));
            }
        };
        use_after(
            window,
            cx,
            {
                let is_checking = is_checking.clone();
                move || *is_checking.read()
            },
            WORK_MS,
            check,
        );

        let change_password = {
            let error = error.clone();
            let password = password.clone();
            move |text: String| {
                password.set(text);
                error.set(None);
            }
        };
        let submit = {
            let error = error.clone();
            let is_checking = is_checking.clone();
            let password = password.clone();
            move |_: FormEvent| {
                prevent_default();
                let has_password = !password.peek().is_empty();
                if !has_password {
                    error.set(Some("Enter your password".to_string()));
                    return;
                }
                is_checking.set(true);
            }
        };
        let pick = {
            let step = step.clone();
            move |way: WayOut| step.set(Step::Sent(way))
        };
        let go_back = {
            let step = step.clone();
            move |_: ()| step.set(Step::Locked)
        };

        let current = step();
        let clock = clock_of(seconds());
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Locked => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    StatusOrb::new()
                                        .tone(StatusOrbTone::Warning)
                                        .glyph(LockIcon::new().into_any_element())
                                        .into_any_element(),
                                )
                                .title("Too many tries")
                                .child(
                                    "We locked the account for a moment. Your work is safe and nobody got in.",
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .rounded(theme().radius_lg)
                                        .px_4()
                                        .py_4(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("You can try again in"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_3xl()
                                                .line_height(rems(2.25))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tracking(-0.025)
                                                .tabular(),
                                        )
                                        .role(Role::Timer)
                                        .child(clock.clone()),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Or do not wait"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().mx_neg_3().flex().flex_col())
                                        .role(Role::List)
                                        .children(
                                            WAYS_OUT
                                                .into_iter()
                                                .map(|way| {
                                                    WayOutRow::new(way)
                                                        .key(format!("{way:?}"))
                                                        .on_pick(pick.clone())
                                                }),
                                        ),
                                ),
                        )
                        .into_any_element()
                }
                Step::Password => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("You can try again")
                                .child("Three tries before the next lock."),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        PasswordField::new()
                                            .label("Password")
                                            .value(password())
                                            .when_some(error(), |parent, error| parent.error(error))
                                            .autocomplete("current-password")
                                            .read_only(is_checking())
                                            .on_value_change(change_password.clone()),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Sign in")
                                            .working_label("Checking")
                                            .is_working(is_checking()),
                                    ),
                            ),
                        )
                        .child(
                            PreviewNote::new()
                                .text("The password this preview accepts is")
                                .secret(PREVIEW_PASSWORD),
                        )
                        .into_any_element()
                }
                Step::Sent(way) => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Info)
                                                .into_any_element(),
                                        )
                                        .title("Request sent")
                                        .child(way.sent_line()),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .on_action(go_back.clone())
                                .child("Back to the countdown"),
                        )
                        .into_any_element()
                }
                Step::Done => {
                    DoneStep::new()
                        .title("Unlocked, welcome back")
                        .action("Lock it again")
                        .on_action({
                            let lock = lock.clone();
                            move |_| lock()
                        })
                        .child(
                            "We emailed you about the failed tries, in case they were not yours.",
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
