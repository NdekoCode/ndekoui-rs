pub mod data;
pub mod parts;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon, KeyIcon, LayersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CHECK_MS, COMPANIES, Company, HANDOFF_MS, IDENTITY_NAME, Outcome, PRODUCT_NAME, Step,
    company_of, domain_of, domain_problem_of,
};
use self::parts::{BrandLine, TextField, focus_problem, use_delay};

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().foreground)
        .flex()
        .size_12()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
}

fn sample_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn announcement_of(step: Step) -> &'static str {
    match step {
        Step::Domain => "",
        Step::HandOff => "Opening your company sign-in",
        Step::SignedIn => "You are signed in",
        Step::NotSetUp => "Single sign-on is not set up for this company",
        Step::Refused => "Your company refused this account",
    }
}

struct Bridge {
    key: Key,
}

component!(Bridge);

impl Bridge {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Bridge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().items_center().justify_center().gap_3())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(tile_look())
                    .child(LayersIcon::new().look(Look::new().size_5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.08))
                            .relative()
                            .h_1()
                            .w_20()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w_1_3()
                                .animate(Animation::Pulse)
                                .rounded_full()
                                .motion_reduce(|look| look.animate(Animation::None)),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .right_0()
                                .w_1_3()
                                .animate(Animation::Pulse)
                                .rounded_full()
                                .animation_delay(600)
                                .motion_reduce(|look| look.animate(Animation::None)),
                        ),
                    ),
            )
            .child(
                div()
                    .look(tile_look())
                    .child(KeyIcon::new().look(Look::new().size_5())),
            )
    }
}

pub struct Auth13 {
    key: Key,
}

component!(Auth13);
ndekoui_gpui::default_new!(Auth13);

