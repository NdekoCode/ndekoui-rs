use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftRightIcon, BoxIcon, CheckIcon, ChevronsUpDownIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::switch::Switch;

const WORK_MS: u64 = 1000;

const APP: &str = "Tidewater Reports";

const ACCOUNTS: [&str; 2] = ["mireille@fernhollow.example", "mireille@postbox.example"];

const ACCOUNT_TRIGGER: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] flex w-full items-center gap-3 rounded-lg px-3 py-2 text-start transition-colors duration-150";

const SCOPE_ROW: &str = "flex items-start gap-3 px-3 py-3";

struct Scope {
    title: &'static str,
    detail: &'static str,
    is_required: bool,
}

const SCOPES: [Scope; 4] = [
    Scope {
        title: "Read your name and email",
        detail: "To show who made a report",
        is_required: true,
    },
    Scope {
        title: "Read your projects",
        detail: "Titles, dates and the people in them",
        is_required: true,
    },
    Scope {
        title: "Read your files",
        detail: "Only in the projects above",
        is_required: false,
    },
    Scope {
        title: "Post comments as you",
        detail: "A small label shows they come from the app",
        is_required: false,
    },
];

const FIRST_CHOICES: [bool; 4] = [true, true, true, false];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Consent,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Consent => "consent",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn granted_line_of(choices: [bool; 4]) -> String {
    let count = choices.iter().filter(|is_on| **is_on).count();
    format!(
        "{APP} has {count} of the {} permissions it asked for.",
        SCOPES.len()
    )
}

#[component]
fn ScopeRow(index: usize, choices: RwSignal<[bool; 4]>) -> impl IntoView {
    let switch_id = use_id();
    let scope = &SCOPES[index];
    let is_required = scope.is_required;
    let is_on = Signal::derive(move || choices.get()[index]);
    let change = move |next: bool| choices.update(|choices| choices[index] = next);
    let title = match is_required {
        true => view! { <span class="text-[13px] font-medium">{scope.title}</span> }.into_any(),
        false => view! {
            <Label attr:r#for=switch_id.clone() class="text-[13px] font-medium">
                {scope.title}
            </Label>
        }
        .into_any(),
    };
    let control = match is_required {
        true => view! {
            <span class="text-muted-foreground flex shrink-0 items-center gap-1 pt-0.5 text-xs">
                <CheckIcon class="size-3.5" />
                "Needed"
            </span>
        }
        .into_any(),
        false => {
            view! { <Switch id=switch_id checked=is_on on_checked_change=change /> }.into_any()
        }
    };
    view! {
        <li class=SCOPE_ROW>
            <div class="flex min-w-0 flex-1 flex-col">
                {title}
                <span class="text-muted-foreground text-xs text-pretty">{scope.detail}</span>
            </div>
            {control}
        </li>
    }
}

#[component]
fn AccountMenu(account: RwSignal<String>) -> impl IntoView {
    let options = move || {
        let options = ACCOUNTS.into_iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option close_on_click=true>
                    <span class="truncate">{option}</span>
                </DropdownMenuRadioItem>
            }
        });
        options.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=cn(&[ACCOUNT_TRIGGER, FOCUS_RING])>
                <Avatar seed=account class="size-7" />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="text-muted-foreground text-xs">"Sharing from"</span>
                    <span class="truncate text-[13px] font-medium">{move || account.get()}</span>
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-(--anchor-width)">
                <DropdownMenuRadioGroup
                    value=account
                    on_value_change=move |next: String| account.set(next)
                >
                    {options}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn AuthKit18() -> impl IntoView {
    let step = RwSignal::new(Step::Consent);
    let is_working = RwSignal::new(false);
    let account = RwSignal::new(ACCOUNTS[0].to_string());
    let choices = RwSignal::new(FIRST_CHOICES);
    let finish = move || {
        is_working.set(false);
        step.set(Step::Allowed);
    };
    use_after(move || is_working.get(), WORK_MS, finish);

    let allow = move |event: ev::SubmitEvent| {
        event.prevent_default();
        is_working.set(true);
    };
    let refuse = move |_: ()| step.set(Step::Refused);
    let start_over = move |_: ()| {
        choices.set(FIRST_CHOICES);
        step.set(Step::Consent);
    };

    let consent_step = move || {
        let mark = || {
            view! {
                <span aria-hidden="true" class="flex items-center gap-3">
                    <CompanyMark seed=APP size=CompanyMarkSize::Lg />
                    <ArrowLeftRightIcon class="text-muted-foreground size-4" />
                    <AuthMark>
                        <BoxIcon />
                    </AuthMark>
                </span>
            }
        };
        let scopes =
            (0..SCOPES.len()).map(|index| view! { <ScopeRow index=index choices=choices /> });
        view! {
            <AuthHead mark=mark title=format!("{APP} wants to use your Halden account")>
                "Made by Tidewater, outside Halden."
            </AuthHead>
            <AccountMenu account=account />
            <ul
                aria-label="Permissions"
                class="hairline-ring ring-border divide-border divide-y rounded-lg"
            >
                {scopes.collect_view()}
            </ul>
            <form on:submit=allow class="flex flex-col gap-2">
                <SubmitButton
                    label="Allow access"
                    working_label="Connecting"
                    is_working=is_working
                />
                <StepAction is_quiet=true disabled=is_working on_action=refuse>
                    "Refuse"
                </StepAction>
            </form>
            <p class="text-muted-foreground text-center text-xs text-pretty">
                "It never sees your password. You can take access back in Settings, Connected apps."
            </p>
        }
        .into_any()
    };
    let allowed_step = move || {
        view! {
            <DoneStep
                title="Access allowed"
                action="Take the access back"
                on_action=start_over
            >
                {move || granted_line_of(choices.get())}
            </DoneStep>
        }
        .into_any()
    };
    let refused_step = move || {
        view! {
            <div role="status">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Neutral /> }
                    title="Nothing was shared"
                >
                    {APP}
                    " was told that you refused."
                </AuthHead>
            </div>
            <StepAction on_action=start_over>"Look at the request again"</StepAction>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Consent => consent_step(),
        Step::Allowed => allowed_step(),
        Step::Refused => refused_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
