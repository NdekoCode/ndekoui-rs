use leptos::ev;
use leptos::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::parts::fields::{CUSTOMERS, Customer};

const WORD: &str = "text-primary-ink bg-primary/10 hover:bg-primary/15 focus-visible:ring-ring/40 data-popup-open:bg-primary/20 mx-0.5 inline-flex cursor-pointer items-center rounded-md px-1.5 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const SENTENCE: &str =
    "text-xl leading-10 font-medium text-pretty sm:text-2xl sm:leading-[2.75rem]";

const ANY_TOWN: &str = "any town";

const TOWNS: [&str; 5] = [
    ANY_TOWN,
    "Harbor Row",
    "Mill Bridge",
    "Pinecrest",
    "Saltmarsh",
];

const ANY_PLAN: &str = "with or without a plan";

const PLANS: [&str; 4] = [
    ANY_PLAN,
    "on a weekly plan",
    "on a monthly plan",
    "without a plan",
];

const VISITS: [(&str, u32); 4] = [
    ("this week", 7),
    ("this month", 31),
    ("this season", 92),
    ("at any time", u32::MAX),
];

const ORDERS: [(&str, u32); 4] = [
    ("at least once", 1),
    ("more than 10 times", 11),
    ("more than 30 times", 31),
    ("more than 100 times", 101),
];

#[derive(Clone, Debug, PartialEq)]
struct Phrase {
    plan: &'static str,
    town: &'static str,
    orders: &'static str,
    visit: &'static str,
}

impl Phrase {
    fn new() -> Self {
        Self {
            plan: PLANS[1],
            town: ANY_TOWN,
            orders: ORDERS[2].0,
            visit: VISITS[0].0,
        }
    }

    fn widest() -> Self {
        Self {
            plan: ANY_PLAN,
            town: ANY_TOWN,
            orders: ORDERS[0].0,
            visit: VISITS[3].0,
        }
    }

    fn accepts(&self, customer: &Customer) -> bool {
        let has_town = self.town == ANY_TOWN || self.town == customer.town;
        let has_plan = self.plan == ANY_PLAN || self.plan == plan_words_of(customer.plan);
        let has_orders = customer.orders >= limit_in(&ORDERS, self.orders);
        let has_visit = customer.last_visit <= limit_in(&VISITS, self.visit);
        [has_town, has_plan, has_orders, has_visit]
            .into_iter()
            .all(|holds| holds)
    }

    fn matching(&self) -> Vec<Customer> {
        let customers = CUSTOMERS.into_iter();
        customers
            .filter(|customer| self.accepts(customer))
            .collect()
    }
}

fn plan_words_of(plan: &str) -> &'static str {
    match plan {
        "Weekly" => PLANS[1],
        "Monthly" => PLANS[2],
        _ => PLANS[3],
    }
}

fn limit_in(choices: &[(&str, u32)], words: &str) -> u32 {
    let mut choices = choices.iter();
    let found = choices.find(|(label, _)| *label == words);
    found.map(|(_, limit)| *limit).unwrap_or_default()
}

fn labels_of(choices: &[(&'static str, u32)]) -> Vec<&'static str> {
    choices.iter().map(|(label, _)| *label).collect()
}

fn known_word(words: &[&'static str], wanted: &str) -> &'static str {
    let mut candidates = words.iter();
    let found = candidates.find(|word| **word == wanted);
    found.copied().unwrap_or_default()
}

#[component]
fn PhraseWord(
    label: String,
    #[prop(into)] value: Signal<String>,
    words: Vec<&'static str>,
    #[prop(into)] on_choose: Callback<&'static str>,
) -> impl IntoView {
    let words = RwSignal::new(words);
    let choose = move |next: String| on_choose.run(known_word(&words.read_untracked(), &next));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                class=WORD
                attr:aria-label=move || format!("{label}: {}", value.get())
            >
                {move || value.get()}
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuRadioGroup
                    value=Signal::derive(move || value.get())
                    on_value_change=choose
                >
                    <For each=move || words.read().clone() key=|word| *word let:word>
                        <DropdownMenuRadioItem value=word close_on_click=true>
                            {word}
                        </DropdownMenuRadioItem>
                    </For>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn QueryBuilder03() -> impl IntoView {
    let phrase = RwSignal::new(Phrase::new());
    view! {
        <section aria-label="Customers in a sentence" class="flex w-full max-w-2xl flex-col gap-6">
            <p class=SENTENCE>
                "Show me customers "
                <PhraseWord
                    label="Plan".to_string()
                    value=Signal::derive(move || phrase.read().plan.to_string())
                    words=PLANS.to_vec()
                    on_choose=move |next: &'static str| phrase.write().plan = next
                />
                " from "
                <PhraseWord
                    label="Town".to_string()
                    value=Signal::derive(move || phrase.read().town.to_string())
                    words=TOWNS.to_vec()
                    on_choose=move |next: &'static str| phrase.write().town = next
                />
                " who ordered "
                <PhraseWord
                    label="Orders".to_string()
                    value=Signal::derive(move || phrase.read().orders.to_string())
                    words=labels_of(&ORDERS)
                    on_choose=move |next: &'static str| phrase.write().orders = next
                />
                " and came by "
                <PhraseWord
                    label="Last visit".to_string()
                    value=Signal::derive(move || phrase.read().visit.to_string())
                    words=labels_of(&VISITS)
                    on_choose=move |next: &'static str| phrase.write().visit = next
                />
                "."
            </p>
            <div class="flex items-center justify-between gap-2">
                <p role="status" class="text-muted-foreground text-[13px] tabular-nums">
                    {move || count_of(phrase.read().matching().len(), "customer", None)}
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=Signal::derive(move || *phrase.read() == Phrase::widest())
                    on_click=move |_: ev::MouseEvent| phrase.set(Phrase::widest())
                >
                    "Show everyone"
                </Button>
            </div>
            <ul
                aria-label="Matching customers"
                class="grid min-h-40 content-start gap-2 sm:grid-cols-2"
            >
                <For
                    each=move || phrase.read().matching()
                    key=|customer| customer.name
                    let:customer
                >
                    <li
                        class="bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-98 starting:opacity-0 motion-reduce:transition-opacity"
                    >
                        <Avatar seed=customer.name class="size-8" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-[13px] font-medium">{customer.name}</span>
                            <span class="text-muted-foreground truncate text-xs">
                                {customer.town}
                            </span>
                        </div>
                    </li>
                </For>
                <Show when=move || phrase.read().matching().is_empty()>
                    <li class="text-muted-foreground py-10 text-center text-[13px] sm:col-span-2">
                        "Nobody fits this sentence. Change one of the words above."
                    </li>
                </Show>
            </ul>
        </section>
    }
}
