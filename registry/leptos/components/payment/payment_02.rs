use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::{CalendarDate, use_today};
use ndekoui_leptos::icons::{CircleCheckIcon, CircleDashedIcon, CircleXIcon};
use ndekoui_leptos::payment_card::{CardType, card_number_error, expiry_date_error};

use crate::components::payment::parts::card::{CardMark, card_of, expiry_after, number_after};
use crate::components::payment::parts::panel::Panel;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const BRANDS: [CardType; 3] = [
    CardType::Visa,
    CardType::Mastercard,
    CardType::AmericanExpress,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Waiting,
    Passed,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
struct CheckLine {
    state: Check,
    text: String,
}

struct Example {
    label: &'static str,
    number: &'static str,
    expiry: &'static str,
}

const EXAMPLES: [Example; 3] = [
    Example {
        label: "Good card",
        number: "4242 4242 4242 4242",
        expiry: "11 / 31",
    },
    Example {
        label: "Typing mistake",
        number: "4242 4242 4242 4241",
        expiry: "11 / 31",
    },
    Example {
        label: "Expired card",
        number: "5555 5555 5555 4444",
        expiry: "03 / 21",
    },
];

fn is_accepted(card: Option<CardType>) -> bool {
    card.is_some_and(|card| BRANDS.contains(&card))
}

fn brand_line_of(number: &str) -> CheckLine {
    if number.is_empty() {
        return CheckLine {
            state: Check::Waiting,
            text: "Card brand".to_string(),
        };
    }
    let card = card_of(number);
    let Some(card) = card.filter(|card| is_accepted(Some(*card))) else {
        return CheckLine {
            state: Check::Failed,
            text: "This brand is not accepted here".to_string(),
        };
    };
    CheckLine {
        state: Check::Passed,
        text: format!("{} is accepted", card.display_name()),
    }
}

fn line_of(is_empty: bool, error: Option<&'static str>, idle: &str, good: &str) -> CheckLine {
    if is_empty {
        return CheckLine {
            state: Check::Waiting,
            text: idle.to_string(),
        };
    }
    if let Some(error) = error {
        return CheckLine {
            state: Check::Failed,
            text: error.to_string(),
        };
    }
    CheckLine {
        state: Check::Passed,
        text: good.to_string(),
    }
}

fn lines_of(number: &str, expiry: &str, today: Option<CalendarDate>) -> [CheckLine; 3] {
    let number_error = card_number_error(number);
    let expiry_error = today.and_then(|today| expiry_date_error(expiry, today));
    [
        brand_line_of(number),
        line_of(
            number.is_empty(),
            number_error,
            "Number without a typing mistake",
            "The number is complete",
        ),
        line_of(
            expiry.is_empty(),
            expiry_error,
            "Date in the future",
            "The card is still valid",
        ),
    ]
}

fn check_ink_of(state: Check) -> &'static str {
    match state {
        Check::Waiting => "text-muted-foreground",
        Check::Passed => "text-success-foreground",
        Check::Failed => "text-destructive-ink",
    }
}

fn brand_class_of(card: Option<CardType>, brand: CardType) -> &'static str {
    let is_other = card.is_some_and(|card| card != brand);
    if is_other {
        return "opacity-25 grayscale transition-opacity duration-200";
    }
    "transition-opacity duration-200"
}

const LINE: &str = "flex items-center gap-2 text-[13px] transition-colors duration-150 [&>svg]:size-4 [&>svg]:shrink-0";

fn check_icon(state: Check) -> AnyView {
    match state {
        Check::Waiting => view! { <CircleDashedIcon /> }.into_any(),
        Check::Passed => view! { <CircleCheckIcon /> }.into_any(),
        Check::Failed => view! { <CircleXIcon /> }.into_any(),
    }
}

fn check_line(line: CheckLine) -> impl IntoView {
    view! {
        <li class=cn(&[LINE, check_ink_of(line.state)])>{check_icon(line.state)} {line.text}</li>
    }
}

#[component]
pub fn Payment02() -> impl IntoView {
    let number = RwSignal::new(String::new());
    let expiry = RwSignal::new(String::new());
    let today = use_today();
    let card = Memo::new(move |_| card_of(&number.get()));
    let lines = move || {
        let lines = lines_of(&number.get(), &expiry.get(), today.get());
        lines.into_iter().map(check_line).collect_view()
    };
    let change_expiry = move |typed: String| {
        let next = expiry_after(&typed, &expiry.get_untracked());
        expiry.set(next);
    };
    let brands = move || {
        let marks = BRANDS.into_iter().map(move |brand| {
            let class = Signal::derive(move || brand_class_of(card.get(), brand).to_string());
            view! { <CardMark card=brand class=class /> }
        });
        view! { <div class="flex gap-1.5">{marks.collect_view()}</div> }
    };
    let examples = EXAMPLES.into_iter().map(move |example| {
        let fill = move |_: ev::MouseEvent| {
            number.set(example.number.to_string());
            expiry.set(example.expiry.to_string());
        };
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="rounded-md"
                on_click=fill
            >
                {example.label}
            </Button>
        }
    });

    view! {
        <Panel title="Card check" hint="Each rule is checked while you type." action=brands>
            <div class="grid grid-cols-[1fr_6rem] gap-3 sm:grid-cols-[1fr_7rem]">
                <Field class="gap-1.5">
                    <FieldLabel>"Card number"</FieldLabel>
                    <Input
                        attr:inputmode="numeric"
                        attr:autocomplete="off"
                        attr:placeholder="1234 1234 1234 1234"
                        class="tabular-nums"
                        value=number
                        on_value_change=move |typed: String| number.set(number_after(&typed))
                    />
                </Field>
                <Field class="gap-1.5">
                    <FieldLabel>"Expiry"</FieldLabel>
                    <Input
                        attr:inputmode="numeric"
                        attr:autocomplete="off"
                        attr:placeholder="MM / YY"
                        class="tabular-nums"
                        value=expiry
                        on_value_change=change_expiry
                    />
                </Field>
            </div>
            <ul
                aria-live="polite"
                class="bg-foreground/[0.03] flex flex-col gap-2.5 rounded-lg p-3"
            >
                {lines}
            </ul>
            <div class="flex flex-wrap items-center gap-1.5">
                <span class="text-muted-foreground me-1 text-xs">"Try"</span>
                {examples.collect_view()}
            </div>
        </Panel>
    }
}
