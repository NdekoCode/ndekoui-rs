pub mod data;
pub mod keypad;
pub mod parts;
pub mod phone;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, MapPinIcon, MountainIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use self::data::{
    CHECK_MS, CODE_LENGTH, DELETE_KEY, PREVIEW_CODE, PRODUCT_NAME, SCREENS, Screen, WALKS,
    screen_of,
};
use self::keypad::{CodeSlots, Keypad};
use self::parts::{BrandLine, PreviewNote, TextField, focus_problem, use_delay};
use self::phone::Phone;
use self::rules::{email_problem_of, required_problem_of};

fn shown_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .justify_center()
        .lg(|look| look.w_auto())
}

fn tucked_look() -> Look {
    Look::new()
        .hidden()
        .w_full()
        .justify_center()
        .lg(|look| look.flex().w_auto())
}

fn phone_look_of(screen: Screen, current: Screen) -> Look {
    if screen == current {
        return shown_look();
    }
    tucked_look()
}

fn segments_of() -> Vec<Segment> {
    let segments = SCREENS
        .iter()
        .map(|screen| Segment::new(screen.key(), screen.label()));
    segments.collect()
}

struct WelcomeScreen {
    key: Key,
    on_next: EventHandler<()>,
}

roots!(WelcomeScreen);

impl WelcomeScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderRoots for WelcomeScreen {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { on_next, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_6()
                            .mt_neg_4()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .justify_end()
                            .gap_2()
                            .overflow_hidden()
                            .px_6()
                            .pb_6(),
                    )
                    .child(Wash::new().shape(WashShape::Cover))
                    .children(WALKS.into_iter().map(|(name, line)| {
                        div()
                            .id(name)
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .rounded(theme().radius_xl)
                                    .p_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .size_9()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .data("aria-hidden", true)
                                    .child(MapPinIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(line),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().pt_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Find the next walk"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Routes near you, sorted by how long you have."),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click(move |_| on_next.call(()))
                            .child("Get started"),
                    ),
            )
    }
}

pub struct Auth15 {
    key: Key,
}

component!(Auth15);
ndekoui_gpui::default_new!(Auth15);

