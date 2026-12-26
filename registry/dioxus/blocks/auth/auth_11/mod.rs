pub mod choice_select;
pub mod choices;
pub mod data;
pub mod logo_field;
pub mod parts;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, HouseIcon, PencilIcon};

use crate::components::ui::auth_card::{ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

use self::choice_select::ChoiceSelect;
use self::choices::{COLORS, ChoiceChips, ColorChoice};
use self::data::{
    ADDRESS_HOST, INDUSTRIES, PRODUCT_NAME, SAVE_MS, SIZES, address_problem_of, initial_of,
    is_taken, suggestion_of,
};
use self::logo_field::{LogoField, LogoTile};
use self::parts::{BrandLine, StepTitle, focus_problem, focus_title, use_delay};
use self::rules::{required_problem_of, slug_of};

const FORM: &str = "form";

const SAVED: &str = "saved";

#[component]
fn Row(label: &'static str, line: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "grid gap-3 py-5 sm:grid-cols-[13rem_minmax(0,1fr)] sm:gap-8",
            div { class: "flex flex-col gap-0.5",
                p { class: "text-[13px] font-medium", "{label}" }
                p { class: "text-muted-foreground text-xs text-pretty", "{line}" }
            }
            div { class: "min-w-0", {children} }
        }
    }
}

#[component]
pub fn Auth11() -> Element {
    let mut step = use_signal(|| FORM);
    let mut has_moved = use_signal(|| false);
    let mut is_saving = use_signal(|| false);
    let logo = use_signal(|| None::<String>);
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut address = use_signal(String::new);
    let mut address_error = use_signal(|| None::<String>);
    let mut is_address_own = use_signal(|| false);
    let size = use_signal(|| SIZES[1].to_string());
    let mut industry = use_signal(|| INDUSTRIES[0].to_string());
    let color = use_signal(|| COLORS[0].1.to_string());

    use_delay(is_saving, SAVE_MS, move || {
        is_saving.set(false);
        has_moved.set(true);
        step.set(SAVED);
    });

    let mut set_address = move |next: String| {
        let is_used = is_taken(&next);
        let problem = is_used.then(|| address_problem_of(&next)).flatten();
        address_error.set(problem);
        address.set(next);
    };

    let change_name = move |next: String| {
        if !is_address_own() {
            set_address(slug_of(&next));
        }
        name.set(next);
        name_error.set(None);
    };

    let change_address = move |next: String| {
        let cleaned: String = next
            .to_lowercase()
            .chars()
            .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
            .collect();
        is_address_own.set(!cleaned.is_empty());
        set_address(cleaned);
    };

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if is_saving() {
            return;
        }
        let name_problem = required_problem_of(&name.peek(), "Name your organisation");
        let address_problem = address_problem_of(&address.peek());
        let has_name_problem = name_problem.is_some();
        let has_address_problem = address_problem.is_some();
        name_error.set(name_problem);
        address_error.set(address_problem);
        if has_name_problem || has_address_problem {
            focus_problem();
            return;
        }
        is_saving.set(true);
    };

    let is_form = step() == FORM;
    let takes_focus = *has_moved.peek();
    let current_address = address();
    let is_address_taken = is_taken(&current_address);
    let is_address_free = !current_address.is_empty() && !is_address_taken;
    let suggestion = suggestion_of(&current_address);
    let suggested = suggestion.clone();
    let has_name_error = name_error.read().is_some();
    let has_address_error = address_error.read().is_some();
    let initial = initial_of(&name.read());

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8",
            header { class: "mx-auto flex w-full max-w-3xl items-center justify-between gap-4",
                BrandLine { name: PRODUCT_NAME,
                    HouseIcon { class: "size-4" }
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "Step 2 of 3, your organisation" }
            }
            main { class: "relative mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center",
                StepSwap { step_key: step(),
                    if is_form {
                        StepTitle { title: "Tell us about your organisation", takes_focus,
                            "People you invite see this when they join."
                        }
                        form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-6",
                            div { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5",
                                Row { label: "Logo", line: "Shown in the menu and on invitations.",
                                    LogoField { initial: initial.clone(), color: color(), preview: logo }
                                }
                                Row { label: "Name", line: "The name people know you by.",
                                    Field { invalid: has_name_error, class: "gap-0",
                                        Input {
                                            aria_label: "Organisation name",
                                            autocomplete: "organization",
                                            placeholder: "Tidewater",
                                            readonly: is_saving(),
                                            value: name(),
                                            on_value_change: change_name,
                                        }
                                        ErrorPresence { error: name_error() }
                                    }
                                }
                                Row { label: "Address", line: "Where your team signs in. Letters, digits and hyphens.",
                                    Field { invalid: has_address_error, class: "gap-0",
                                        div { class: "flex items-center gap-2",
                                            Input {
                                                aria_label: "Organisation address",
                                                autocomplete: "off",
                                                autocapitalize: "none",
                                                "spellcheck": "false",
                                                readonly: is_saving(),
                                                value: current_address.clone(),
                                                on_value_change: change_address,
                                                class: "min-w-0 flex-1",
                                            }
                                            span { class: "text-muted-foreground shrink-0 text-xs", ".{ADDRESS_HOST}" }
                                        }
                                        ErrorPresence { error: address_error() }
                                        if is_address_taken {
                                            Button {
                                                r#type: "button",
                                                variant: ButtonVariant::Link,
                                                class: "mt-1 h-auto w-fit px-0 text-xs",
                                                onclick: move |_| {
                                                    is_address_own.set(true);
                                                    set_address(suggested.clone());
                                                    focus_title();
                                                },
                                                "Use {suggestion}"
                                            }
                                        }
                                        if is_address_free {
                                            p { aria_live: "polite", class: "text-success-foreground flex items-center gap-1 pt-1.5 text-xs",
                                                CheckIcon { class: "size-3.5" }
                                                "This address is free"
                                            }
                                        }
                                    }
                                }
                                Row { label: "Size", line: "Sets sensible limits for a start.",
                                    ChoiceChips { label: "How many people work here?", options: &SIZES, value: size }
                                }
                                Row { label: "Field of work", line: "Picks the first templates you see.",
                                    ChoiceSelect {
                                        label: "Field of work",
                                        options: &INDUSTRIES,
                                        value: industry(),
                                        on_change: move |next: String| industry.set(next),
                                        class: "sm:max-w-64",
                                    }
                                }
                                Row { label: "Colour", line: "Used behind the logo.",
                                    ColorChoice { label: "Pick one", value: color }
                                }
                            }
                            SubmitButton {
                                label: "Save and continue",
                                working_label: "Saving",
                                is_working: is_saving(),
                                class: "sm:ml-auto sm:w-48",
                            }
                        }
                    } else {
                        div { class: "bg-card hairline-ring ring-border mx-auto flex w-full max-w-sm flex-col items-center gap-5 rounded-xl p-8 text-center",
                            LogoTile { initial: initial.clone(), color: color(), preview: logo() }
                            StepTitle { title: "{name.read().trim()} is saved", takes_focus: true,
                                p { class: "break-all", "{current_address}.{ADDRESS_HOST}" }
                                p { "{size}, {industry}" }
                            }
                            p { class: "text-muted-foreground text-xs", "Next you invite the people you work with." }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Lg,
                                class: "w-full",
                                onclick: move |_| step.set(FORM),
                                PencilIcon {}
                                "Edit details"
                            }
                        }
                    }
                }
            }
        }
    }
}
