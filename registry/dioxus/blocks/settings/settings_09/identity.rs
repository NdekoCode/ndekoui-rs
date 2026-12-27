use dioxus::prelude::*;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::Organization;

#[component]
pub fn IdentityForm(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let draft = organization.read().draft.clone();
    let name_error = organization.read().name_error.clone();
    let address_error = organization.read().address_error.clone();
    let is_changed = organization.read().is_changed();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let is_saved = organization.write().save();
        if is_saved {
            toast::success("Organization saved", ToastOptions::new());
        }
    };
    rsx! {
        form { novalidate: true, onsubmit: save, class: "{CARD} flex flex-col gap-5 p-5",
            div { class: "flex items-center gap-3",
                CompanyMark { seed: "Harbor Weavers", size: CompanyMarkSize::Lg }
                div { class: "min-w-0",
                    h2 { class: "text-sm font-medium", "Identity" }
                    p { class: "text-muted-foreground truncate text-xs", "Owned by {organization.read().owner}" }
                }
            }
            div { class: "grid gap-4 @lg:grid-cols-2",
                Field { invalid: name_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Name" }
                    Input {
                        value: draft.name,
                        autocomplete: "organization",
                        on_value_change: move |text: String| organization.write().change_name(text),
                    }
                    ErrorPresence { error: name_error }
                }
                Field { invalid: address_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Address" }
                    Input {
                        value: draft.address.clone(),
                        autocomplete: "off",
                        "spellcheck": "false",
                        on_value_change: move |text: String| organization.write().change_address(text),
                    }
                    ErrorPresence { error: address_error }
                    p { class: "text-muted-foreground mt-1.5 truncate text-xs", "loom.example/{draft.address}" }
                }
            }
            div { class: "flex justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    disabled: !is_changed,
                    onclick: move |_| organization.write().discard(),
                    "Discard"
                }
                Button { r#type: "submit", disabled: !is_changed, "Save changes" }
            }
        }
    }
}
