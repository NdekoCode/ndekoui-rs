use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon, RouteIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{HINT, PanelCard, WELL};

const LONG_FROM: usize = 160;

const FALLBACK: &str = "Alder Small";

const MODELS: [&str; 4] = ["Alder Large", "Alder Small", "Birch Mini", "Cedar Pro"];

const SAMPLES: [(&str, &str); 4] = [
    ("Short question", "When do you open on Sunday?"),
    (
        "Code",
        "Why does this fail? fn main() { let total = sum(items); }",
    ),
    (
        "Personal data",
        "Please update my address, my card ends in 4242 and my email is mara@halden.example",
    ),
    (
        "Long text",
        "Here are the minutes of the meeting. We looked at the budget of the spring season, then at the two rooms that need new lights, and we agreed that the garden stays open during the works. Please turn this into five points for the team.",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Test {
    Private,
    Code,
    Long,
    Brief,
}

#[derive(Clone, Copy, PartialEq)]
struct Rule {
    test: Test,
    model: &'static str,
    is_on: bool,
}

const START_RULES: [Rule; 4] = [
    Rule {
        test: Test::Private,
        model: "Cedar Pro",
        is_on: true,
    },
    Rule {
        test: Test::Code,
        model: "Alder Large",
        is_on: true,
    },
    Rule {
        test: Test::Long,
        model: "Alder Large",
        is_on: true,
    },
    Rule {
        test: Test::Brief,
        model: "Birch Mini",
        is_on: true,
    },
];

fn label_of(test: Test) -> &'static str {
    match test {
        Test::Private => "Holds personal data",
        Test::Code => "Holds code",
        Test::Long => "Is longer than 160 letters",
        Test::Brief => "Is shorter than 40 letters",
    }
}

fn key_of(test: Test) -> &'static str {
    match test {
        Test::Private => "private",
        Test::Code => "code",
        Test::Long => "long",
        Test::Brief => "brief",
    }
}

fn matches(test: Test, request: &str) -> bool {
    let length = request.chars().count();
    match test {
        Test::Private => {
            let has_email = request.contains('@');
            let has_card = request.to_lowercase().contains("card");
            has_email || has_card
        }
        Test::Code => {
            let has_braces = request.contains('{');
            let has_call = request.contains("()");
            has_braces || has_call
        }
        Test::Long => length > LONG_FROM,
        Test::Brief => length < 40,
    }
}

fn winner_of(rules: &[Rule], request: &str) -> Option<usize> {
    if request.trim().is_empty() {
        return None;
    }
    rules
        .iter()
        .position(|rule| rule.is_on && matches(rule.test, request))
}

fn route_of(rules: &[Rule], request: &str) -> String {
    if request.trim().is_empty() {
        return "Write a request to see where it goes.".to_string();
    }
    match winner_of(rules, request) {
        Some(index) => {
            let number = index + 1;
            format!("Rule {number} sends it to {}", rules[index].model)
        }
        None => format!("No rule applies, it goes to {FALLBACK}"),
    }
}

fn verdict_of(position: usize, winner: Option<usize>, rule: &Rule, request: &str) -> &'static str {
    if !rule.is_on {
        return "Off";
    }
    if winner == Some(position) {
        return "Takes it";
    }
    let is_after = winner.is_some_and(|winner| position > winner);
    if is_after {
        return "Not reached";
    }
    if request.trim().is_empty() {
        return "Waiting";
    }
    "Does not apply"
}

