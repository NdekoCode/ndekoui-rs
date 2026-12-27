use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GlobeIcon, LogInIcon};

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
pub fn SsoPage(console: Console) -> Element {
    let address = console.sso_address;
    let mut error = use_signal(|| None::<String>);
    let mut is_testing = use_signal(|| false);
    let is_on = console.is_sso_on.cloned();
    let has_address = !address.read().is_empty();
    let is_same = *address.read() == *console.sso_tested.read();
    let is_tested = has_address && is_same;

    use_delay(is_testing, WORK_MS, move || {
        is_testing.set(false);
        console.finish_sso_test();
    });

    let test = move |event: FormEvent| {
        event.prevent_default();
        let is_busy = *is_testing.peek();
        if is_busy {
            return;
        }
        let problem = address_problem_of(&address.peek());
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

    let can_use = has_verified(&console.domains.read());
    if !can_use {
        return rsx! {
            EmptyState {
                title: "Verify a domain first",
                description: "Single sign-on needs to know which addresses belong to you.",
                icon: rsx! {
                    GlobeIcon {}
                },
                Button { onclick: move |_| console.go_to(Section::Domains), "Go to domains" }
            }
        };
    }

    rsx! {
        Panel {
            form { novalidate: true, onsubmit: test, class: "flex flex-col gap-4",
                TextField {
                    label: "Sign-in address of your provider",
                    kind: "url",
                    placeholder: "https://login.company.example",
                    value: address,
                    error,
                    read_only: is_testing() || is_on,
                }
                PreviewNote { text: "Any address that starts with https:// passes the test in this preview." }
                div { class: "flex justify-end",
                    SubmitButton {
                        label: "Test the connection",
                        working_label: "Testing",
                        is_working: is_testing(),
                        disabled: is_on,
                        class: "w-auto",
                    }
                }
            }
        }
        RowPanel { label: "Single sign-on state",
            PanelRow {
                lead: rsx! {
                    RowMark {
                        LogInIcon { class: "size-4" }
                    }
                },
                title: "Single sign-on",
                line: switch_line_of(is_on, is_tested),
                Switch {
                    aria_label: "Single sign-on",
                    checked: is_on,
                    disabled: !is_on && !is_tested,
                    on_checked_change: change,
                }
            }
        }
    }
}
