use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GlobeIcon, Trash2Icon};

use crate::components::ui::auth_card::SwapLabel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::empty_state::EmptyState;

use super::console::Console;
use super::data::{Ask, Domain, VERIFY_HOST, WORK_MS, domain_problem_of, record_of};
use super::panel::{Panel, PanelRow, RowMark, RowPanel};
use super::parts::{TextField, focus_problem, use_delay};

fn domain_line_of(domain: &Domain) -> &'static str {
    if domain.is_verified {
        return "People with this address can use single sign-on.";
    }
    if domain.checks == 0 {
        return "Add the record below where you manage the domain, then check it.";
    }
    "The last check did not find the record. It can take a few minutes to appear."
}

fn check_label_of(is_checking: bool) -> &'static str {
    if is_checking {
        return "Checking";
    }
    "Check the record"
}

#[component]
fn AddDomainForm(console: Console) -> Element {
    let mut name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let add = move |event: FormEvent| {
        event.prevent_default();
        let problem = domain_problem_of(&console.domains.peek(), &name.peek());
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        console.add_domain(&name.peek());
        name.set(String::new());
    };
    rsx! {
        Panel {
            form { novalidate: true, onsubmit: add, class: "flex flex-wrap items-start gap-3",
                div { class: "min-w-0 flex-1 basis-56",
                    TextField {
                        label: "Add a domain",
                        placeholder: "company.example",
                        value: name,
                        error,
                    }
                }
                div { class: "sm:pt-6.5",
                    Button { r#type: "submit", "Add domain" }
                }
            }
        }
    }
}

#[component]
fn DomainRow(console: Console, domain: Domain) -> Element {
    let id = domain.id;
    let record = record_of(id);
    let mut is_checking = use_signal(|| false);
    use_delay(is_checking, WORK_MS, move || {
        is_checking.set(false);
        console.check_domain(id);
    });
    rsx! {
        PanelRow {
            lead: rsx! {
                RowMark {
                    GlobeIcon { class: "size-4" }
                }
            },
            title: domain.name.clone(),
            line: domain_line_of(&domain),
            badge: rsx! {
                if domain.is_verified {
                    Badge { variant: BadgeVariant::Success, "Verified" }
                } else {
                    Badge { variant: BadgeVariant::Secondary, "Waiting" }
                }
            },
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: "Remove {domain.name}",
                onclick: move |_| console.ask_about(Ask::RemoveDomain(id)),
                Trash2Icon {}
            }
            if !domain.is_verified {
                div { class: "bg-foreground/[0.035] flex w-full flex-wrap items-center gap-x-6 gap-y-3 rounded-lg p-3 text-xs",
                    div { class: "min-w-0",
                        p { class: "text-muted-foreground", "TXT record name" }
                        p { class: "font-medium break-all", "{VERIFY_HOST}" }
                    }
                    div { class: "min-w-0 flex-1 basis-44",
                        p { class: "text-muted-foreground", "Value" }
                        div { class: "flex items-center gap-1",
                            p { class: "min-w-0 font-medium break-all", "{record}" }
                            CopyButton { text: record.clone(), label: "Copy the value" }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        disabled: is_checking(),
                        focusable_when_disabled: true,
                        onclick: move |_| is_checking.set(true),
                        SwapLabel { text: check_label_of(is_checking()) }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DomainsPage(console: Console) -> Element {
    let domains = console.domains.cloned();
    rsx! {
        AddDomainForm { console }
        if domains.is_empty() {
            EmptyState {
                title: "No domains yet",
                description: "Add the domain in your work email to use single sign-on.",
                icon: rsx! {
                    GlobeIcon {}
                },
            }
        } else {
            RowPanel { label: "Domains",
                for domain in domains {
                    DomainRow { key: "{domain.id}", console, domain }
                }
            }
        }
    }
}
