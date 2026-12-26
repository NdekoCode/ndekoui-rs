pub mod data;
pub mod parts;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon, KeyIcon, LayersIcon};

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

const TILE: &str =
    "keycap-3d text-foreground flex size-12 shrink-0 items-center justify-center rounded-xl";

const SAMPLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

fn announcement_of(step: Step) -> &'static str {
    match step {
        Step::Domain => "",
        Step::HandOff => "Opening your company sign-in",
        Step::SignedIn => "You are signed in",
        Step::NotSetUp => "Single sign-on is not set up for this company",
        Step::Refused => "Your company refused this account",
    }
}

#[component]
fn Bridge() -> impl IntoView {
    view! {
        <div aria-hidden="true" class="flex items-center justify-center gap-3">
            <span class=TILE>
                <LayersIcon class="size-5" />
            </span>
            <span class="bg-foreground/[0.08] relative h-1 w-20 overflow-hidden rounded-full">
                <span class="bg-primary absolute inset-y-0 left-0 w-1/3 animate-pulse rounded-full motion-reduce:animate-none"></span>
                <span class="bg-primary absolute inset-y-0 right-0 w-1/3 animate-pulse rounded-full [animation-delay:600ms] motion-reduce:animate-none"></span>
            </span>
            <span class=TILE>
                <KeyIcon class="size-5" />
            </span>
        </div>
    }
}

#[component]
pub fn Auth13() -> impl IntoView {
    let step = RwSignal::new(Step::Domain);
    let has_moved = RwSignal::new(false);
    let is_checking = RwSignal::new(false);
    let is_leaving = RwSignal::new(false);
    let domain = RwSignal::new(String::new());
    let domain_error = RwSignal::new(None::<String>);
    let is_remembered = RwSignal::new(true);
    let company = RwSignal::new(&COMPANIES[0]);

    use_delay(is_checking, CHECK_MS, move || {
        is_checking.set(false);
        has_moved.set(true);
        let found = domain.with_untracked(|domain| company_of(&domain_of(domain)));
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
    });

    use_delay(is_leaving, HANDOFF_MS, move || {
        is_leaving.set(false);
        let is_refused = company.get_untracked().outcome == Outcome::Refused;
        if is_refused {
            step.set(Step::Refused);
            return;
        }
        step.set(Step::SignedIn);
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_checking.get_untracked() {
            return;
        }
        let problem = domain.with_untracked(|domain| domain_problem_of(domain));
        let has_problem = problem.is_some();
        domain_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_checking.set(true);
    };

    let pick = move |company: &'static Company| {
        domain.set(company.domain.to_string());
        domain_error.set(None);
    };

    let back = move |_: ev::MouseEvent| {
        is_leaving.set(false);
        if !is_remembered.get_untracked() {
            domain.set(String::new());
        }
        step.set(Step::Domain);
    };

    let try_again = move |_: ev::MouseEvent| {
        step.set(Step::HandOff);
        is_leaving.set(true);
    };

    let domain_step = move || {
        let takes_focus = has_moved.get_untracked();
        let mark = || {
            view! {
                <span class=TILE>
                    <KeyIcon class="size-5" />
                </span>
            }
        };
        view! {
            <AuthHead mark=mark title="Sign in with your company">
                "We send you to the sign-in page your company already uses."
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <TextField
                    label="Work email or company domain"
                    autocomplete="email"
                    placeholder="company.com"
                    value=domain
                    error=domain_error
                    read_only=is_checking
                    takes_focus=takes_focus
                />
                <label class="flex w-fit cursor-pointer items-center gap-2 text-[13px]">
                    <Checkbox
                        checked=is_remembered
                        on_checked_change=move |next: bool| is_remembered.set(next)
                    />
                    "Remember my company"
                </label>
                <SubmitButton
                    label="Continue"
                    working_label="Finding your company"
                    is_working=is_checking
                />
            </form>
        }
    };

    let handoff_step = move || {
        let name = company.get_untracked().name;
        view! {
            <AuthHead
                mark=|| view! { <Bridge /> }
                title=format!("Taking you to {IDENTITY_NAME}")
            >
                {format!("{name} checks who you are there, then sends you back.")}
            </AuthHead>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=back
            >
                "Cancel"
            </Button>
        }
    };

    let signed_in_step = move || {
        let name = company.get_untracked().name;
        view! {
            <AuthHead
                mark=|| view! { <StatusOrb tone=StatusOrbTone::Success /> }
                title=format!("Welcome to {name}")
            >
                {format!(
                    "{IDENTITY_NAME} confirmed your account. You stay signed in until your company ends the session.",
                )}
            </AuthHead>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=back
            >
                "Sign out"
            </Button>
        }
    };

    let not_set_up_step = move || {
        let name = company.get_untracked().name;
        view! {
            <AuthHead
                mark=|| view! { <StatusOrb tone=StatusOrbTone::Info /> }
                title=format!("{name} is not connected yet")
            >
                {format!(
                    "Ask the person who runs {PRODUCT_NAME} at your company to turn on single sign-on. They find it under Security in the settings.",
                )}
            </AuthHead>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=back
            >
                <ArrowLeftIcon />
                "Try another domain"
            </Button>
        }
    };

    let refused_step = move || {
        let name = company.get_untracked().name;
        view! {
            <AuthHead
                mark=|| view! { <StatusOrb tone=StatusOrbTone::Error /> }
                title=format!("{name} said no")
            >
                {format!(
                    "Your account exists, but it has no access to {PRODUCT_NAME}. Your IT team can add you to the right group.",
                )}
            </AuthHead>
            <div class="flex flex-col gap-2">
                <Button size=ButtonSize::Lg class="w-full" on_click=try_again>
                    "Try again"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=back
                >
                    <ArrowLeftIcon />
                    "Use another domain"
                </Button>
            </div>
        }
    };

    let shown_step = move || match step.get() {
        Step::Domain => domain_step().into_any(),
        Step::HandOff => handoff_step().into_any(),
        Step::SignedIn => signed_in_step().into_any(),
        Step::NotSetUp => not_set_up_step().into_any(),
        Step::Refused => refused_step().into_any(),
    };
    let step_key = Signal::derive(move || step.get().key());
    let announcement = Signal::derive(move || announcement_of(step.get()).to_string());

    let is_sample_locked = move || {
        let is_elsewhere = step.get() != Step::Domain;
        is_elsewhere || is_checking.get()
    };
    let samples = COMPANIES.iter().map(|sample| {
        view! {
            <button
                type="button"
                disabled=is_sample_locked
                on:click=move |_| pick(sample)
                class=SAMPLE
            >
                <CompanyMark seed=sample.name size=CompanyMarkSize::Md />
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-[13px] font-medium">{sample.domain}</span>
                    <span class="text-muted-foreground block text-xs">{sample.line}</span>
                </span>
                <ArrowRightIcon class="text-muted-foreground size-4" />
            </button>
        }
    });

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col px-4 py-6 sm:px-8"
        >
            <LiveRegion message=announcement />
            <BrandLine name=PRODUCT_NAME>
                <LayersIcon class="size-4" />
            </BrandLine>
            <main class="flex flex-1 flex-col items-center justify-center gap-6 py-10">
                <AuthCard>
                    <StepSwap step_key=step_key>{shown_step}</StepSwap>
                </AuthCard>
                <section class="w-full max-w-[25rem]">
                    <h2 class="text-muted-foreground px-2.5 pb-1.5 text-xs">
                        "Domains to try in this preview"
                    </h2>
                    {samples.collect_view()}
                </section>
            </main>
        </div>
    }
}
