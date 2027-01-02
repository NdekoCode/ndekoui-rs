pub mod choices;
pub mod data;
pub mod parts;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, BookOpenIcon, Building2Icon, LightbulbIcon, PencilIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::choices::ChoiceChips;
use self::data::{CREATE_MS, PRODUCT_NAME, ROLES, RoleName, role_of};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::rules::{email_problem_of, required_problem_of};

const SMALL_SCREEN: Pixels = px(640.0);

fn head_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_start()
        .justify_between()
        .gap_3()
}

fn role_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .group("group")
        .flex()
        .cursor_pointer()
        .items_start()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::Default,
        )
        .hover(|look| look.ring_color(theme().foreground.opacity(0.2)))
        .active(|look| look.scale(0.99))
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.05))
                .ring_color(theme().primary.opacity(0.5))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
        .sm(|look| look.flex_col().gap_6().p_5())
}

fn role_mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_data("group", "has-checked", |look| {
            look.text_color(theme().primary_ink)
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Choose,
    Form,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Choose => "choose",
        Step::Form => "form",
        Step::Done => "done",
    }
}

fn width_of(step: Step) -> Look {
    match step {
        Step::Choose => Look::new().w_full().max_w(rems(48.0)),
        _ => Look::new().w_full().max_w_96(),
    }
}

fn icon_of(role_id: &str) -> AnyElement {
    match role_id {
        "teach" => PencilIcon::new()
            .look(Look::new().size(rems(1.125)))
            .into_any_element(),
        "learn" => BookOpenIcon::new()
            .look(Look::new().size(rems(1.125)))
            .into_any_element(),
        _ => Building2Icon::new()
            .look(Look::new().size(rems(1.125)))
            .into_any_element(),
    }
}

struct RoleCards {
    key: Key,
    value: Signal<String>,
}

component!(RoleCards);

impl RoleCards {
    #[track_caller]
    pub fn new(value: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            value,
        }
    }
}

impl RenderOnce for RoleCards {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { value, .. } = self;

        let chosen = value;
        let is_wide = window.viewport_size().width >= SMALL_SCREEN;
        RadioGroup::new()
            .look(Look::new().grid().gap_3().sm(|look| look.grid_cols(3)))
            .aria_label("What brings you here?")
            .value(chosen())
            .on_value_change(move |next: String| chosen.set(next))
            .children(ROLES.iter().map(|role| {
                let mark = div()
                    .look(role_mark_look())
                    .data("aria-hidden", true)
                    .child(icon_of(role.id));
                let radio = RadioGroupItem::new()
                    .look(Look::new().mt_0p5())
                    .value(role.id);
                // On a phone the mark, the words and the button share one line.
                let (head, tail) = if is_wide {
                    let head = div()
                        .look(head_look())
                        .child(mark)
                        .child(radio)
                        .into_any_element();
                    (head, None)
                } else {
                    (mark.into_any_element(), Some(radio))
                };
                html::label()
                    .key(role.id)
                    .look(role_card_look())
                    .child(head)
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(role.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(role.line),
                            ),
                    )
                    .children(tail)
            }))
    }
}

struct ChosenRole {
    key: Key,
    role: &'static RoleName,
    is_locked: bool,
    on_change: EventHandler<()>,
}

component!(ChosenRole);

impl ChosenRole {
    #[track_caller]
    pub fn new(role: &'static RoleName) -> Self {
        Self {
            key: Key::here(),
            role,
            is_locked: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(()) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ChosenRole {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            role,
            is_locked,
            on_change,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_2p5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().primary_ink)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .data("aria-hidden", true)
                    .child(icon_of(role.id)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(role.label),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_locked)
                    .on_click(move |_| on_change.call(()))
                    .child("Change role"),
            )
    }
}

pub struct Auth08 {
    key: Key,
}

component!(Auth08);
ndekoui_gpui::default_new!(Auth08);

