use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{GlobeIcon, PlusIcon, XIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::Organization;

#[component]
fn DomainRow(domain: String, organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let shown = domain.clone();
    rsx! {
        li { class: "bg-foreground/[0.03] flex items-center gap-2.5 rounded-lg py-1.5 pr-1.5 pl-3 transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            GlobeIcon { class: "text-muted-foreground size-4 shrink-0" }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{shown}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Remove {shown}",
                onclick: move |_| organization.write().remove_domain(&domain),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn Domains(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let domains = organization.read().domains.clone();
    let domain = organization.read().domain.clone();
    let error = organization.read().domain_error.clone();
    let add = move |event: FormEvent| {
        event.prevent_default();
        organization.write().add_domain();
    };
    rsx! {
        section { class: cn(&[CARD, "flex flex-col gap-4 p-5"]),
            div {
                h2 { class: "text-sm font-medium", "Open door" }
                p { class: "text-muted-foreground text-xs", "People with an email at these domains join without an invitation." }
            }
            if domains.is_empty() {
                p { class: "text-muted-foreground text-[13px]", "The door is closed. Everyone needs an invitation." }
            } else {
                ul { class: "flex flex-col gap-1.5",
                    for domain in domains {
                        DomainRow { key: "{domain}", domain, organization }
                    }
                }
            }
            form { novalidate: true, onsubmit: add, class: "flex items-start gap-2",
                Field { invalid: error.is_some(), class: "min-w-0 flex-1 gap-0",
                    FieldLabel { class: "sr-only", "Domain" }
                    Input {
                        value: domain,
                        placeholder: "studio.example",
                        autocomplete: "off",
                        "spellcheck": "false",
                        on_value_change: move |text: String| organization.write().change_domain(text),
                    }
                    ErrorPresence { error }
                }
                Button { r#type: "submit", variant: ButtonVariant::Outline,
                    PlusIcon {}
                    "Add domain"
                }
            }
        }
    }
}
