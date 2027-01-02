use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{FACTS, Fact, FactId, HERO};

const PICKED_CARD: &str = "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.06]";

const FACT_ITEM: &str = "bg-foreground/[0.03] h-auto flex-col items-start justify-start gap-1 rounded-xl px-4 py-3.5 text-start whitespace-normal";

fn is_fact_id(value: FactId) -> bool {
    FACTS.iter().any(|fact| fact.id == value)
}

fn fact_id_text(fact_id: FactId) -> &'static str {
    match fact_id {
        FactId::Laptops => "laptops",
        FactId::Hourly => "hourly",
        FactId::Restore => "restore",
    }
}

fn fact_id_from_text(text: &str) -> Option<FactId> {
    match text {
        "laptops" => Some(FactId::Laptops),
        "hourly" => Some(FactId::Hourly),
        "restore" => Some(FactId::Restore),
        _ => None,
    }
}

fn fact_of(fact: &'static Fact, pressed: Signal<Option<FactId>>) -> impl IntoView + use<> {
    let value = fact_id_text(fact.id);
    let class =
        Signal::derive(move || cn(&[FACT_ITEM, pressed_quiet_of(pressed.get() == Some(fact.id))]));
    let text = fact.title;
    let text_2 = fact.detail;
    view! {
        <ToggleGroupItem value=value class=class>
            <span class="text-foreground text-sm font-medium">{text}</span>
            <span class="text-muted-foreground text-[13px] font-normal text-pretty">{text_2}</span>
        </ToggleGroupItem>
    }
}

#[component]
pub fn FactPicker(
    picked: Signal<FactId>,
    pressed: Signal<Option<FactId>>,
    #[prop(into)] on_pick: Callback<FactId>,
) -> impl IntoView {
    let picked_values = move || vec![fact_id_text(picked.get()).to_string()];
    let facts = {
        move || {
            let facts = FACTS.iter().map(|entry| fact_of(entry, pressed));
            facts.collect_view()
        }
    };
    let aria_label = HERO.facts_label;
    let value = Signal::derive(picked_values);
    let change = move |values: Vec<String>| {
        let next = values.first().cloned().unwrap_or_default();
        let next = fact_id_from_text(&next).filter(|next| is_fact_id(*next));
        if let Some(next) = next {
            on_pick.run(next);
        }
    };
    view! {
        <ToggleGroup
            attr:aria-label=aria_label
            value=value
            on_value_change=change
            travel=true
            indicator_class=PICKED_CARD
            class="grid w-full items-stretch gap-2 @3xl:grid-cols-3"
        >
            {facts}
        </ToggleGroup>
    }
}
