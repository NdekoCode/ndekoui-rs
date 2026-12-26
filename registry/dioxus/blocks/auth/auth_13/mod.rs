pub mod data;
pub mod parts;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon, KeyIcon, LayersIcon};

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
fn Bridge() -> Element {
    rsx! {
        div { "aria-hidden": "true", class: "flex items-center justify-center gap-3",
            span { class: TILE,
                LayersIcon { class: "size-5" }
            }
            span { class: "bg-foreground/[0.08] relative h-1 w-20 overflow-hidden rounded-full",
                span { class: "bg-primary absolute inset-y-0 left-0 w-1/3 animate-pulse rounded-full motion-reduce:animate-none" }
                span { class: "bg-primary absolute inset-y-0 right-0 w-1/3 animate-pulse rounded-full [animation-delay:600ms] motion-reduce:animate-none" }
            }
            span { class: TILE,
                KeyIcon { class: "size-5" }
            }
        }
    }
}

#[component]
pub fn Auth13() -> Element {
    let mut step = use_signal(|| Step::Domain);
    let mut has_moved = use_signal(|| false);
    let mut is_checking = use_signal(|| false);
    let mut is_leaving = use_signal(|| false);
    let mut domain = use_signal(String::new);
    let mut domain_error = use_signal(|| None::<String>);
    let mut is_remembered = use_signal(|| true);
    let mut company = use_signal(|| &COMPANIES[0]);

    use_delay(is_checking, CHECK_MS, move || {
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
    });

    use_delay(is_leaving, HANDOFF_MS, move || {
        is_leaving.set(false);
        let is_refused = company.peek().outcome == Outcome::Refused;
        if is_refused {
            step.set(Step::Refused);
            return;
        }
        step.set(Step::SignedIn);
    });

    let submit = move |event: FormEvent| {
        event.prevent_default();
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
    };

    let mut pick = move |company: &'static Company| {
        domain.set(company.domain.to_string());
        domain_error.set(None);
    };

    let mut back = move || {
        is_leaving.set(false);
        if !is_remembered() {
            domain.set(String::new());
        }
        step.set(Step::Domain);
    };

    let current = step();
    let chosen = company();
    let takes_focus = *has_moved.peek();

    let shown_step = match current {
        Step::Domain => rsx! {
            AuthHead {
                mark: rsx! {
                    span { class: TILE,
                        KeyIcon { class: "size-5" }
                    }
                },
                title: "Sign in with your company",
                "We send you to the sign-in page your company already uses."
            }
            form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-4",
                TextField {
                    label: "Work email or company domain",
                    autocomplete: "email",
                    placeholder: "company.com",
                    value: domain,
                    error: domain_error,
                    read_only: is_checking(),
                    takes_focus,
                }
                label { class: "flex w-fit cursor-pointer items-center gap-2 text-[13px]",
                    Checkbox {
                        checked: is_remembered(),
                        on_checked_change: move |next: bool| is_remembered.set(next),
                    }
                    "Remember my company"
                }
                SubmitButton {
                    label: "Continue",
                    working_label: "Finding your company",
                    is_working: is_checking(),
                }
            }
        },
        Step::HandOff => rsx! {
            AuthHead {
                mark: rsx! {
                    Bridge {}
                },
                title: "Taking you to {IDENTITY_NAME}",
                "{chosen.name} checks who you are there, then sends you back."
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| back(),
                "Cancel"
            }
        },
        Step::SignedIn => rsx! {
            AuthHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Success }
                },
                title: "Welcome to {chosen.name}",
                "{IDENTITY_NAME} confirmed your account. You stay signed in until your company ends the session."
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| back(),
                "Sign out"
            }
        },
        Step::NotSetUp => rsx! {
            AuthHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Info }
                },
                title: "{chosen.name} is not connected yet",
                "Ask the person who runs {PRODUCT_NAME} at your company to turn on single sign-on. They find it under Security in the settings."
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| back(),
                ArrowLeftIcon {}
                "Try another domain"
            }
        },
        Step::Refused => rsx! {
            AuthHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Error }
                },
                title: "{chosen.name} said no",
                "Your account exists, but it has no access to {PRODUCT_NAME}. Your IT team can add you to the right group."
            }
            div { class: "flex flex-col gap-2",
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| {
                        step.set(Step::HandOff);
                        is_leaving.set(true);
                    },
                    "Try again"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| back(),
                    ArrowLeftIcon {}
                    "Use another domain"
                }
            }
        },
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col px-4 py-6 sm:px-8",
            LiveRegion { message: announcement_of(current) }
            BrandLine { name: PRODUCT_NAME,
                LayersIcon { class: "size-4" }
            }
            main { class: "flex flex-1 flex-col items-center justify-center gap-6 py-10",
                AuthCard {
                    StepSwap { step_key: current.key(), {shown_step} }
                }
                section { class: "w-full max-w-[25rem]",
                    h2 { class: "text-muted-foreground px-2.5 pb-1.5 text-xs", "Domains to try in this preview" }
                    for sample in COMPANIES.iter() {
                        button {
                            key: "{sample.domain}",
                            r#type: "button",
                            disabled: current != Step::Domain || is_checking(),
                            onclick: move |_| pick(sample),
                            class: SAMPLE,
                            CompanyMark { seed: sample.name, size: CompanyMarkSize::Md }
                            span { class: "min-w-0 flex-1",
                                span { class: "block truncate text-[13px] font-medium", "{sample.domain}" }
                                span { class: "text-muted-foreground block text-xs", "{sample.line}" }
                            }
                            ArrowRightIcon { class: "text-muted-foreground size-4" }
                        }
                    }
                }
            }
        }
    }
}
