use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{GlobeIcon, PlusIcon, XIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::Organization;

#[component]
fn DomainRow(domain: String, organization: RwSignal<Organization>) -> impl IntoView {
    let shown = domain.clone();
    let label = format!("Remove {domain}");
    view! {
        <li class="bg-foreground/[0.03] flex items-center gap-2.5 rounded-lg py-1.5 pr-1.5 pl-3 transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <GlobeIcon class="text-muted-foreground size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{shown}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=label
                on_click=move |_| organization.update(|it| it.remove_domain(&domain))
            >
                <XIcon />
            </Button>
        </li>
    }
}

#[component]
pub fn Domains(organization: RwSignal<Organization>) -> impl IntoView {
    let domains = Memo::new(move |_| organization.with(|it| it.domains.clone()));
    let has_domains = move || domains.with(|domains| !domains.is_empty());
    let domain = Signal::derive(move || organization.with(|it| it.domain.clone()));
    let error = Signal::derive(move || organization.with(|it| it.domain_error.clone()));
    let has_error = Signal::derive(move || error.get().is_some());
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        organization.update(Organization::add_domain);
    };
    let closed = || {
        view! {
            <p class="text-muted-foreground text-[13px]">
                "The door is closed. Everyone needs an invitation."
            </p>
        }
    };
    view! {
        <section class=cn(&[CARD, "flex flex-col gap-4 p-5"])>
            <div>
                <h2 class="text-sm font-medium">"Open door"</h2>
                <p class="text-muted-foreground text-xs">
                    "People with an email at these domains join without an invitation."
                </p>
            </div>
            <Show when=has_domains fallback=closed>
                <ul class="flex flex-col gap-1.5">
                    <For each=move || domains.get() key=String::clone let:domain>
                        <DomainRow domain=domain organization=organization />
                    </For>
                </ul>
            </Show>
            <form novalidate=true on:submit=add class="flex items-start gap-2">
                <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                    <FieldLabel class="sr-only">"Domain"</FieldLabel>
                    <Input
                        value=domain
                        attr:placeholder="studio.example"
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                        on_value_change=move |text: String| {
                            organization.update(|it| it.change_domain(text));
                        }
                    />
                    <ErrorPresence error=error />
                </Field>
                <Button r#type="submit" variant=ButtonVariant::Outline>
                    <PlusIcon />
                    "Add domain"
                </Button>
            </form>
        </section>
    }
}
