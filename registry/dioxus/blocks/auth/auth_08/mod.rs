pub mod choices;
pub mod data;
pub mod parts;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowLeftIcon, BookOpenIcon, Building2Icon, LightbulbIcon, PencilIcon,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::choices::ChoiceChips;
use self::data::{CREATE_MS, PRODUCT_NAME, ROLES, Role, role_of};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::rules::{email_problem_of, required_problem_of};

const ROLE_CARD: &str = "bg-card hairline-ring ring-border hover:ring-foreground/20 has-data-checked:bg-primary/[0.05] has-data-checked:ring-primary/50 has-focus-visible:ring-ring/25 group flex cursor-pointer items-start gap-4 rounded-xl p-4 transition-[background-color,box-shadow,scale] duration-150 has-focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100 sm:flex-col sm:gap-6 sm:p-5";

const ROLE_MARK: &str = "keycap-3d text-muted-foreground group-has-data-checked:text-primary-ink flex size-10 shrink-0 items-center justify-center rounded-lg transition-colors duration-150";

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

fn width_of(step: Step) -> &'static str {
    match step {
        Step::Choose => "w-full max-w-3xl",
        _ => "w-full max-w-sm",
    }
}

fn icon_of(role_id: &str) -> Element {
    match role_id {
        "teach" => rsx! {
            PencilIcon { class: "size-4.5" }
        },
        "learn" => rsx! {
            BookOpenIcon { class: "size-4.5" }
        },
        _ => rsx! {
            Building2Icon { class: "size-4.5" }
        },
    }
}

#[component]
fn RoleCards(value: Signal<String>) -> Element {
    let mut chosen = value;
    rsx! {
        RadioGroup {
            aria_label: "What brings you here?",
            value: chosen(),
            on_value_change: move |next: String| chosen.set(next),
            class: "grid gap-3 sm:grid-cols-3",
            for role in ROLES.iter() {
                label { key: "{role.id}", class: ROLE_CARD,
                    span { class: "flex w-full items-start justify-between gap-3 max-sm:contents",
                        span { "aria-hidden": "true", class: ROLE_MARK, {icon_of(role.id)} }
                        RadioGroupItem { value: role.id, class: "mt-0.5 max-sm:order-last" }
                    }
                    span { class: "flex min-w-0 flex-1 flex-col gap-1",
                        span { class: "text-sm font-medium", "{role.label}" }
                        span { class: "text-muted-foreground text-[13px] text-pretty", "{role.line}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ChosenRole(role: &'static Role, is_locked: bool, on_change: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-2.5",
            span { "aria-hidden": "true", class: "keycap-3d text-primary-ink flex size-8 shrink-0 items-center justify-center rounded-md",
                {icon_of(role.id)}
            }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{role.label}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                disabled: is_locked,
                onclick: move |_| on_change.call(()),
                "Change role"
            }
        }
    }
}

#[component]
pub fn Auth08() -> Element {
    let mut step = use_signal(|| Step::Choose);
    let mut has_moved = use_signal(|| false);
    let mut is_creating = use_signal(|| false);
    let role_id = use_signal(|| ROLES[0].id.to_string());
    let mut choice = use_signal(String::new);
    let mut detail = use_signal(String::new);
    let mut detail_error = use_signal(|| None::<String>);
    let name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);

    let role = role_of(&role_id.read()).unwrap_or(&ROLES[0]);

    use_delay(is_creating, CREATE_MS, move || {
        is_creating.set(false);
        step.set(Step::Done);
    });

    let open_form = move |_| {
        has_moved.set(true);
        detail.set(String::new());
        detail_error.set(None);
        choice.set(role.choices[0].to_string());
        step.set(Step::Form);
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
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
    };

    let current = step();
    let takes_focus = *has_moved.peek();

    let shown_step = match current {
        Step::Choose => rsx! {
            StepTitle {
                title: "What brings you to {PRODUCT_NAME}?",
                takes_focus,
                class: "sm:items-center sm:text-center",
                "Pick one. The next screen asks only what that role needs."
            }
            RoleCards { value: role_id }
            Button { size: ButtonSize::Lg, class: "w-full sm:mx-auto sm:w-56", onclick: open_form, "Continue" }
        },
        Step::Form => rsx! {
            ChosenRole {
                role,
                is_locked: is_creating(),
                on_change: move |_| step.set(Step::Choose),
            }
            StepTitle { title: role.form_title, takes_focus: true, "It takes about a minute." }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                TextField {
                    label: "Your name",
                    autocomplete: "name",
                    placeholder: "Oriane Veldt",
                    value: name,
                    error: name_error,
                    read_only: is_creating(),
                }
                TextField {
                    label: "Email",
                    kind: "email",
                    autocomplete: "email",
                    placeholder: "name@school.example",
                    value: email,
                    error: email_error,
                    read_only: is_creating(),
                }
                TextField {
                    label: role.detail_label,
                    placeholder: role.detail_placeholder,
                    value: detail,
                    error: detail_error,
                    read_only: is_creating(),
                }
                ChoiceChips { label: role.choice_label, options: role.choices, value: choice }
                SubmitButton {
                    label: role.submit_label,
                    working_label: "One moment",
                    is_working: is_creating(),
                }
            }
        },
        Step::Done => rsx! {
            StatusOrb { tone: StatusOrbTone::Success }
            StepTitle { title: "Welcome, {name.read().trim()}", takes_focus: true, "{role.done_line}" }
            dl { class: "bg-foreground/[0.035] grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-2 rounded-lg p-4 text-[13px]",
                dt { class: "text-muted-foreground", "{role.detail_label}" }
                dd { class: "truncate text-right font-medium", "{detail.read().trim()}" }
                dt { class: "text-muted-foreground", "Email" }
                dd { class: "truncate text-right font-medium", "{email.read().trim()}" }
                dt { class: "text-muted-foreground", "Answer" }
                dd { class: "truncate text-right font-medium", "{choice}" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| step.set(Step::Choose),
                ArrowLeftIcon {}
                "Start with another role"
            }
        },
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col px-4 py-5 sm:px-8",
            header {
                BrandLine { name: PRODUCT_NAME,
                    LightbulbIcon { class: "size-4" }
                }
            }
            main { class: "flex flex-1 flex-col items-center justify-center py-10",
                div { class: width_of(current),
                    AnimatedSize { content_class: "relative",
                        StepSwap { step_key: key_of(current), {shown_step} }
                    }
                }
            }
        }
    }
}