#[allow(dead_code)]
impl Auth13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Domain);
        let has_moved = use_signal(window, cx, || false);
        let is_checking = use_signal(window, cx, || false);
        let is_leaving = use_signal(window, cx, || false);
        let domain = use_signal(window, cx, String::new);
        let domain_error = use_signal(window, cx, || None::<String>);
        let is_remembered = use_signal(window, cx, || true);
        let company = use_signal(window, cx, || &COMPANIES[0]);

        use_delay(window, cx, is_checking, CHECK_MS, {
            let company = company.clone();
            let domain = domain.clone();
            let has_moved = has_moved.clone();
            let is_checking = is_checking.clone();
            let is_leaving = is_leaving.clone();
            let step = step.clone();
            move || {
                is_checking.set(false);
                has_moved.set(true);
                let found = company_of(&domain_of(&domain.peek()));
                let Some(found) = found else {
                    return;
                };
                company.set(found);
                if found.outcome == Outcome::NotSetUp {
                    step.set(Step::NotSetUp);
                    return;
                }
                step.set(Step::HandOff);
                is_leaving.set(true);
            }
        });

        use_delay(window, cx, is_leaving, HANDOFF_MS, {
            let company = company.clone();
            let is_leaving = is_leaving.clone();
            let step = step.clone();
            move || {
                is_leaving.set(false);
                let is_refused = company.peek().outcome == Outcome::Refused;
                if is_refused {
                    step.set(Step::Refused);
                    return;
                }
                step.set(Step::SignedIn);
            }
        });

        let submit = {
            let domain = domain.clone();
            let domain_error = domain_error.clone();
            let is_checking = is_checking.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_checking() {
                    return;
                }
                let problem = domain_problem_of(&domain.peek());
                let has_problem = problem.is_some();
                domain_error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_checking.set(true);
            }
        };

        let pick = {
            let domain = domain.clone();
            let domain_error = domain_error.clone();
            move |company: &'static Company| {
                domain.set(company.domain.to_string());
                domain_error.set(None);
            }
        };

        let back = {
            let domain = domain.clone();
            let is_leaving = is_leaving.clone();
            let is_remembered = is_remembered.clone();
            let step = step.clone();
            move || {
                is_leaving.set(false);
                if !is_remembered() {
                    domain.set(String::new());
                }
                step.set(Step::Domain);
            }
        };

        let current = step();
        let chosen = company();
        let takes_focus = *has_moved.peek();

        let shown_step = Drawing::new({
            let chosen = chosen.clone();
            {
                let current = current.clone();
                let is_checking = is_checking.clone();
                move || {
                    match current {
                    Step::Domain => {
                        Roots::new()
                            .child(
                                AuthHead::new()
                                    .mark(
                                        div()
                                            .look(tile_look())
                                            .child(KeyIcon::new().look(Look::new().size_5()))
                                            .into_any_element(),
                                    )
                                    .title("Sign in with your company")
                                    .child(
                                        "We send you to the sign-in page your company already uses.",
                                    ),
                            )
                            .child(
                                control::form(
                                    submit.clone(),
                                    div()
                                        .look(Look::new().flex().flex_col().gap_4())
                                        .child(
                                            TextField::new(domain, domain_error)
                                                .label("Work email or company domain")
                                                .autocomplete("email")
                                                .placeholder("company.com")
                                                .read_only(is_checking())
                                                .takes_focus(takes_focus),
                                        )
                                        .child(
                                            html::label()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .w_fit()
                                                        .cursor_pointer()
                                                        .items_center()
                                                        .gap_2()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(
                                                    Checkbox::new()
                                                        .checked(is_remembered())
                                                        .on_checked_change({
                                                            let is_remembered = is_remembered.clone();
                                                            move |next: bool| is_remembered.set(next)
                                                        }),
                                                )
                                                .child("Remember my company"),
                                        )
                                        .child(
                                            SubmitButton::new()
                                                .label("Continue")
                                                .working_label("Finding your company")
                                                .is_working(is_checking()),
                                        ),
                                ),
                            )
                            .into_any_element()
                    }
                    Step::HandOff => {
                        Roots::new()
                            .child(
                                AuthHead::new()
                                    .mark(Bridge::new().into_any_element())
                                    .title(format!("Taking you to {IDENTITY_NAME}"))
                                    .child(
                                        format!(
                                            "{} checks who you are there, then sends you back.", chosen
                                            .name
                                        ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let back = back.clone();
                                        move |_| back()
                                    })
                                    .child("Cancel"),
                            )
                            .into_any_element()
                    }
                    Step::SignedIn => {
                        Roots::new()
                            .child(
                                AuthHead::new()
                                    .mark(
                                        StatusOrb::new()
                                            .tone(StatusOrbTone::Success)
                                            .into_any_element(),
                                    )
                                    .title(format!("Welcome to {}", chosen.name))
                                    .child(
                                        format!(
                                            "{IDENTITY_NAME} confirmed your account. You stay signed in until your company ends the session."
                                        ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let back = back.clone();
                                        move |_| back()
                                    })
                                    .child("Sign out"),
                            )
                            .into_any_element()
                    }
                    Step::NotSetUp => {
                        Roots::new()
                            .child(
                                AuthHead::new()
                                    .mark(
                                        StatusOrb::new()
                                            .tone(StatusOrbTone::Info)
                                            .into_any_element(),
                                    )
                                    .title(format!("{} is not connected yet", chosen.name))
                                    .child(
                                        format!(
                                            "Ask the person who runs {PRODUCT_NAME} at your company to turn on single sign-on. They find it under Security in the settings."
                                        ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let back = back.clone();
                                        move |_| back()
                                    })
                                    .child(ArrowLeftIcon::new())
                                    .child("Try another domain"),
                            )
                            .into_any_element()
                    }
                    Step::Refused => {
                        Roots::new()
                            .child(
                                AuthHead::new()
                                    .mark(
                                        StatusOrb::new()
                                            .tone(StatusOrbTone::Error)
                                            .into_any_element(),
                                    )
                                    .title(format!("{} said no", chosen.name))
                                    .child(
                                        format!(
                                            "Your account exists, but it has no access to {PRODUCT_NAME}. Your IT team can add you to the right group."
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        Button::new()
                                            .look(Look::new().w_full())
                                            .size(ButtonSize::Lg)
                                            .on_click({
                                                let is_leaving = is_leaving.clone();
                                                let step = step.clone();
                                                move |_| {
                                                    step.set(Step::HandOff);
                                                    is_leaving.set(true);
                                                }
                                            })
                                            .child("Try again"),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().w_full())
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Lg)
                                            .on_click({
                                                let back = back.clone();
                                                move |_| back()
                                            })
                                            .child(ArrowLeftIcon::new())
                                            .child("Use another domain"),
                                    ),
                            )
                            .into_any_element()
                    }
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
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(LiveRegion::new().message(announcement_of(current)))
            .child(
                BrandLine::new()
                    .name(PRODUCT_NAME)
                    .child(LayersIcon::new().look(Look::new().size_4())),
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
                            .gap_6()
                            .py_10(),
                    )
                    .role(Role::Main)
                    .child(
                        AuthCard::new().child(
                            StepSwap::new()
                                .step_key(current.key())
                                .content(move || shown_step.clone()),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().w_full().max_w(rems(25.0)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2p5()
                                            .pb_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Domains to try in this preview"),
                            )
                            .children(COMPANIES.iter().map(|sample| {
                                html::button()
                                    .key(sample.domain)
                                    .look(sample_look())
                                    .disabled(current != Step::Domain || is_checking())
                                    .on_click({
                                        let pick = pick.clone();
                                        move |_| pick(sample)
                                    })
                                    .child(
                                        CompanyMark::new()
                                            .seed(sample.name)
                                            .size(CompanyMarkSize::Md),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .block()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(sample.domain),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .block()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(sample.line),
                                            ),
                                    )
                                    .child(ArrowRightIcon::new().look(
                                        Look::new().text_color(theme().muted_foreground).size_4(),
                                    ))
                            })),
                    ),
            )
    }
}
