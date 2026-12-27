use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{GlobeIcon, LogInIcon};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::button::Button;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::switch::Switch;

use super::console::Console;
use super::data::{Ask, Section, WORK_MS, address_problem_of, has_verified};
use super::panel::{Panel, PanelRow, RowMark, RowPanel};
use super::parts::{PreviewNote, TextField, focus_problem, use_delay};

fn switch_line_of(is_on: bool, is_tested: bool) -> &'static str {
    if is_on {
        return "Members with a verified domain go through your provider.";
    }
    if is_tested {
        return "The connection works. You can turn it on.";
    }
    "Test the connection first."
}

#[component]
fn SsoForm(console: Console) -> impl IntoView {
    let address = console.sso_address;
    let error = RwSignal::new(None::<String>);
    let is_testing = RwSignal::new(false);
    let is_on = console.is_sso_on;
    let is_tested = Memo::new(move |_| {
        let address = address.get();
        let has_address = !address.is_empty();
        let is_same = address == console.sso_tested.get();
        has_address && is_same
    });
    let is_locked = Signal::derive(move || is_testing.get() || is_on.get());
    let cannot_switch = Signal::derive(move || {
        let is_off = !is_on.get();
        let is_untested = !is_tested.get();
        is_off && is_untested
    });
    let line = Signal::derive(move || switch_line_of(is_on.get(), is_tested.get()).to_string());

    use_delay(is_testing, WORK_MS, move || {
        is_testing.set(false);
        console.finish_sso_test();
    });

    let test = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_busy = is_testing.get_untracked();
        if is_busy {
            return;
        }
        let problem = address.with_untracked(|address| address_problem_of(address));
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_testing.set(true);
    };

    let change = move |next: bool| {
        if next {
            console.set_sso(true);
            return;
        }
        console.ask_about(Ask::SingleSignOnOff);
    };

    view! {
        <Panel>
            <form novalidate=true on:submit=test class="flex flex-col gap-4">
                <TextField
                    label="Sign-in address of your provider"
                    kind="url"
                    placeholder="https://login.company.example"
                    value=address
                    error=error
                    read_only=is_locked
                />
                <PreviewNote text="Any address that starts with https:// passes the test in this preview." />
                <div class="flex justify-end">
                    <SubmitButton
                        label="Test the connection"
                        working_label="Testing"
                        is_working=is_testing
                        disabled=is_on
                        class="w-auto"
                    />
                </div>
            </form>
        </Panel>
        <RowPanel label="Single sign-on state">
            <PanelRow
                lead=move || {
                    view! {
                        <RowMark>
                            <LogInIcon class="size-4" />
                        </RowMark>
                    }
                }
                title="Single sign-on"
                line=line
            >
                <Switch
                    attr:aria-label="Single sign-on"
                    checked=is_on
                    disabled=cannot_switch
                    on_checked_change=change
                />
            </PanelRow>
        </RowPanel>
    }
}

#[component]
pub fn SsoPage(console: Console) -> impl IntoView {
    let can_use = Memo::new(move |_| console.domains.with(|domains| has_verified(domains)));
    move || {
        if can_use.get() {
            return view! { <SsoForm console=console /> }.into_any();
        }
        view! {
            <EmptyState
                title="Verify a domain first"
                description="Single sign-on needs to know which addresses belong to you."
                icon=move || view! { <GlobeIcon /> }
            >
                <Button on_click=move |_: ev::MouseEvent| console.go_to(Section::Domains)>
                    "Go to domains"
                </Button>
            </EmptyState>
        }
        .into_any()
    }
}
