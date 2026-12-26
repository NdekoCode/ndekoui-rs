pub mod choices;
pub mod data;
pub mod parts;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

fn icon_of(role_id: &str) -> AnyView {
    match role_id {
        "teach" => view! { <PencilIcon class="size-4.5" /> }.into_any(),
        "learn" => view! { <BookOpenIcon class="size-4.5" /> }.into_any(),
        _ => view! { <Building2Icon class="size-4.5" /> }.into_any(),
    }
}

fn role_card(role: &'static Role) -> impl IntoView {
    view! {
        <label class=ROLE_CARD>
            <span class="flex w-full items-start justify-between gap-3 max-sm:contents">
                <span aria-hidden="true" class=ROLE_MARK>
                    {icon_of(role.id)}
                </span>
                <RadioGroupItem value=role.id class="mt-0.5 max-sm:order-last" />
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-1">
                <span class="text-sm font-medium">{role.label}</span>
                <span class="text-muted-foreground text-[13px] text-pretty">{role.line}</span>
            </span>
        </label>
    }
}

#[component]
fn RoleCards(value: RwSignal<String>) -> impl IntoView {
    view! {
        <RadioGroup
            attr:aria-label="What brings you here?"
            value=value
            on_value_change=move |next: String| value.set(next)
            class="grid gap-3 sm:grid-cols-3"
        >
            {ROLES.iter().map(role_card).collect_view()}
        </RadioGroup>
    }
}

#[component]
fn ChosenRole(
    role: &'static Role,
    is_locked: RwSignal<bool>,
    #[prop(into)] on_change: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-2.5">
            <span
                aria-hidden="true"
                class="keycap-3d text-primary-ink flex size-8 shrink-0 items-center justify-center rounded-md"
            >
                {icon_of(role.id)}
            </span>
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{role.label}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=is_locked
                on_click=move |_: ev::MouseEvent| on_change.run(())
            >
                "Change role"
            </Button>
        </div>
    }
}

#[component]
pub fn Auth08() -> impl IntoView {
    let step = RwSignal::new(Step::Choose);
    let has_moved = RwSignal::new(false);
    let is_creating = RwSignal::new(false);
    let role_id = RwSignal::new(ROLES[0].id.to_string());
    let choice = RwSignal::new(String::new());
    let detail = RwSignal::new(String::new());
    let detail_error = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);

    let chosen_role = move || {
        let role = role_id.with_untracked(|id| role_of(id));
        role.unwrap_or(&ROLES[0])
    };

    use_delay(is_creating, CREATE_MS, move || {
        is_creating.set(false);
        step.set(Step::Done);
    });

    let open_form = move |_: ev::MouseEvent| {
        let role = chosen_role();
        has_moved.set(true);
        detail.set(String::new());
        detail_error.set(None);
        choice.set(role.choices[0].to_string());
        step.set(Step::Form);
    };

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_creating.get_untracked() {
            return;
        }
        let role = chosen_role();
        let name_problem = name.with_untracked(|text| required_problem_of(text, "Enter your name"));
        let email_problem = email.with_untracked(|text| email_problem_of(text));
        let detail_problem =
            detail.with_untracked(|text| required_problem_of(text, role.detail_problem));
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

    let choose_step = move || {
        let takes_focus = has_moved.get_untracked();
        view! {
            <StepTitle
                title=format!("What brings you to {PRODUCT_NAME}?")
                takes_focus=takes_focus
                class="sm:items-center sm:text-center"
            >
                "Pick one. The next screen asks only what that role needs."
            </StepTitle>
            <RoleCards value=role_id />
            <Button size=ButtonSize::Lg class="w-full sm:mx-auto sm:w-56" on_click=open_form>
                "Continue"
            </Button>
        }
    };

    let form_step = move || {
        let role = chosen_role();
        view! {
            <ChosenRole
                role=role
                is_locked=is_creating
                on_change=move |_: ()| step.set(Step::Choose)
            />
            <StepTitle title=role.form_title takes_focus=true>
                "It takes about a minute."
            </StepTitle>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <TextField
                    label="Your name"
                    autocomplete="name"
                    placeholder="Oriane Veldt"
                    value=name
                    error=name_error
                    read_only=is_creating
                />
                <TextField
                    label="Email"
                    kind="email"
                    autocomplete="email"
                    placeholder="name@school.example"
                    value=email
                    error=email_error
                    read_only=is_creating
                />
                <TextField
                    label=role.detail_label
                    placeholder=role.detail_placeholder
                    value=detail
                    error=detail_error
                    read_only=is_creating
                />
                <ChoiceChips label=role.choice_label options=role.choices value=choice />
                <SubmitButton
                    label=role.submit_label
                    working_label="One moment"
                    is_working=is_creating
                />
            </form>
        }
    };

    let done_step = move || {
        let role = chosen_role();
        let person = name.with_untracked(|name| name.trim().to_string());
        let shown_detail = detail.with_untracked(|detail| detail.trim().to_string());
        let shown_email = email.with_untracked(|email| email.trim().to_string());
        view! {
            <StatusOrb tone=StatusOrbTone::Success />
            <StepTitle title=format!("Welcome, {person}") takes_focus=true>
                {role.done_line}
            </StepTitle>
            <dl class="bg-foreground/[0.035] grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-2 rounded-lg p-4 text-[13px]">
                <dt class="text-muted-foreground">{role.detail_label}</dt>
                <dd class="truncate text-right font-medium">{shown_detail}</dd>
                <dt class="text-muted-foreground">"Email"</dt>
                <dd class="truncate text-right font-medium">{shown_email}</dd>
                <dt class="text-muted-foreground">"Answer"</dt>
                <dd class="truncate text-right font-medium">{choice.get_untracked()}</dd>
            </dl>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| step.set(Step::Choose)
            >
                <ArrowLeftIcon />
                "Start with another role"
            </Button>
        }
    };

    let step_key = Signal::derive(move || key_of(step.get()));
    let shown_step = move || match step.get() {
        Step::Choose => choose_step().into_any(),
        Step::Form => form_step().into_any(),
        Step::Done => done_step().into_any(),
    };

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col px-4 py-5 sm:px-8"
        >
            <header>
                <BrandLine name=PRODUCT_NAME>
                    <LightbulbIcon class="size-4" />
                </BrandLine>
            </header>
            <main class="flex flex-1 flex-col items-center justify-center py-10">
                <div class=move || width_of(step.get())>
                    <AnimatedSize content_class="relative">
                        <StepSwap step_key=step_key>{shown_step}</StepSwap>
                    </AnimatedSize>
                </div>
            </main>
        </div>
    }
}
