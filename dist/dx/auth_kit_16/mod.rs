use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, PhoneIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_16::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit_16::parts::done_step::DoneStep;
use crate::components::auth_kit_16::parts::preview_note::PreviewNote;
use crate::components::auth_kit_16::parts::resend_action::ResendAction;
use crate::components::auth_kit_16::parts::step_action::StepAction;
use crate::components::auth_kit_16::parts::timing::use_after;
use crate::components::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::selected_mark::SelectedMark;

const WORK_MS: u64 = 1000;

const PREVIEW_CODE: &str = "731904";

const TRIGGER: &str = "flex w-auto shrink-0 items-center gap-1.5 px-2.5 tabular-nums";

const COUNTRY_CODE: &str = "bg-foreground/[0.06] flex h-5 w-7 shrink-0 items-center justify-center rounded-sm text-[11px] font-medium";

#[derive(Debug, PartialEq, Eq)]
struct Country {
    code: &'static str,
    name: &'static str,
    dial: &'static str,
    digits: usize,
    example: &'static str,
}

const COUNTRIES: [Country; 10] = [
    Country {
        code: "BE",
        name: "Belgium",
        dial: "+32",
        digits: 9,
        example: "470 000 000",
    },
    Country {
        code: "BR",
        name: "Brazil",
        dial: "+55",
        digits: 11,
        example: "110 000 000 00",
    },
    Country {
        code: "CA",
        name: "Canada",
        dial: "+1",
        digits: 10,
        example: "555 010 000 0",
    },
    Country {
        code: "CD",
        name: "DR Congo",
        dial: "+243",
        digits: 9,
        example: "810 000 000",
    },
    Country {
        code: "FR",
        name: "France",
        dial: "+33",
        digits: 9,
        example: "600 000 000",
    },
    Country {
        code: "IN",
        name: "India",
        dial: "+91",
        digits: 10,
        example: "900 000 000 0",
    },
    Country {
        code: "KE",
        name: "Kenya",
        dial: "+254",
        digits: 9,
        example: "700 000 000",
    },
    Country {
        code: "RW",
        name: "Rwanda",
        dial: "+250",
        digits: 9,
        example: "780 000 000",
    },
    Country {
        code: "SN",
        name: "Senegal",
        dial: "+221",
        digits: 9,
        example: "770 000 000",
    },
    Country {
        code: "ES",
        name: "Spain",
        dial: "+34",
        digits: 9,
        example: "600 000 000",
    },
];

const FIRST_COUNTRY: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Phone,
    Code,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Phone => "phone",
        Step::Code => "code",
        Step::Done => "done",
    }
}

fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

fn grouped_of(digits: &str) -> String {
    let characters: Vec<char> = digits.chars().collect();
    let groups: Vec<String> = characters
        .chunks(3)
        .map(|group| group.iter().collect())
        .collect();
    groups.join(" ")
}

fn national_digits_of(text: &str, country: &Country) -> String {
    let digits = digits_of(text);
    let without_trunk = digits.trim_start_matches('0');
    without_trunk.chars().take(country.digits).collect()
}

fn phone_problem_of(number: &str, country: &Country) -> Option<String> {
    let count = digits_of(number).len();
    if count == 0 {
        return Some("Enter your phone number".to_string());
    }
    let expected = country.digits;
    if count < expected {
        let name = country.name;
        return Some(format!("Numbers in {name} have {expected} digits"));
    }
    None
}

fn full_number_of(number: &str, country: &Country) -> String {
    let dial = country.dial;
    format!("{dial} {number}")
}