#[allow(dead_code)]
impl Auth15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let screen = use_signal(window, cx, || Screen::Welcome);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let is_sent = use_signal(window, cx, || false);
        let code = use_signal(window, cx, String::new);
        let code_error = use_signal(window, cx, || None::<String>);
        let is_checking = use_signal(window, cx, || false);
        let is_done = use_signal(window, cx, || false);

        use_delay(window, cx, is_checking, CHECK_MS, {
            let code = code.clone();
            let code_error = code_error.clone();
            let is_checking = is_checking.clone();
            let is_done = is_done.clone();
            move || {
                is_checking.set(false);
                let is_right = *code.peek() == PREVIEW_CODE;
                if is_right {
                    is_done.set(true);
                    return;
                }
                code.set(String::new());
                code_error.set(Some("That code does not match".to_string()));
            }
        });

        let send_code = {
            let code = code.clone();
            let code_error = code_error.clone();
            let email = email.clone();
            let email_error = email_error.clone();
            let is_done = is_done.clone();
            let is_sent = is_sent.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let screen = screen.clone();
            move |_: FormEvent| {
                prevent_default();
                let name_problem = required_problem_of(&name.peek(), "Enter your name");
                let email_problem = email_problem_of(&email.peek());
                let has_name_problem = name_problem.is_some();
                let has_email_problem = email_problem.is_some();
                name_error.set(name_problem);
                email_error.set(email_problem);
                if has_name_problem || has_email_problem {
                    focus_problem();
                    return;
                }
                code.set(String::new());
                code_error.set(None);
                is_done.set(false);
                is_sent.set(true);
                screen.set(Screen::Code);
            }
        };

        let press = {
            let code = code.clone();
            let code_error = code_error.clone();
            let is_checking = is_checking.clone();
            move |key: &'static str| {
                code_error.set(None);
                if key == DELETE_KEY {
                    code.write().pop();
                    return;
                }
                let is_full = code.peek().len() == CODE_LENGTH;
                if is_full {
                    return;
                }
                code.write().push_str(key);
                let is_complete = code.peek().len() == CODE_LENGTH;
                if is_complete {
                    is_checking.set(true);
                }
            }
        };

        let start_again = {
            let code = code.clone();
            let email = email.clone();
            let is_done = is_done.clone();
            let is_sent = is_sent.clone();
            let name = name.clone();
            let screen = screen.clone();
            move |_| {
                name.set(String::new());
                email.set(String::new());
                code.set(String::new());
                is_sent.set(false);
                is_done.set(false);
                screen.set(Screen::Welcome);
            }
        };

        let current = screen();
        let shown_email = email.read().trim().to_string();

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_8()
                    .px_4()
                    .py_8(),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .text_center(),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(MountainIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .sm(|look| look.text_3xl().line_height(rems(2.25))),
                            )
                            .child("Three taps to the first walk"),
                    ),
            )
            .child(
                Segments::new()
                    .look(Look::new().lg(|look| look.hidden()))
                    .value(current.key())
                    .segments(segments_of())
                    .on_value_change({
                        let screen = screen.clone();
                        move |next: String| {
                            if let Some(next) = screen_of(&next) {
                                screen.set(next);
                            }
                        }
                    })
                    .label("Screen shown"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .max_w(rems(64.0))
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .gap_6()
                            .lg(|look| look.gap_8()),
                    )
                    .role(Role::Main)
                    .child(
                        Phone::new()
                            .look(phone_look_of(Screen::Welcome, current))
                            .label("Welcome screen")
                            .children(
                                WelcomeScreen::new()
                                    .on_next({
                                        let screen = screen.clone();
                                        move |_| screen.set(Screen::Account)
                                    })
                                    .roots(window, cx),
                            ),
                    )
                    .child(
                        Phone::new()
                            .look(phone_look_of(Screen::Account, current))
                            .label("Account screen")
                            .child(
                                Button::new()
                                    .look(Look::new().ml_neg_2().lg(|look| look.invisible()))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Back to the welcome screen")
                                    .on_click({
                                        let screen = screen.clone();
                                        move |_| screen.set(Screen::Welcome)
                                    })
                                    .child(ArrowLeftIcon::new()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5().pt_3().pb_6())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Create your account"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child("We send a short code to check your email."),
                                    ),
                            )
                            .child(
                                control::form(
                                    send_code,
                                    div()
                                        .look(Look::new().flex().flex_1().flex_col().gap_4())
                                        .child(
                                            TextField::new(name, name_error)
                                                .label("First name")
                                                .autocomplete("given-name")
                                                .placeholder("Oriane"),
                                        )
                                        .child(
                                            TextField::new(email, email_error)
                                                .label("Email")
                                                .kind("email")
                                                .autocomplete("email")
                                                .placeholder("name@company.com"),
                                        )
                                        .child(
                                            SubmitButton::new()
                                                .look(Look::new().mt_auto())
                                                .label("Send my code")
                                                .working_label("Sending")
                                                .is_working(false),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        Phone::new()
                            .look(phone_look_of(Screen::Code, current))
                            .label("Code screen")
                            .map(|parent| {
                                if is_done() {
                                    return parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_1()
                                                        .flex_col()
                                                        .items_center()
                                                        .justify_center()
                                                        .gap_4()
                                                        .text_center(),
                                                )
                                                .child(StatusOrb::new().tone(StatusOrbTone::Success))
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_xl()
                                                                .line_height(rems(1.75))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .balance(),
                                                        )
                                                        .child(format!("Lace up, {}", name.read().trim())),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child("Three walks near you are saved for today."),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().w_full())
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Lg)
                                                .on_click(start_again)
                                                .child("Start again"),
                                        );
                                }
                                if is_sent() {
                                    return parent
                                        .child(
                                            Button::new()
                                                .look(Look::new().ml_neg_2().lg(|look| look.invisible()))
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Icon)
                                                .aria_label("Back to the account screen")
                                                .on_click(move |_| screen.set(Screen::Account))
                                                .child(ArrowLeftIcon::new()),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1p5().pt_3().pb_5())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_xl()
                                                                .line_height(rems(1.75))
                                                                .font_weight(FontWeight::SEMIBOLD),
                                                        )
                                                        .child("Type the code"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .truncate()
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(format!("Sent to {shown_email}")),
                                                ),
                                        )
                                        .children(
                                            CodeSlots::new()
                                                .code(code())
                                                .has_error(code_error.read().is_some())
                                                .roots(window, cx),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().min_h_7().text_center())
                                                .child(ErrorPresence::new().error(code_error())),
                                        )
                                        .child(
                                            PreviewNote::new()
                                                .text("This preview accepts")
                                                .secret(PREVIEW_CODE),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().mt_auto())
                                                .child(Keypad::new().is_locked(is_checking()).on_key(press)),
                                        );
                                }
                                parent
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_1()
                                                    .flex_col()
                                                    .items_center()
                                                    .justify_center()
                                                    .gap_4()
                                                    .text_center(),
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
                                                    .child("No code yet"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child(
                                                        "Fill in the account screen and the keypad opens here.",
                                                    ),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(Look::new().lg(|look| look.hidden()))
                                                    .variant(ButtonVariant::Outline)
                                                    .on_click(move |_| screen.set(Screen::Account))
                                                    .child("Go to the account screen"),
                                            ),
                                    )
                            }),
                    ),
            )
    }
}
