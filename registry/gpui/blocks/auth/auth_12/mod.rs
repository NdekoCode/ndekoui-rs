pub mod data;
pub mod parts;
pub mod place_card;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::SendIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::wash::{Wash, WashShape};

use self::data::{JOIN_MS, PRODUCT_NAME};
use self::parts::{BrandLine, TextField, focus_problem, focus_title, use_delay};
use self::place_card::PlaceCard;
use self::rules::email_problem_of;

const FORM: &str = "form";

const JOINED: &str = "joined";

fn title_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "You are on the list";
    }
    "Folded letters, sent the slow way"
}

fn line_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "We write once, on the day your turn comes. Bring friends along to get there sooner.";
    }
    "Paperkite prints and posts the letters you type. We open to a few people at a time."
}

pub struct Auth12 {
    key: Key,
}

component!(Auth12);
ndekoui_gpui::default_new!(Auth12);

#[allow(dead_code)]
impl Auth12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || FORM);
        let is_joining = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);

        use_delay(window, cx, is_joining, JOIN_MS, {
            let is_joining = is_joining.clone();
            let step = step.clone();
            move || {
                is_joining.set(false);
                step.set(JOINED);
                focus_title();
            }
        });

        let join = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_joining = is_joining.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_joining() {
                    return;
                }
                let problem = email_problem_of(&email.peek());
                let has_problem = problem.is_some();
                email_error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_joining.set(true);
            }
        };

        let leave = {
            let email = email.clone();
            let step = step.clone();
            move |_| {
                email.set(String::new());
                step.set(FORM);
                focus_title();
            }
        };

        let is_joined = step() == JOINED;
        let own_email = email.read().trim().to_lowercase();

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .relative()
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(Wash::new().shape(WashShape::Top))
            .child(
                div().look(Look::new().flex().justify_center()).child(
                    BrandLine::new()
                        .name(PRODUCT_NAME)
                        .child(SendIcon::new().look(Look::new().size_4())),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(28.0))
                            .flex_1()
                            .flex_col()
                            .justify_center()
                            .gap_8()
                            .py_12(),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3().text_center())
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .tabindex(-1)
                                    .child(title_of(is_joined)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(line_of(is_joined)),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .content_look(Look::new().relative())
                            .child(StepSwap::new().step_key(step()).content(move || {
                                if is_joined {
                                    Roots::new()
                                        .child(PlaceCard::new().email(own_email.clone()))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .justify_center()
                                                        .gap_x_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().max_w_full().truncate())
                                                        .child(format!("Joined as {own_email}.")),
                                                )
                                                .child(
                                                    Button::new()
                                                        .look(
                                                            Look::new()
                                                                .h_auto()
                                                                .px_0()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .variant(ButtonVariant::Link)
                                                        .on_click(leave.clone())
                                                        .child("Leave the list"),
                                                ),
                                        )
                                        .into_any_element()
                                } else {
                                    control::form(
                                    join.clone(),
                                    div()
                                        .look(Look::new().flex().flex_col().gap_4())
                                        .child(
                                            TextField::new(email, email_error)
                                                .label("Email")
                                                .kind("email")
                                                .autocomplete("email")
                                                .placeholder("name@company.com")
                                                .read_only(is_joining()),
                                        )
                                        .child(
                                            SubmitButton::new()
                                                .label("Join the waitlist")
                                                .working_label("Saving your place")
                                                .is_working(is_joining()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_center()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    "One email when it is your turn, nothing else.",
                                                ),
                                        ),
                                )
                                .into_any_element()
                                }
                            })),
                    ),
            )
    }
}
