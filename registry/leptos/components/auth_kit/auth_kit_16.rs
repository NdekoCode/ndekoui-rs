use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PhoneIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::selected_mark::SelectedMark;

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
fn CountryPicker(
    selected: RwSignal<usize>,
    disabled: RwSignal<bool>,
    on_pick: Callback<usize>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let trigger_class = cn(&[CONTROL_RECIPE, ControlSize::Default.class(), TRIGGER]);
    let change_open = Callback::new(move |(next, _reason): (bool, OpenChangeReason)| {
        is_open.set(next);
    });
    let trigger_label = move || {
        let country = &COUNTRIES[selected.get()];
        format!("Country, {} {}", country.name, country.dial)
    };
    let items = move || {
        let options = COUNTRIES.iter().enumerate();
        options
            .map(|(index, option)| {
                let is_selected = move || selected.get() == index;
                let search_text = format!("{} {}", option.name, option.dial);
                let pick = Callback::new(move |_: String| {
                    on_pick.run(index);
                    is_open.set(false);
                });
                view! {
                    <CommandItem value=search_text on_select=pick>
                        <span class=COUNTRY_CODE>{option.code}</span>
                        <span class="min-w-0 flex-1 truncate">{option.name}</span>
                        <span class="text-muted-foreground tabular-nums">{option.dial}</span>
                        <Show when=is_selected>
                            <SelectedMark label="Selected" />
                        </Show>
                    </CommandItem>
                }
            })
            .collect_view()
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=trigger_class disabled=disabled attr:aria-label=trigger_label>
                <span class=COUNTRY_CODE>{move || COUNTRIES[selected.get()].code}</span>
                {move || COUNTRIES[selected.get()].dial}
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-64 p-0">
                <Command>
                    <CommandInput placeholder="Find a country" />
                    <CommandList>
                        <CommandEmpty>"No country matches."</CommandEmpty>
                        <CommandGroup>{items}</CommandGroup>
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    }
}

#[component]
pub fn AuthKit16() -> impl IntoView {
    let step = RwSignal::new(Step::Phone);
    let is_sending = RwSignal::new(false);
    let country = RwSignal::new(FIRST_COUNTRY);
    let number = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let check = use_code_check(PREVIEW_CODE, move || step.set(Step::Done));
    let finish_sending = move || {
        is_sending.set(false);
        step.set(Step::Code);
    };
    use_after(move || is_sending.get(), WORK_MS, finish_sending);

    let change_number = move |text: String| {
        let current = &COUNTRIES[country.get_untracked()];
        let digits = national_digits_of(&text, current);
        number.set(grouped_of(&digits));
        error.set(None);
    };
    let pick_country = Callback::new(move |index: usize| {
        let digits = number.with_untracked(|number| national_digits_of(number, &COUNTRIES[index]));
        country.set(index);
        number.set(grouped_of(&digits));
        error.set(None);
    });
    let submit_number = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_sending.get_untracked() {
            return;
        }
        let current = &COUNTRIES[country.get_untracked()];
        let problem = number.with_untracked(|number| phone_problem_of(number, current));
        let is_ready = problem.is_none();
        error.set(problem);
        is_sending.set(is_ready);
    };
    let submit_code = move |event: ev::SubmitEvent| {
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

    let has_error = Signal::derive(move || error.with(Option::is_some));
    let example = move || COUNTRIES[country.get()].example;
    let full_number = move || {
        let chosen = &COUNTRIES[country.get()];
        number.with(|number| full_number_of(number, chosen))
    };
    let phone_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><PhoneIcon /></AuthMark> }
                title="Sign in with your phone"
            >
                "We text you a code. Your operator may charge for the message."
            </AuthHead>
            <form novalidate=true on:submit=submit_number class="flex flex-col gap-4">
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Phone number"</FieldLabel>
                    <div class="flex gap-2">
                        <CountryPicker
                            selected=country
                            disabled=is_sending
                            on_pick=pick_country
                        />
                        <Input
                            attr:r#type="tel"
                            attr:inputmode="tel"
                            attr:autocomplete="tel-national"
                            attr:placeholder=example
                            attr:readonly=move || is_sending.get()
                            value=number
                            on_value_change=change_number
                            class="min-w-0 flex-1 tabular-nums"
                        />
                    </div>
                    <ErrorPresence error=error />
                </Field>
                <SubmitButton
                    label="Text me a code"
                    working_label="Sending code"
                    is_working=is_sending
                />
            </form>
        }
        .into_any()
    };
    let code_step = move || {
        view! {
            <AuthHead title="Enter the code we texted">
                "Sent to "
                <span class="text-foreground whitespace-nowrap tabular-nums">{full_number}</span>
            </AuthHead>
            <form novalidate=true on:submit=submit_code class="flex flex-col gap-4">
                <CodeCheckField check=check label="Six digit code" auto_focus=true />
                <SubmitButton
                    label="Sign in"
                    working_label="Checking"
                    is_working=Signal::derive(move || check.is_checking())
                />
            </form>
            <div class="flex flex-col gap-2">
                <ResendAction label="Text me again" on_resend=resend />
                <StepAction is_quiet=true on_action=open_phone>
                    "Change the number"
                </StepAction>
            </div>
            <PreviewNote
                text="This preview sends no text. The code it accepts is"
                secret=PREVIEW_CODE
            />
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep title="Phone confirmed" action="Start again" on_action=open_phone>
                <span class="whitespace-nowrap tabular-nums">{full_number}</span>
                " now signs you in to Halden."
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Phone => phone_step(),
        Step::Code => code_step(),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
