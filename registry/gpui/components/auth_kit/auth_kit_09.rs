use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::Building2Icon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::selected_mark::SelectedMark;

const REDIRECT_MS: u64 = 1600;

const UNKNOWN: &str = "No organization has set up single sign-on for this domain";

#[derive(Debug, PartialEq, Eq, Clone)]
struct Organization {
    name: &'static str,
    domain: &'static str,
    provider: &'static str,
}

const ORGANIZATIONS: [Organization; 2] = [
    Organization {
        name: "Fernhollow",
        domain: "fernhollow.example",
        provider: "Fernhollow staff portal",
    },
    Organization {
        name: "Tarn and Ash",
        domain: "tarnandash.example",
        provider: "Studio directory",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Email,
    Redirecting,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Email | Step::Redirecting => "email",
        Step::Done => "done",
    }
}

fn organization_index_of(email: &str) -> Option<usize> {
    let trimmed = email.trim();
    let (_, domain) = trimmed.split_once('@')?;
    let lowered = domain.to_lowercase();
    ORGANIZATIONS
        .iter()
        .position(|organization| organization.domain == lowered)
}

fn name_of(index: Option<usize>) -> &'static str {
    let organization = index.and_then(|index| ORGANIZATIONS.get(index));
    organization.map_or("your organization", |organization| organization.name)
}

fn provider_of(index: Option<usize>) -> &'static str {
    let organization = index.and_then(|index| ORGANIZATIONS.get(index));
    organization.map_or("its sign in page", |organization| organization.provider)
}

fn action_label_of(index: Option<usize>) -> String {
    if index.is_none() {
        return "Continue".to_string();
    }
    let name = name_of(index);
    format!("Continue with {name}")
}

fn sso_problem_of(email: &str) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let is_unknown = organization_index_of(email).is_none();
    is_unknown.then(|| UNKNOWN.to_string())
}

pub struct AuthKit09 {
    key: Key,
}

component!(AuthKit09);
ndekoui_gpui::default_new!(AuthKit09);

#[allow(dead_code)]
impl AuthKit09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Email);
        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let last_found = use_signal(window, cx, || None::<usize>);
        let found = organization_index_of(&email.read());
        let is_found = found.is_some();
        let is_redirecting = step() == Step::Redirecting;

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
        let change_email = {
            let email = email.clone();
            let error = error.clone();
            let last_found = last_found.clone();
            move |text: String| {
                let next_found = organization_index_of(&text);
                if next_found.is_some() {
                    last_found.set(next_found);
                }
                email.set(text);
                error.set(None);
            }
        };
        let submit = {
            let email = email.clone();
            let error = error.clone();
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
                if *step.peek() == Step::Redirecting {
                    return;
                }
                let problem = sso_problem_of(&email.peek());
                let is_ready = problem.is_none();
                error.set(problem);
                if is_ready {
                    step.set(Step::Redirecting);
                }
            }
        };
        let start_over = {
            let email = email.clone();
            let step = step.clone();
            move |_: ()| {
                email.set(String::new());
                step.set(Step::Email);
            }
        };

        let shown = last_found();
        let shown_name = name_of(shown);
        let shown_provider = provider_of(shown);
        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Done => DoneStep::new()
                    .title(format!("Signed in through {shown_name}"))
                    .action("Try another address")
                    .on_action(start_over.clone())
                    .child(
                        "Your access follows your work account. When it closes, so does this one.",
                    )
                    .into_any_element(),
                _ => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(
                                AuthMark::new()
                                    .child(Building2Icon::new())
                                    .into_any_element(),
                            )
                            .title("Single sign-on")
                            .child("Your work email tells us which organization to ask."),
                    )
                    .child(control::form(
                        submit.clone(),
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                EmailField::new()
                                    .label("Work email")
                                    .value(email())
                                    .when_some(error(), |parent, error| parent.error(error))
                                    .read_only(is_redirecting)
                                    .on_value_change(change_email.clone()),
                            )
                            .child(
                                Fold::new().open(is_found).child(
                                    div().look(Look::new().pt_3()).role(Role::Status).child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .flex()
                                                    .items_center()
                                                    .gap_3()
                                                    .rounded(theme().radius_lg)
                                                    .p_3(),
                                            )
                                            .child(CompanyMark::new().seed(shown_name))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .flex_col(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .truncate()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(shown_name),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .truncate()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(format!(
                                                                "Signs in with {shown_provider}"
                                                            )),
                                                    ),
                                            )
                                            .child(SelectedMark::new().label("Organization found")),
                                    ),
                                ),
                            )
                            .child(
                                SubmitButton::new()
                                    .look(Look::new().mt_4())
                                    .label(action_label_of(found))
                                    .working_label(format!("Opening {shown_provider}"))
                                    .is_working(is_redirecting),
                            ),
                    ))
                    .when(is_redirecting, |parent| {
                        parent.child(
                            StepAction::new()
                                .is_quiet(true)
                                .on_action({
                                    let step = step.clone();
                                    move |_| step.set(Step::Email)
                                })
                                .child("Cancel"),
                        )
                    })
                    .child(PreviewNote::new().text(
                        "Domains this preview knows: fernhollow.example and tarnandash.example",
                    ))
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