#[component]
fn CountryPicker(selected: usize, disabled: bool, on_pick: EventHandler<usize>) -> Element {
    let mut is_open = use_signal(|| false);
    let country = &COUNTRIES[selected];
    let trigger_class = cn(&[CONTROL_RECIPE, ControlSize::Default.class(), TRIGGER]);
    let change_open = move |(next, _reason): (bool, OpenChangeReason)| is_open.set(next);
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger {
                class: trigger_class,
                disabled,
                aria_label: "Country, {country.name} {country.dial}",
                span { class: COUNTRY_CODE, "{country.code}" }
                "{country.dial}"
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            PopoverContent { align: Align::Start, class: "w-64 p-0",
                Command {
                    CommandInput { placeholder: "Find a country" }
                    CommandList {
                        CommandEmpty { "No country matches." }
                        CommandGroup {
                            for (index , option) in COUNTRIES.iter().enumerate() {
                                CommandItem {
                                    key: "{option.code}",
                                    value: "{option.name} {option.dial}",
                                    on_select: move |_: String| {
                                        on_pick.call(index);
                                        is_open.set(false);
                                    },
                                    span { class: COUNTRY_CODE, "{option.code}" }
                                    span { class: "min-w-0 flex-1 truncate", "{option.name}" }
                                    span { class: "text-muted-foreground tabular-nums", "{option.dial}" }
                                    if index == selected {
                                        SelectedMark { label: "Selected" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit16() -> Element {
    let mut step = use_signal(|| Step::Phone);
    let mut is_sending = use_signal(|| false);
    let mut country = use_signal(|| FIRST_COUNTRY);
    let mut number = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));
    let finish_sending = move || {
        is_sending.set(false);
        step.set(Step::Code);
    };
    use_after(move || *is_sending.read(), WORK_MS, finish_sending);

    let change_number = move |text: String| {
        let current = &COUNTRIES[*country.peek()];
        let digits = national_digits_of(&text, current);
        number.set(grouped_of(&digits));
        error.set(None);
    };
    let pick_country = move |index: usize| {
        let digits = national_digits_of(&number.peek(), &COUNTRIES[index]);
        country.set(index);
        number.set(grouped_of(&digits));
        error.set(None);
    };
    let submit_number = move |event: FormEvent| {
        event.prevent_default();
        if *is_sending.peek() {
            return;
        }
        let current = &COUNTRIES[*country.peek()];
        let problem = phone_problem_of(&number.peek(), current);
        let is_ready = problem.is_none();
        error.set(problem);
        is_sending.set(is_ready);
    };
    let submit_code = move |event: FormEvent| {
        event.prevent_default();
        check.submit();
    };
    let resend = move |_: ()| {
        check.reset();
        toast::success("Another text would be on its way", ToastOptions::new());
    };
    let open_phone = move |_: ()| {
        check.reset();
        step.set(Step::Phone);
    };

    let current = step();
    let chosen = &COUNTRIES[country()];
    let full_number = full_number_of(&number.read(), chosen);
    let shown_step = match current {
        Step::Phone => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        PhoneIcon {}
                    }
                },
                title: "Sign in with your phone",
                "We text you a code. Your operator may charge for the message."
            }
            form {
                novalidate: true,
                onsubmit: submit_number,
                class: "flex flex-col gap-4",
                Field { invalid: error.read().is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Phone number" }
                    div { class: "flex gap-2",
                        CountryPicker {
                            selected: country(),
                            disabled: is_sending(),
                            on_pick: pick_country,
                        }
                        Input {
                            r#type: "tel",
                            inputmode: "tel",
                            autocomplete: "tel-national",
                            placeholder: chosen.example,
                            readonly: is_sending(),
                            value: number(),
                            on_value_change: change_number,
                            class: "min-w-0 flex-1 tabular-nums",
                        }
                    }
                    ErrorPresence { error: error() }
                }
                SubmitButton {
                    label: "Text me a code",
                    working_label: "Sending code",
                    is_working: is_sending(),
                }
            }
        },
        Step::Code => rsx! {
            AuthHead { title: "Enter the code we texted",
                "Sent to "
                span { class: "text-foreground whitespace-nowrap tabular-nums", "{full_number}" }
            }
            form {
                novalidate: true,
                onsubmit: submit_code,
                class: "flex flex-col gap-4",
                CodeCheckField { check, label: "Six digit code", auto_focus: true }
                SubmitButton {
                    label: "Sign in",
                    working_label: "Checking",
                    is_working: check.is_checking(),
                }
            }
            div { class: "flex flex-col gap-2",
                ResendAction { label: "Text me again", on_resend: resend }
                StepAction { is_quiet: true, on_action: open_phone, "Change the number" }
            }
            PreviewNote {
                text: "This preview sends no text. The code it accepts is",
                secret: PREVIEW_CODE,
            }
        },
        Step::Done => rsx! {
            DoneStep { title: "Phone confirmed", action: "Start again", on_action: open_phone,
                span { class: "whitespace-nowrap tabular-nums", "{full_number}" }
                " now signs you in to Halden."
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
