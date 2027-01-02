pub mod data;
pub mod parts;
pub mod password_field;
pub mod profile_card;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, CheckIcon, FeatherIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CREATE_MS, DONE, PRODUCT_NAME, STEP_COUNT, STEPS, TOPIC_LIMIT, TOPICS, headline_problem_of,
    position_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::profile_card::ProfileCard;
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

fn topic_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .bg(theme().card)
        .text_color(theme().muted_foreground)
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_3p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(
            Moves::COLORS | Moves::MOVE | Moves::OPACITY,
            150,
            Curve::Default,
        )
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.08))
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.4))
        })
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn key_of(step: usize) -> &'static str {
    let info = STEPS.get(step);
    let Some(info) = info else {
        return "done";
    };
    info.key
}

fn fill_of(index: usize, step: usize) -> Look {
    if index <= step {
        return Look::new()
            .bg(theme().primary)
            .block()
            .h_1()
            .origin(0.0, 0.5)
            .rounded_full()
            .transition(Moves::MOVE, 200, Curve::OutStrong);
    }
    Look::new()
        .bg(theme().primary)
        .block()
        .h_1()
        .origin(0.0, 0.5)
        .scale_x(0.0)
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

struct Progress {
    key: Key,
    step: usize,
}

component!(Progress);

impl Progress {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step: 0,
        }
    }

    pub fn step(mut self, step: usize) -> Self {
        self.step = step;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let position = position_of(step + 1);
        let info = STEPS.get(step);
        let name = info.map_or("Done", |info| info.name);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().grid().grid_cols(4).gap_1p5())
                    .role(Role::ProgressIndicator)
                    .aria_label("Sign-up progress")
                    .aria_min_numeric_value(1f64)
                    .aria_max_numeric_value((STEP_COUNT) as f64)
                    .aria_numeric_value((position) as f64)
                    .aria_value(format!("Step {position} of {STEP_COUNT}, {name}"))
                    .children((0..STEP_COUNT).map(|index| {
                        div()
                            .id(index)
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.08))
                                    .block()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .child(div().look(fill_of(index, step)))
                    })),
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
                    .child(format!("Step {position} of {STEP_COUNT}, {name}")),
            )
    }
}

struct ReviewRow {
    key: Key,
    label: &'static str,
    value: String,
    on_edit: EventHandler<()>,
}

component!(ReviewRow);

impl ReviewRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for ReviewRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            on_edit,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_center().gap_3().py_2p5())
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(value),
                    ),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Edit {label}"))
                    .on_click(move |_| on_edit.call(()))
                    .child("Edit"),
            )
    }
}

pub struct Auth09 {
    key: Key,
}

component!(Auth09);
ndekoui_gpui::default_new!(Auth09);