fn verdict_variant_of(verdict: &str) -> BadgeVariant {
    if verdict == "Takes it" {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn row_class_of(is_winner: bool, is_on: bool) -> String {
    let base = "grid grid-cols-[1.25rem_minmax(0,1fr)_auto] items-center gap-x-2.5 gap-y-2 p-3 transition-[background-color,opacity] duration-200";
    if is_winner {
        return cn(&[WELL, base, "bg-success/10"]);
    }
    if !is_on {
        return cn(&[WELL, base, "opacity-60"]);
    }
    cn(&[WELL, base])
}

fn moved(rules: &[Rule], position: usize, is_up: bool) -> Vec<Rule> {
    let mut next = rules.to_vec();
    let last = next.len() - 1;
    let target = match is_up {
        true => position.saturating_sub(1),
        false => (position + 1).min(last),
    };
    next.swap(position, target);
    next
}

fn known_model_of(name: &str) -> &'static str {
    let found = MODELS.iter().find(|model| **model == name);
    found.copied().unwrap_or(FALLBACK)
}

#[component]
fn RuleRow(rule: Rule, rules: RwSignal<Vec<Rule>>, request: RwSignal<String>) -> impl IntoView {
    let test = rule.test;
    let position = Memo::new(move |_| {
        rules.with(|current| {
            let found = current.iter().position(|entry| entry.test == test);
            found.unwrap_or_default()
        })
    });
    let current = Memo::new(move |_| rules.with(|entries| entries[position.get()]));
    let winner =
        Memo::new(move |_| rules.with(|entries| request.with(|text| winner_of(entries, text))));
    let is_on = Signal::derive(move || current.get().is_on);
    let is_first = Signal::derive(move || position.get() == 0);
    let is_last = Signal::derive(move || position.get() + 1 == rules.with(Vec::len));
    let picked = Signal::derive(move || Some(current.get().model.to_string()));
    let verdict =
        move || request.with(|text| verdict_of(position.get(), winner.get(), &current.get(), text));
    let variant = Signal::derive(move || verdict_variant_of(verdict()));
    let row_class = move || {
        let is_winner = winner.get() == Some(position.get());
        row_class_of(is_winner, is_on.get())
    };
    let change_on = move |next: bool| {
        let index = position.get_untracked();
        rules.update(|entries| entries[index].is_on = next);
    };
    let change_model = move |next: Option<String>| {
        let name = next.unwrap_or_default();
        let index = position.get_untracked();
        rules.update(|entries| entries[index].model = known_model_of(&name));
    };
    let move_up = move |_: ev::MouseEvent| {
        let index = position.get_untracked();
        let next = rules.with_untracked(|entries| moved(entries, index, true));
        rules.set(next);
    };
    let move_down = move |_: ev::MouseEvent| {
        let index = position.get_untracked();
        let next = rules.with_untracked(|entries| moved(entries, index, false));
        rules.set(next);
    };
    let options = move || {
        let options = MODELS
            .iter()
            .map(|model| view! { <SelectItem value=*model>{*model}</SelectItem> });
        options.collect_view()
    };
    view! {
        <li class=row_class>
            <span class="text-muted-foreground text-xs tabular-nums">
                {move || position.get() + 1}
            </span>
            <div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                <span class="text-[13px] font-medium">{label_of(test)}</span>
                <Badge variant=variant>{verdict}</Badge>
            </div>
            <Switch
                checked=is_on
                attr:aria-label=format!("Use the rule {}", label_of(test))
                on_checked_change=change_on
            />
            <div class="col-span-2 col-start-2 flex items-center gap-1">
                <RouteIcon class="text-muted-foreground size-3.5" />
                <Select value=picked on_value_change=change_model>
                    <SelectTrigger
                        attr:aria-label="Model for this rule"
                        class="bg-card me-auto w-40"
                    >
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{options}</SelectContent>
                </Select>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    disabled=is_first
                    focusable_when_disabled=true
                    attr:aria-label="Read this rule earlier"
                    on_click=move_up
                >
                    <ArrowUpIcon />
                </Button>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    disabled=is_last
                    focusable_when_disabled=true
                    attr:aria-label="Read this rule later"
                    on_click=move_down
                >
                    <ArrowDownIcon />
                </Button>
            </div>
        </li>
    }
}

#[component]
pub fn AiStudio16() -> impl IntoView {
    let rules = RwSignal::new(START_RULES.to_vec());
    let request = RwSignal::new(SAMPLES[1].1.to_string());
    let change_request = move |next: String| request.set(next);
    let samples = SAMPLES.into_iter().map(move |(label, sample)| {
        let choose = move |_: ev::MouseEvent| request.set(sample.to_string());
        view! {
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=choose>
                {label}
            </Button>
        }
    });

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Model router"
            hint="Rules are read from the top. The first that applies takes the request."
            note="Fictional models. The tests are simple checks on the text."
        >
            <div class="flex flex-col gap-2">
                <div class="flex flex-wrap gap-1.5">{samples.collect_view()}</div>
                <Textarea
                    value=request
                    attr:aria-label="Request to route"
                    attr:placeholder="Write a request"
                    on_value_change=change_request
                />
            </div>
            <ol class="flex flex-col gap-1.5">
                <For each=move || rules.get() key=|rule| key_of(rule.test) let:rule>
                    <RuleRow rule=rule rules=rules request=request />
                </For>
            </ol>
            <p aria-live="polite" class="text-[13px] font-medium">
                {move || rules.with(|entries| request.with(|text| route_of(entries, text)))}
            </p>
            <p class=HINT>{format!("Everything else goes to {FALLBACK}.")}</p>
        </PanelCard>
    }
}
