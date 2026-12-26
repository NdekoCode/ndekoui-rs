pub mod choices;
pub mod data;
pub mod parts;
pub mod rules;
pub mod workspace_view;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::LeafIcon;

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

#[component]
pub fn Auth06() -> Element {
    let mut step = use_signal(|| FORM);
    let mut has_moved = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let mut workspace = use_signal(String::new);
    let mut workspace_error = use_signal(|| None::<String>);
    let mut person = use_signal(String::new);
    let mut person_error = use_signal(|| None::<String>);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);
    let mut color = use_signal(|| COLORS[0].1.to_string());
    let mut team = use_signal(|| TEAM_TYPES[0].to_string());

    use_delay(is_creating, CREATE_MS, move || {
        is_creating.set(false);
        has_moved.set(true);
        step.set(DONE);
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_creating() {
            return;
        }
        let workspace_problem = required_problem_of(&workspace.peek(), "Name your workspace");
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
    };

    let start_again = move |_| {
        workspace.set(String::new());
        person.set(String::new());
        email.set(String::new());
        color.set(COLORS[0].1.to_string());
        team.set(TEAM_TYPES[0].to_string());
        step.set(FORM);
    };

    let takes_focus = *has_moved.peek();
    let is_form = step() == FORM;

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground grid min-h-dvh w-full lg:grid-cols-[minmax(0,28rem)_minmax(0,1fr)]",
            main { class: "flex flex-col gap-10 px-5 py-6 sm:px-10",
                BrandLine { name: PRODUCT_NAME,
                    LeafIcon { class: "size-4" }
                }
                div { class: "mx-auto flex w-full max-w-sm flex-1 flex-col justify-center",
                    AnimatedSize { content_class: "relative",
                        StepSwap { step_key: step(),
                            if is_form {
                                StepTitle { title: "Name your workspace", takes_focus,
                                    "It takes shape beside the form as you type. You can change everything later."
                                }
                                form {
                                    novalidate: true,
                                    onsubmit: submit,
                                    class: "flex flex-col gap-4",
                                    TextField {
                                        label: "Workspace name",
                                        autocomplete: "organization",
                                        placeholder: "Tidewater Studio",
                                        value: workspace,
                                        error: workspace_error,
                                        read_only: is_creating(),
                                    }
                                    TextField {
                                        label: "Your name",
                                        autocomplete: "name",
                                        placeholder: "Oriane Veldt",
                                        value: person,
                                        error: person_error,
                                        read_only: is_creating(),
                                    }
                                    TextField {
                                        label: "Email",
                                        kind: "email",
                                        autocomplete: "email",
                                        placeholder: "name@company.com",
                                        value: email,
                                        error: email_error,
                                        read_only: is_creating(),
                                    }
                                    ChoiceChips {
                                        label: "What does the team do?",
                                        options: &TEAM_TYPES,
                                        value: team,
                                    }
                                    ColorChoice { label: "Workspace colour", value: color }
                                    SubmitButton {
                                        label: "Create workspace",
                                        working_label: "Creating workspace",
                                        is_working: is_creating(),
                                    }
                                }
                            } else {
                                StatusOrb { tone: StatusOrbTone::Success }
                                StepTitle { title: "{workspace.read().trim()} is ready", takes_focus: true,
                                    "We sent a confirmation link to "
                                    span { class: "text-foreground font-medium break-all", "{email.read().trim()}" }
                                    ". Open it within a day to keep the workspace."
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Lg,
                                    class: "w-full",
                                    onclick: start_again,
                                    "Create another workspace"
                                }
                            }
                        }
                    }
                }
            }
            aside {
                aria_label: "How your workspace will look",
                class: "bg-sidebar relative isolate flex flex-col items-center justify-center gap-4 overflow-hidden px-5 py-10 sm:px-10",
                Wash { shape: WashShape::Cover, color: color() }
                WorkspaceView { workspace, person, color, team }
                p { class: "text-muted-foreground text-xs", "A live look at your workspace" }
            }
        }
    }
}
