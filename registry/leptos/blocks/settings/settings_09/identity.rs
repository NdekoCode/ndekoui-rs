use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::Organization;

#[component]
pub fn IdentityForm(organization: RwSignal<Organization>) -> impl IntoView {
    let name = Signal::derive(move || organization.with(|it| it.draft.name.clone()));
    let address = Signal::derive(move || organization.with(|it| it.draft.address.clone()));
    let owner = move || organization.with(|it| it.owner.clone());
    let name_error = Signal::derive(move || organization.with(|it| it.name_error.clone()));
    let has_name_error = Signal::derive(move || name_error.get().is_some());
    let address_error = Signal::derive(move || organization.with(|it| it.address_error.clone()));
    let has_address_error = Signal::derive(move || address_error.get().is_some());
    let is_unchanged = Signal::derive(move || !organization.with(Organization::is_changed));
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_saved = organization.try_update(Organization::save);
        if is_saved == Some(true) {
            toast::success("Organization saved", ToastOptions::new());
        }
    };
    view! {
        <form novalidate=true on:submit=save class=cn(&[CARD, "flex flex-col gap-5 p-5"])>
            <div class="flex items-center gap-3">
                <CompanyMark seed="Harbor Weavers" size=CompanyMarkSize::Lg />
                <div class="min-w-0">
                    <h2 class="text-sm font-medium">"Identity"</h2>
                    <p class="text-muted-foreground truncate text-xs">"Owned by " {owner}</p>
                </div>
            </div>
            <div class="grid gap-4 @lg:grid-cols-2">
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Name"</FieldLabel>
                    <Input
                        value=name
                        attr:autocomplete="organization"
                        on_value_change=move |text: String| {
                            organization.update(|it| it.change_name(text));
                        }
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field invalid=has_address_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Address"</FieldLabel>
                    <Input
                        value=address
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                        on_value_change=move |text: String| {
                            organization.update(|it| it.change_address(text));
                        }
                    />
                    <ErrorPresence error=address_error />
                    <p class="text-muted-foreground mt-1.5 truncate text-xs">
                        "loom.example/" {move || address.get()}
                    </p>
                </Field>
            </div>
            <div class="flex justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    disabled=is_unchanged
                    on_click=move |_| organization.update(Organization::discard)
                >
                    "Discard"
                </Button>
                <Button r#type="submit" disabled=is_unchanged>
                    "Save changes"
                </Button>
            </div>
        </form>
    }
}