#[allow(dead_code)]
impl Auth09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || 0_usize);
        let has_moved = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let headline = use_signal(window, cx, String::new);
        let headline_error = use_signal(window, cx, || None::<String>);
        let topics = use_signal(window, cx, Vec::<&'static str>::new);

        use_delay(window, cx, is_creating, CREATE_MS, {
            let is_creating = is_creating.clone();
            let step = step.clone();
            move || {
                is_creating.set(false);
                step.set(DONE);
            }
        });

        let go_to = {
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |next: usize| {
                has_moved.set(true);
                step.set(next);
            }
        };

        let submit = {
            let email = email.clone();
            let email_error = email_error.clone();
            let go_to = go_to.clone();
            let headline = headline.clone();
            let headline_error = headline_error.clone();
            let is_creating = is_creating.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_creating() {
                    return;
                }
                let current = *step.peek();
                let has_problem = match current {
                    0 => {
                        let email_problem = email_problem_of(&email.peek());
                        let password_problem = password_problem_of(&password.peek());
                        let has_email_problem = email_problem.is_some();
                        let has_password_problem = password_problem.is_some();
                        email_error.set(email_problem);
                        password_error.set(password_problem);
                        has_email_problem || has_password_problem
                    }
                    1 => {
                        let name_problem = required_problem_of(&name.peek(), "Enter your name");
                        let headline_problem = headline_problem_of(&headline.peek());
                        let has_name_problem = name_problem.is_some();
                        let has_headline_problem = headline_problem.is_some();
                        name_error.set(name_problem);
                        headline_error.set(headline_problem);
                        has_name_problem || has_headline_problem
                    }
                    _ => false,
                };
                if has_problem {
                    focus_problem();
                    return;
                }
                let is_last = current + 1 == STEP_COUNT;
                if is_last {
                    is_creating.set(true);
                    return;
                }
                go_to(current + 1);
            }
        };

        let toggle_topic = {
            let topics = topics.clone();
            move |topic: &'static str| {
                let is_chosen = topics.peek().contains(&topic);
                if is_chosen {
                    topics.write().retain(|chosen| *chosen != topic);
                    return;
                }
                topics.write().push(topic);
            }
        };

        let start_again = {
            let email = email.clone();
            let headline = headline.clone();
            let name = name.clone();
            let password = password.clone();
            let step = step.clone();
            let topics = topics.clone();
            move |_| {
                email.set(String::new());
                password.set(String::new());
                name.set(String::new());
                headline.set(String::new());
                topics.set(Vec::new());
                step.set(0);
            }
        };

        let current = step();
        let takes_focus = *has_moved.peek();
        let chosen = topics();
        let is_full = chosen.len() == TOPIC_LIMIT;
        let topic_line = chosen.join(", ");
        let shown_topics = match chosen.is_empty() {
            true => "None picked".to_string(),
            false => topic_line,
        };
        let shown_headline = match headline.read().trim().is_empty() {
            true => "Left empty".to_string(),
            false => headline.read().trim().to_string(),
        };

        let fields = Drawing::new({
            let go_to = go_to.clone();
            move || match current {
                0 => Roots::new()
                    .child(
                        TextField::new(email, email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("email")
                            .placeholder("name@company.com"),
                    )
                    .child(
                        PasswordField::new(password, password_error)
                            .label("Choose a password")
                            .autocomplete("new-password"),
                    )
                    .child(RuleList::new(password))
                    .into_any_element(),
                1 => Roots::new()
                    .child(
                        TextField::new(name, name_error)
                            .label("Your name")
                            .autocomplete("name")
                            .placeholder("Oriane Veldt"),
                    )
                    .child(
                        TextField::new(headline, headline_error)
                            .label("One line about you")
                            .placeholder("Makes boxes out of old maps")
                            .hint("Optional, up to 60 characters."),
                    )
                    .into_any_element(),
                2 => Roots::new()
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_2())
                            .role(Role::Group)
                            .aria_label("Topics")
                            .children(TOPICS.into_iter().map(|topic| {
                                html::button()
                                    .key(topic)
                                    .look(topic_look())
                                    .aria_pressed(chosen.contains(&topic))
                                    .disabled(is_full && !chosen.contains(&topic))
                                    .on_click({
                                        let toggle_topic = toggle_topic.clone();
                                        let topic = topic;
                                        move |_| toggle_topic(topic)
                                    })
                                    .when(chosen.contains(&topic), |parent| {
                                        parent.child(CheckIcon::new().look(Look::new().size_3p5()))
                                    })
                                    .child(topic)
                            })),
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
                            .child(format!("{} of {TOPIC_LIMIT} picked", chosen.len())),
                    )
                    .into_any_element(),
                _ => div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_1(),
                    )
                    .child(
                        ReviewRow::new()
                            .label("Email")
                            .value(email.read().trim().to_string())
                            .on_edit({
                                let go_to = go_to.clone();
                                move |_| go_to(0)
                            }),
                    )
                    .child(
                        ReviewRow::new()
                            .label("Name")
                            .value(name.read().trim().to_string())
                            .on_edit({
                                let go_to = go_to.clone();
                                move |_| go_to(1)
                            }),
                    )
                    .child(
                        ReviewRow::new()
                            .label("One line")
                            .value(shown_headline.clone())
                            .on_edit({
                                let go_to = go_to.clone();
                                move |_| go_to(1)
                            }),
                    )
                    .child(
                        ReviewRow::new()
                            .label("Topics")
                            .value(shown_topics.clone())
                            .on_edit({
                                let go_to = go_to.clone();
                                move |_| go_to(2)
                            }),
                    )
                    .into_any_element(),
            }
        });

        let is_last = current + 1 == STEP_COUNT;
        let submit_label = match is_last {
            true => "Create account",
            false => "Continue",
        };

        let shown_step = Drawing::new({
            let current = current.clone();
            let name = name.clone();
            move || {
                match STEPS.get(current) {
                Some(info) => {
                    Roots::new()
                        .child(
                            StepTitle::new()
                                .title(info.title)
                                .takes_focus(takes_focus)
                                .child(info.line),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(fields.clone())
                                    .child(
                                        div()
                                            .look(Look::new().flex().gap_2())
                                            .when(
                                                current > 0,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            Button::new()
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Lg)
                                                                .disabled(is_creating())
                                                                .on_click({
                                                                    let current = current.clone();
                                                                    let go_to = go_to.clone();
                                                                    move |_| go_to(current - 1)
                                                                })
                                                                .child(ArrowLeftIcon::new())
                                                                .child("Back"),
                                                        )
                                                },
                                            )
                                            .child(
                                                SubmitButton::new()
                                                    .look(Look::new().min_w_0().flex_1())
                                                    .label(submit_label)
                                                    .working_label("Creating account")
                                                    .is_working(is_creating()),
                                            ),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                None => {
                    Roots::new()
                        .child(StatusOrb::new().tone(StatusOrbTone::Success))
                        .child(
                            StepTitle::new()
                                .title(format!("Welcome, {}", name.read().trim()))
                                .takes_focus(true)
                                .child(
                                    "Your profile is live. Confirm your email within a week to keep posting.",
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click(start_again.clone())
                                .child("Create another account"),
                        )
                        .into_any_element()
                }
            }
            }
        });

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .grid()
                    .min_h(vh(100.0))
                    .w_full()
                    .lg(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(26.0)])),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .gap_10()
                            .px_5()
                            .py_6()
                            .sm(|look| look.px_10()),
                    )
                    .role(Role::Main)
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(FeatherIcon::new().look(Look::new().size_4())),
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
                                    .gap_8(),
                            )
                            .child(Progress::new().step(current))
                            .child(
                                AnimatedSize::new()
                                    .content_look(Look::new().relative())
                                    .child(
                                        StepSwap::new()
                                            .step_key(key_of(current))
                                            .content(move || shown_step.clone()),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_4()
                            .px_5()
                            .py_10(),
                    )
                    .role(Role::Complementary)
                    .aria_label("Your profile card")
                    .child(ProfileCard::new(name, headline, topics))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("How members will see you"),
                    ),
            )
    }
}
