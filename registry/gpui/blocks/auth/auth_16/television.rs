use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PlayIcon, RefreshCwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::{StepSwap, clock_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{FILMS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at};

fn set_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.08))
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .rounded(theme().radius_2xl)
        .p_2()
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().background)
        .relative()
        .flex()
        .min_h(rems(25.0))
        .flex_col()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .p_6()
        .sm(|look| look.p_10())
}

struct WaitingScreen {
    key: Key,
    code: &'static str,
    seconds: u32,
    on_new_code: EventHandler<()>,
}

component!(WaitingScreen);

impl WaitingScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            code: "",
            seconds: 0,
            on_new_code: Callback::new(|_| {}),
        }
    }

    pub fn code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }

    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }

    pub fn on_new_code(mut self, on_new_code: impl Fn(()) + 'static) -> Self {
        self.on_new_code = Callback::new(on_new_code);
        self
    }
}

impl RenderOnce for WaitingScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            code,
            seconds,
            on_new_code,
            ..
        } = self;

        let clock = clock_of(seconds);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_8()
                    .sm(|look| look.flex_row().justify_between()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .gap_5()
                            .text_center()
                            .sm(|look| look.text_left()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Sign in with your phone"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_sm()
                                    .line_height(rems(1.25)),
                            )
                            .child("Scan the square, or open ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(LINK_PAGE),
                            )
                            .child(" and type"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular()
                                    .sm(|look| look.text_size(rems(2.25)).line_height(rems(2.5))),
                            )
                            .child(code),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_center()
                                    .gap_3()
                                    .sm(|look| look.justify_start()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("Changes in {clock}")),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_new_code.call(()))
                                    .child(RefreshCwIcon::new())
                                    .child("New code"),
                            ),
                    ),
            )
            .child(
                QrCode::new()
                    .value(format!("https://{LINK_PAGE}?code={code}"))
                    .label(format!("Sign-in code {code}")),
            )
    }
}

struct StoppedScreen {
    key: Key,
    is_denied: bool,
    on_new_code: EventHandler<()>,
}

component!(StoppedScreen);

impl StoppedScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_denied: false,
            on_new_code: Callback::new(|_| {}),
        }
    }

    pub fn is_denied(mut self, is_denied: bool) -> Self {
        self.is_denied = is_denied;
        self
    }

    pub fn on_new_code(mut self, on_new_code: impl Fn(()) + 'static) -> Self {
        self.on_new_code = Callback::new(on_new_code);
        self
    }
}

impl RenderOnce for StoppedScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_denied,
            on_new_code,
            ..
        } = self;

        let tone = match is_denied {
            true => StatusOrbTone::Error,
            false => StatusOrbTone::Warning,
        };
        let title = match is_denied {
            true => "This television was refused",
            false => "The code has expired",
        };
        let line = match is_denied {
            true => "Someone said no on the phone. Nobody was signed in.",
            false => "Codes last a short while so nobody else can use yours.",
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .text_center(),
            )
            .child(StatusOrb::new().tone(tone))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_xl()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_sm()
                            .line_height(rems(1.25)),
                    )
                    .child(line),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Lg)
                    .on_click(move |_| on_new_code.call(()))
                    .child("Show a new code"),
            )
    }
}

struct HomeScreen {
    key: Key,
    on_sign_out: EventHandler<()>,
}

component!(HomeScreen);

impl HomeScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_sign_out: Callback::new(|_| {}),
        }
    }

    pub fn on_sign_out(mut self, on_sign_out: impl Fn(()) + 'static) -> Self {
        self.on_sign_out = Callback::new(on_sign_out);
        self
    }
}

impl RenderOnce for HomeScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_sign_out, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_6())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_3())
                    .child(Avatar::new().look(Look::new().size_10()).seed(PERSON))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(format!("Good evening, {PERSON}")),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_sign_out.call(()))
                            .child("Sign out"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_3()
                            .sm(|look| look.grid_cols(4)),
                    )
                    .children(FILMS.into_iter().map(|(name, color)| {
                        div()
                            .id(name)
                            .look(Look::new().flex().min_w_0().flex_col().gap_2())
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .flex()
                                            .aspect_ratio(3.0 / 4.0)
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg)
                                            .text_color(white()),
                                        Look::new().bg(css_color(color)),
                                    ]))
                                    .data("aria-hidden", true)
                                    .child(PlayIcon::new().look(Look::new().size_6().opacity(0.8))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                    })),
            )
    }
}

pub struct Television {
    key: Key,
    screen: Screen,
    turn: usize,
    seconds: u32,
    on_new_code: EventHandler<()>,
}

component!(Television);

#[allow(dead_code)]
impl Television {
    #[track_caller]
    pub fn new(screen: Screen) -> Self {
        Self {
            key: Key::here(),
            screen,
            turn: 0,
            seconds: 0,
            on_new_code: Callback::new(|_| {}),
        }
    }

    pub fn turn(mut self, turn: usize) -> Self {
        self.turn = turn;
        self
    }

    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }

    pub fn on_new_code(mut self, on_new_code: impl Fn(()) + 'static) -> Self {
        self.on_new_code = Callback::new(on_new_code);
        self
    }
}

impl RenderOnce for Television {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            screen,
            turn,
            seconds,
            on_new_code,
            ..
        } = self;

        let shown_screen = Drawing::new({
            let screen = screen.clone();
            move || match screen {
                Screen::Waiting => WaitingScreen::new()
                    .code(code_at(turn))
                    .seconds(seconds)
                    .on_new_code({
                        let on_new_code = on_new_code.clone();
                        move |event| on_new_code.call(event)
                    })
                    .into_any_element(),
                Screen::Expired => StoppedScreen::new()
                    .is_denied(false)
                    .on_new_code({
                        let on_new_code = on_new_code.clone();
                        move |event| on_new_code.call(event)
                    })
                    .into_any_element(),
                Screen::Denied => StoppedScreen::new()
                    .is_denied(true)
                    .on_new_code({
                        let on_new_code = on_new_code.clone();
                        move |event| on_new_code.call(event)
                    })
                    .into_any_element(),
                Screen::SignedIn => HomeScreen::new()
                    .on_sign_out({
                        let on_new_code = on_new_code.clone();
                        move |event| on_new_code.call(event)
                    })
                    .into_any_element(),
            }
        });
        div()
            .look(Look::new().w_full())
            .role(Role::Region)
            .aria_label(format!("{PRODUCT_NAME} on the television"))
            .child(
                div().look(set_look()).child(
                    div()
                        .look(panel_look())
                        .child(Wash::new().shape(WashShape::Cover))
                        .child(
                            StepSwap::new()
                                .step_key(screen.key())
                                .content(move || shown_screen.clone()),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().flex().w_1_3().justify_between())
                    .data("aria-hidden", true)
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.2))
                                .h_4()
                                .w_1p5()
                                .rounded_b_full(),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.2))
                                .h_4()
                                .w_1p5()
                                .rounded_b_full(),
                        ),
                    ),
            )
    }
}