#[allow(dead_code)]
impl Auth08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Choose);
        let has_moved = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let role_id = use_signal(window, cx, || ROLES[0].id.to_string());
        let choice = use_signal(window, cx, String::new);
        let detail = use_signal(window, cx, String::new);
        let detail_error = use_signal(window, cx, || None::<String>);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);

        let role = role_of(&role_id.read()).unwrap_or(&ROLES[0]);

        use_delay(window, cx, is_creating, CREATE_MS, {
            let is_creating = is_creating.clone();
            let step = step.clone();
            move || {
                is_creating.set(false);
                step.set(Step::Done);
            }
        });

        let open_form = {
            let choice = choice.clone();
            let detail = detail.clone();
            let detail_error = detail_error.clone();
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |_| {
                has_moved.set(true);
                detail.set(String::new());
                detail_error.set(None);
                choice.set(role.choices[0].to_string());
                step.set(Step::Form);
            }
        };

        let submit = {
            let detail = detail.clone();
            let detail_error = detail_error.clone();
            let email = email.clone();
            let email_error = email_error.clone();
            let is_creating = is_creating.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_creating() {
                    return;
                }
                let name_problem = required_problem_of(&name.peek(), "Enter your name");
                let email_problem = email_problem_of(&email.peek());
                let detail_problem = required_problem_of(&detail.peek(), role.detail_problem);
                let problems = [&name_problem, &email_problem, &detail_problem];
                let has_problem = problems.iter().any(|problem| problem.is_some());
                name_error.set(name_problem);
                email_error.set(email_problem);
                detail_error.set(detail_problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_creating.set(true);
            }
        };

        let current = step();
        let takes_focus = *has_moved.peek();

        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Choose => Roots::new()
                    .child(
                        StepTitle::new()
                            .look(Look::new().sm(|look| look.items_center().text_center()))
                            .title(format!("What brings you to {PRODUCT_NAME}?"))
                            .takes_focus(takes_focus)
                            .child("Pick one. The next screen asks only what that role needs."),
                    )
                    .child(RoleCards::new(role_id))
                    .child(
                        Button::new()
                            .look(Look::new().w_full().sm(|look| look.mx_auto().w_56()))
                            .size(ButtonSize::Lg)
                            .on_click(open_form.clone())
                            .child("Continue"),
                    )
                    .into_any_element(),
                Step::Form => Roots::new()
                    .child(ChosenRole::new(role).is_locked(is_creating()).on_change({
                        let step = step.clone();
                        move |_| step.set(Step::Choose)
                    }))
                    .child(
                        StepTitle::new()
                            .title(role.form_title)
                            .takes_focus(true)
                            .child("It takes about a minute."),
                    )
                    .child(control::form(
                        submit.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                TextField::new(name, name_error)
                                    .label("Your name")
                                    .autocomplete("name")
                                    .placeholder("Oriane Veldt")
                                    .read_only(is_creating()),
                            )
                            .child(
                                TextField::new(email, email_error)
                                    .label("Email")
                                    .kind("email")
                                    .autocomplete("email")
                                    .placeholder("name@school.example")
                                    .read_only(is_creating()),
                            )
                            .child(
                                TextField::new(detail, detail_error)
                                    .label(role.detail_label)
                                    .placeholder(role.detail_placeholder)
                                    .read_only(is_creating()),
                            )
                            .child(ChoiceChips::new(role.choices, choice).label(role.choice_label))
                            .child(
                                SubmitButton::new()
                                    .label(role.submit_label)
                                    .working_label("One moment")
                                    .is_working(is_creating()),
                            ),
                    ))
                    .into_any_element(),
                Step::Done => Roots::new()
                    .child(StatusOrb::new().tone(StatusOrbTone::Success))
                    .child(
                        StepTitle::new()
                            .title(format!("Welcome, {}", name.read().trim()))
                            .takes_focus(true)
                            .child(role.done_line),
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
                                    .child(role.detail_label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_right()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(detail.read().trim().to_string()),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Email"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_right()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(email.read().trim().to_string()),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Answer"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_right()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(choice.to_string()),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click({
                                let step = step.clone();
                                move |_| step.set(Step::Choose)
                            })
                            .child(ArrowLeftIcon::new())
                            .child("Start with another role"),
                    )
                    .into_any_element(),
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
                    .px_4()
                    .py_5()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(
                div().child(
                    BrandLine::new()
                        .name(PRODUCT_NAME)
                        .child(LightbulbIcon::new().look(Look::new().size_4())),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .py_10(),
                    )
                    .role(Role::Main)
                    .child(
                        div().look(width_of(current)).child(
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
    }
}
