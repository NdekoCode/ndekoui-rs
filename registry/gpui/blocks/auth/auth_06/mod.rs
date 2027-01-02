pub mod choices;
pub mod data;
pub mod parts;
pub mod rules;
pub mod workspace_view;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::LeafIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::wash::{Wash, WashShape};

use self::choices::{COLORS, ChoiceChips, ColorChoice};
use self::data::{CREATE_MS, PRODUCT_NAME, TEAM_TYPES};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::rules::{email_problem_of, required_problem_of};
use self::workspace_view::WorkspaceView;

const FORM: &str = "form";

const DONE: &str = "done";

pub struct Auth06 {
    key: Key,
}

component!(Auth06);
ndekoui_gpui::default_new!(Auth06);

#[allow(dead_code)]
impl Auth06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || FORM);
        let has_moved = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let workspace = use_signal(window, cx, String::new);
        let workspace_error = use_signal(window, cx, || None::<String>);
        let person = use_signal(window, cx, String::new);
        let person_error = use_signal(window, cx, || None::<String>);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let color = use_signal(window, cx, || COLORS[0].1.to_string());
        let team = use_signal(window, cx, || TEAM_TYPES[0].to_string());

        use_delay(window, cx, is_creating, CREATE_MS, {
            let has_moved = has_moved.clone();
            let is_creating = is_creating.clone();
            let step = step.clone();
            move || {
                is_creating.set(false);
                has_moved.set(true);
                step.set(DONE);
            }
        });

        let submit = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_creating = is_creating.clone();
            let person = person.clone();
            let person_error = person_error.clone();
            let workspace = workspace.clone();
            let workspace_error = workspace_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_creating() {
                    return;
                }
                let workspace_problem =
                    required_problem_of(&workspace.peek(), "Name your workspace");
                let person_problem = required_problem_of(&person.peek(), "Enter your name");
                let email_problem = email_problem_of(&email.peek());
                let problems = [&workspace_problem, &person_problem, &email_problem];
                let has_problem = problems.iter().any(|problem| problem.is_some());
                workspace_error.set(workspace_problem);
                person_error.set(person_problem);
                email_error.set(email_problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_creating.set(true);
            }
        };

        let start_again = {
            let color = color.clone();
            let email = email.clone();
            let person = person.clone();
            let step = step.clone();
            let team = team.clone();
            let workspace = workspace.clone();
            move |_| {
                workspace.set(String::new());
                person.set(String::new());
                email.set(String::new());
                color.set(COLORS[0].1.to_string());
                team.set(TEAM_TYPES[0].to_string());
                step.set(FORM);
            }
        };

        let takes_focus = *has_moved.peek();
        let is_form = step() == FORM;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .grid()
                    .min_h(vh(100.0))
                    .w_full()
                    .lg(|look| look.grid_columns(&[Track::UpTo(28.0), Track::Fr(1.0)])),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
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
                            .child(LeafIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .w_full()
                                    .max_w_96()
                                    .flex_1()
                                    .flex_col()
                                    .justify_center(),
                            )
                            .child(
                                AnimatedSize::new()
                                    .content_look(Look::new().relative())
                                    .child(
                                        StepSwap::new()
                                            .step_key(step())
                                            .content({
                                                let color = color.clone();
                                                let person = person.clone();
                                                let team = team.clone();
                                                let workspace = workspace.clone();
                                                move || {
                                                    if is_form {
                                                        Roots::new()
                                                            .child(
                                                                StepTitle::new()
                                                                    .title("Name your workspace")
                                                                    .takes_focus(takes_focus)
                                                                    .child(
                                                                        "It takes shape beside the form as you type. You can change everything later.",
                                                                    ),
                                                            )
                                                            .child(
                                                                control::form(
                                                                    submit.clone(),
                                                                    div()
                                                                        .look(Look::new().flex().flex_col().gap_4())
                                                                        .child(
                                                                            TextField::new(workspace, workspace_error)
                                                                                .label("Workspace name")
                                                                                .autocomplete("organization")
                                                                                .placeholder("Tidewater Studio")
                                                                                .read_only(is_creating()),
                                                                        )
                                                                        .child(
                                                                            TextField::new(person, person_error)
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
                                                                                .placeholder("name@company.com")
                                                                                .read_only(is_creating()),
                                                                        )
                                                                        .child(
                                                                            ChoiceChips::new(&TEAM_TYPES, team)
                                                                                .label("What does the team do?"),
                                                                        )
                                                                        .child(ColorChoice::new(color).label("Workspace colour"))
                                                                        .child(
                                                                            SubmitButton::new()
                                                                                .label("Create workspace")
                                                                                .working_label("Creating workspace")
                                                                                .is_working(is_creating()),
                                                                        ),
                                                                ),
                                                            )
                                                            .into_any_element()
                                                    } else {
                                                        Roots::new()
                                                            .child(StatusOrb::new().tone(StatusOrbTone::Success))
                                                            .child(
                                                                StepTitle::new()
                                                                    .title(format!("{} is ready", workspace.read().trim()))
                                                                    .takes_focus(true)
                                                                    .child("We sent a confirmation link to ")
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().foreground)
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(email.read().trim().to_string()),
                                                                    )
                                                                    .child(". Open it within a day to keep the workspace."),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .look(Look::new().w_full())
                                                                    .variant(ButtonVariant::Outline)
                                                                    .size(ButtonSize::Lg)
                                                                    .on_click(start_again.clone())
                                                                    .child("Create another workspace"),
                                                            )
                                                            .into_any_element()
                                                    }
                                                }
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_4()
                            .overflow_hidden()
                            .px_5()
                            .py_10()
                            .sm(|look| look.px_10()),
                    )
                    .role(Role::Complementary)
                    .aria_label("How your workspace will look")
                    .child(
                        Wash::new().shape(WashShape::Cover).color(css_color(&color())),
                    )
                    .child(WorkspaceView::new(workspace, person, color, team))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("A live look at your workspace"),
                    ),
            )
    }
}
