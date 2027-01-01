use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ChevronsUpDownIcon, PhoneIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::{ControlSize, control_recipe};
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

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .w_auto()
        .flex_shrink_0()
        .items_center()
        .gap_1p5()
        .px_2p5()
        .tabular()
}

fn country_code_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .h_5()
        .w_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(Debug, PartialEq, Eq, Clone)]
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

struct CountryPicker {
    key: Key,
    selected: usize,
    disabled: bool,
    on_pick: EventHandler<usize>,
}

component!(CountryPicker);

impl CountryPicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            selected: 0,
            disabled: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for CountryPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            selected,
            disabled,
            on_pick,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let country = &COUNTRIES[selected];
        let own_trigger_look = cn([
            control_recipe(),
            ControlSize::Default.look(),
            trigger_look(),
        ]);
        let change_open = {
            let is_open = is_open.clone();
            move |(next, _reason): (bool, OpenChangeReason)| is_open.set(next)
        };
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(own_trigger_look)
                    .disabled(disabled)
                    .aria_label(format!("Country, {} {}", country.name, country.dial))
                    .child(div().look(country_code_look()).child(country.code))
                    .child(country.dial)
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_64().p_0())
                    .align(Align::Start)
                    .child(
                        Command::new()
                            .child(CommandInput::new().placeholder("Find a country"))
                            .child(
                                CommandList::new()
                                    .child(CommandEmpty::new().child("No country matches."))
                                    .child(CommandGroup::new().children(
                                        COUNTRIES.iter().enumerate().map(|(index, option)| {
                                            CommandItem::new()
                                                .key(option.code)
                                                .value(format!("{} {}", option.name, option.dial))
                                                .on_select({
                                                    let index = index.clone();
                                                    let is_open = is_open.clone();
                                                    let on_pick = on_pick.clone();
                                                    move |_: String| {
                                                        on_pick.call(index);
                                                        is_open.set(false);
                                                    }
                                                })
                                                .child(
                                                    div()
                                                        .look(country_code_look())
                                                        .child(option.code),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .truncate(),
                                                        )
                                                        .child(option.name),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .tabular(),
                                                        )
                                                        .child(option.dial),
                                                )
                                                .when(index == selected, |parent| {
                                                    parent.child(
                                                        SelectedMark::new().label("Selected"),
                                                    )
                                                })
                                        }),
                                    )),
                            ),
                    ),
            )
    }
}

pub struct AuthKit16 {
    key: Key,
}

component!(AuthKit16);
ndekoui_gpui::default_new!(AuthKit16);

#[allow(dead_code)]
impl AuthKit16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Phone);
        let is_sending = use_signal(window, cx, || false);
        let country = use_signal(window, cx, || FIRST_COUNTRY);
        let number = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let check = use_code_check(window, cx, PREVIEW_CODE, {
            let step = step.clone();
            move || step.set(Step::Done)
        });
        let finish_sending = {
            let is_sending = is_sending.clone();
            let step = step.clone();
            move || {
                is_sending.set(false);
                step.set(Step::Code);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_sending = is_sending.clone();
                move || *is_sending.read()
            },
            WORK_MS,
            finish_sending,
        );

        let change_number = {
            let country = country.clone();
            let error = error.clone();
            let number = number.clone();
            move |text: String| {
                let current = &COUNTRIES[*country.peek()];
                let digits = national_digits_of(&text, current);
                number.set(grouped_of(&digits));
                error.set(None);
            }
        };
        let pick_country = {
            let country = country.clone();
            let error = error.clone();
            let number = number.clone();
            move |index: usize| {
                let digits = national_digits_of(&number.peek(), &COUNTRIES[index]);
                country.set(index);
                number.set(grouped_of(&digits));
                error.set(None);
            }
        };
        let submit_number = {
            let country = country.clone();
            let error = error.clone();
            let is_sending = is_sending.clone();
            let number = number.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_sending.peek() {
                    return;
                }
                let current = &COUNTRIES[*country.peek()];
                let problem = phone_problem_of(&number.peek(), current);
                let is_ready = problem.is_none();
                error.set(problem);
                is_sending.set(is_ready);
            }
        };
        let submit_code = {
            let check = check.clone();
            move |_: FormEvent| {
                prevent_default();
                check.submit();
            }
        };
        let resend = {
            let check = check.clone();
            move |_: ()| {
                check.reset();
                toast::success("Another text would be on its way", ToastOptions::new());
            }
        };
        let open_phone = {
            let check = check.clone();
            let step = step.clone();
            move |_: ()| {
                check.reset();
                step.set(Step::Phone);
            }
        };

        let current = step();
        let chosen = &COUNTRIES[country()];
        let full_number = full_number_of(&number.read(), chosen);
        let shown_step = Drawing::new({
            let chosen = chosen.clone();
            {
                let current = current.clone();
                move || match current {
                    Step::Phone => Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(AuthMark::new().child(PhoneIcon::new()).into_any_element())
                                .title("Sign in with your phone")
                                .child(
                                    "We text you a code. Your operator may charge for the message.",
                                ),
                        )
                        .child(control::form(
                            submit_number.clone(),
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_0())
                                        .invalid(error.read().is_some())
                                        .child(
                                            FieldLabel::new()
                                                .look(Look::new().mb_1p5())
                                                .child("Phone number"),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().gap_2())
                                                .child(
                                                    CountryPicker::new()
                                                        .selected(country())
                                                        .disabled(is_sending())
                                                        .on_pick(pick_country.clone()),
                                                )
                                                .child(
                                                    Input::new()
                                                        .look(
                                                            Look::new()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .tabular(),
                                                        )
                                                        .r#type("tel")
                                                        .placeholder(chosen.example)
                                                        .readonly(is_sending())
                                                        .value(number())
                                                        .on_value_change(change_number.clone()),
                                                ),
                                        )
                                        .child(ErrorPresence::new().error(error())),
                                )
                                .child(
                                    SubmitButton::new()
                                        .label("Text me a code")
                                        .working_label("Sending code")
                                        .is_working(is_sending()),
                                ),
                        ))
                        .into_any_element(),
                    Step::Code => Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Enter the code we texted")
                                .child("Sent to ")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground)
                                                .whitespace_nowrap()
                                                .tabular(),
                                        )
                                        .child(full_number.clone()),
                                ),
                        )
                        .child(control::form(
                            submit_code.clone(),
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .child(
                                    CodeCheckField::new(check)
                                        .label("Six digit code")
                                        .auto_focus(true),
                                )
                                .child(
                                    SubmitButton::new()
                                        .label("Sign in")
                                        .working_label("Checking")
                                        .is_working(check.is_checking()),
                                ),
                        ))
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    ResendAction::new()
                                        .label("Text me again")
                                        .on_resend(resend.clone()),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(open_phone.clone())
                                        .child("Change the number"),
                                ),
                        )
                        .child(
                            PreviewNote::new()
                                .text("This preview sends no text. The code it accepts is")
                                .secret(PREVIEW_CODE),
                        )
                        .into_any_element(),
                    Step::Done => DoneStep::new()
                        .title("Phone confirmed")
                        .action("Start again")
                        .on_action(open_phone.clone())
                        .child(
                            div()
                                .look(Look::new().whitespace_nowrap().tabular())
                                .child(full_number.clone()),
                        )
                        .child(" now signs you in to Halden.")
                        .into_any_element(),
                }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
