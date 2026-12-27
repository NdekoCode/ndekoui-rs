use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{GlobeIcon, Trash2Icon};

use crate::components::ui::auth_card::SwapLabel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::empty_state::EmptyState;

use super::console::Console;
use super::data::{Ask, Domain, VERIFY_HOST, WORK_MS, domain_of, domain_problem_of, record_of};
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

fn state_badge(is_verified: bool) -> AnyView {
    if is_verified {
        return view! { <Badge variant=BadgeVariant::Success>"Verified"</Badge> }.into_any();
    }
    view! { <Badge variant=BadgeVariant::Secondary>"Waiting"</Badge> }.into_any()
}

#[component]
fn AddDomainForm(console: Console) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = name.get_untracked();
        let problem = console
            .domains
            .with_untracked(|domains| domain_problem_of(domains, &typed));
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        console.add_domain(&typed);
        name.set(String::new());
    };
    view! {
        <Panel>
            <form novalidate=true on:submit=add class="flex flex-wrap items-start gap-3">
                <div class="min-w-0 flex-1 basis-56">
                    <TextField
                        label="Add a domain"
                        placeholder="company.example"
                        value=name
                        error=error
                    />
                </div>
                <div class="sm:pt-6.5">
                    <Button r#type="submit">"Add domain"</Button>
                </div>
            </form>
        </Panel>
    }
}

#[component]
fn RecordBox(id: usize, is_checking: RwSignal<bool>) -> impl IntoView {
    let record = record_of(id);
    let copied_record = record.clone();
    let check_label = Signal::derive(move || check_label_of(is_checking.get()).to_string());
    view! {
        <div class="bg-foreground/[0.035] flex w-full flex-wrap items-center gap-x-6 gap-y-3 rounded-lg p-3 text-xs">
            <div class="min-w-0">
                <p class="text-muted-foreground">"TXT record name"</p>
                <p class="font-medium break-all">{VERIFY_HOST}</p>
            </div>
            <div class="min-w-0 flex-1 basis-44">
                <p class="text-muted-foreground">"Value"</p>
                <div class="flex items-center gap-1">
                    <p class="min-w-0 font-medium break-all">{record}</p>
                    <CopyButton text=copied_record label="Copy the value" />
                </div>
            </div>
            <Button
                variant=ButtonVariant::Outline
                disabled=is_checking
                focusable_when_disabled=true
                on_click=move |_: ev::MouseEvent| is_checking.set(true)
            >
                <SwapLabel text=check_label />
            </Button>
        </div>
    }
}

#[component]
fn DomainRow(console: Console, domain: Domain) -> impl IntoView {
    let id = domain.id;
    let name = domain.name.clone();
    let remove_label = format!("Remove {name}");
    let current = Memo::new(move |_| {
        let found = console.domains.with(|domains| domain_of(domains, id));
        found.unwrap_or_else(|| domain.clone())
    });
    let is_verified = Memo::new(move |_| current.get().is_verified);
    let line = Signal::derive(move || current.with(domain_line_of).to_string());
    let is_checking = RwSignal::new(false);
    use_delay(is_checking, WORK_MS, move || {
        is_checking.set(false);
        console.check_domain(id);
    });
    let record_box = move || {
        let is_waiting = !is_verified.get();
        is_waiting.then(|| view! { <RecordBox id=id is_checking=is_checking /> })
    };
    view! {
        <PanelRow
            lead=move || {
                view! {
                    <RowMark>
                        <GlobeIcon class="size-4" />
                    </RowMark>
                }
            }
            title=name
            line=line
            badge=move || view! { {move || state_badge(is_verified.get())} }
        >
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label=remove_label
                on_click=move |_: ev::MouseEvent| console.ask_about(Ask::RemoveDomain(id))
            >
                <Trash2Icon />
            </Button>
            {record_box}
        </PanelRow>
    }
}

#[component]
pub fn DomainsPage(console: Console) -> impl IntoView {
    let is_empty = Memo::new(move |_| console.domains.with(Vec::is_empty));
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyState
                    title="No domains yet"
                    description="Add the domain in your work email to use single sign-on."
                    icon=move || view! { <GlobeIcon /> }
                />
            }
            .into_any();
        }
        view! {
            <RowPanel label="Domains">
                <For
                    each=move || console.domains.get()
                    key=|domain| domain.id
                    children=move |domain| view! { <DomainRow console=console domain=domain /> }
                />
            </RowPanel>
        }
        .into_any()
    };
    view! {
        <AddDomainForm console=console />
        {list}
    }
}
