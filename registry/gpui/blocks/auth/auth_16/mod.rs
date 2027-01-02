pub mod data;
pub mod parts;
pub mod television;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{MonitorIcon, SmartphoneIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::{AuthCard, StepSwap, SubmitButton, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{
    APPROVE_MS, CODE_SECONDS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at, code_problem_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::television::Television;

const TYPE_CODE: &str = "type";

const CONFIRM: &str = "confirm";

const FINISHED: &str = "finished";

fn announcement_of(screen: Screen) -> &'static str {
    match screen {
        Screen::Waiting => "",
        Screen::Expired => "The code on the television has expired",
        Screen::Denied => "The television was refused",
        Screen::SignedIn => "The television is signed in",
    }
}

fn finished_title_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "Look at your television";
    }
    "Television refused"
}

fn finished_line_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "It is signed in as you. You can put this phone down.";
    }
    "It stays signed out. If you did not ask for this, nothing else is needed."
}

pub struct Auth16 {
    key: Key,
}

component!(Auth16);
ndekoui_gpui::default_new!(Auth16);

#[allow(dead_code)]
impl Auth16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let screen = use_signal(window, cx, || Screen::Waiting);
        let turn = use_signal(window, cx, || 0_usize);
        let seconds = use_countdown(window, cx);
        let step = use_signal(window, cx, || TYPE_CODE);
        let has_moved = use_signal(window, cx, || false);
        let code = use_signal(window, cx, String::new);
        let code_error = use_signal(window, cx, || None::<String>);
        let is_approving = use_signal(window, cx, || false);

        use_hook(window, cx, {
            let seconds = seconds.clone();
            move || seconds.set(CODE_SECONDS)
        });

        use_effect(window, cx, {
            let screen = screen.clone();
            let seconds = seconds.clone();
            move || {
                let is_over = seconds() == 0;
                let was_waiting = *screen.peek() == Screen::Waiting;
                if is_over && was_waiting {
                    screen.set(Screen::Expired);
                }
            }
        });

        use_delay(window, cx, is_approving, APPROVE_MS, {
            let is_approving = is_approving.clone();
            let screen = screen.clone();
            let step = step.clone();
            move || {
                is_approving.set(false);
                screen.set(Screen::SignedIn);
                step.set(FINISHED);
            }
        });

        let new_code = {
            let code = code.clone();
            let code_error = code_error.clone();
            let is_approving = is_approving.clone();
            let screen = screen.clone();
            let seconds = seconds.clone();
            let step = step.clone();
            let turn = turn.clone();
            move || {
                *turn.write() += 1;
                seconds.set(CODE_SECONDS);
                code.set(String::new());
                code_error.set(None);
                is_approving.set(false);
                screen.set(Screen::Waiting);
                step.set(TYPE_CODE);
            }
        };

        let check = {
            let code = code.clone();
            let code_error = code_error.clone();
            let has_moved = has_moved.clone();
            let screen = screen.clone();
            let step = step.clone();
            let turn = turn.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = code_problem_of(&code.peek(), *turn.peek(), *screen.peek());
                let has_problem = problem.is_some();
                code_error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                has_moved.set(true);
                step.set(CONFIRM);
            }
        };

        let refuse = {
            let screen = screen.clone();
            let step = step.clone();
            move |_| {
                screen.set(Screen::Denied);
                step.set(FINISHED);
            }
        };

        let current = screen();
        let is_live = current == Screen::Waiting;
        let shown_code = code_at(turn());
        let takes_focus = *has_moved.peek();

        let shown_step = Drawing::new({
            let current = current.clone();
            let new_code = new_code.clone();
            let step = step.clone();
            move || {
                match step() {
                TYPE_CODE => {
                    Roots::new()
                        .child(
                            StepTitle::new()
                                .title("Link a television")
                                .takes_focus(takes_focus)
                                .child("Type the code you see on the big screen."),
                        )
                        .child(
                            control::form(
                                check.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        TextField::new(code, code_error)
                                            .label("Code")
                                            .placeholder("FERN-0000")
                                            .hint(
                                                "Four letters and four digits. The hyphen is optional.",
                                            ),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Continue")
                                            .working_label("Checking")
                                            .is_working(false),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                CONFIRM => {
                    Roots::new()
                        .child(
                            StepTitle::new()
                                .title("Is this your television?")
                                .takes_focus(true)
                                .child("Approve only if you can see it right now."),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.035))
                                        .grid()
                                        .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                                        .gap_x_6()
                                        .gap_y_2()
                                        .rounded(theme().radius_lg)
                                        .p_4()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("Device"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Living room television"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("Code"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .child(shown_code),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("Signs in as"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(PERSON),
                                ),
                        )
                        .map(|parent| {
                            if is_live {
                                return parent
                                    .child(
                                        control::form(
                                            {
                                                let is_approving = is_approving.clone();
                                                move |_: FormEvent| {
                                                    prevent_default();
                                                    is_approving.set(true);
                                                }
                                            },
                                            div()
                                                .look(Look::new().flex().flex_col().gap_2())
                                                .child(
                                                    SubmitButton::new()
                                                        .label("Approve")
                                                        .working_label("Signing the television in")
                                                        .is_working(is_approving()),
                                                )
                                                .child(
                                                    Button::new()
                                                        .look(Look::new().w_full())
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Lg)
                                                        .disabled(is_approving())
                                                        .on_click(refuse.clone())
                                                        .child("Refuse"),
                                                ),
                                        ),
                                    );
                            }
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "The code expired while you were here. Ask the television for a new one.",
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().w_full())
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Lg)
                                        .on_click({
                                            let new_code = new_code.clone();
                                            move |_| new_code()
                                        })
                                        .child("Get a new code"),
                                )
                        })
                        .into_any_element()
                }
                _ => {
                    Roots::new()
                        .child(
                            StepTitle::new()
                                .title(finished_title_of(current))
                                .takes_focus(true)
                                .child(finished_line_of(current)),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let new_code = new_code.clone();
                                    move |_| new_code()
                                })
                                .child("Link again"),
                        )
                        .into_any_element()
                }
            }
            }
        });

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .gap_8()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(LiveRegion::new().message(announcement_of(current)))
            .child(
                div()
                    .look(Look::new().mx_auto().w_full().max_w(rems(72.0)))
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(MonitorIcon::new().look(Look::new().size_4())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .w_full()
                            .max_w(rems(72.0))
                            .flex_1()
                            .items_center()
                            .gap_10()
                            .lg(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(25.0)])),
                    )
                    .role(Role::Main)
                    .child(
                        Television::new(current)
                            .turn(turn())
                            .seconds(seconds())
                            .on_new_code(move |_| new_code()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(SmartphoneIcon::new().look(Look::new().size_3p5()))
                                    .child(format!("On your phone, {LINK_PAGE}")),
                            )
                            .child(
                                AuthCard::new().child(
                                    StepSwap::new()
                                        .step_key(step())
                                        .content(move || shown_step.clone()),
                                ),
                            ),
                    ),
            )
    }
}
