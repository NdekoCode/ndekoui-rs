use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{FACTS, FactId, HERO};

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

#[component]
pub fn FactPicker(
    picked: FactId,
    pressed: Option<FactId>,
    on_pick: EventHandler<FactId>,
) -> Element {
    let picked_values = vec![fact_id_text(picked).to_string()];
    let change = move |values: Vec<String>| {
        let next = values.first().cloned().unwrap_or_default();
        let next = fact_id_from_text(&next).filter(|next| is_fact_id(*next));
        if let Some(next) = next {
            on_pick.call(next);
        }
    };
    rsx! {
        ToggleGroup {
            aria_label: HERO.facts_label,
            value: picked_values,
            on_value_change: change,
            travel: true,
            indicator_class: PICKED_CARD,
            class: "grid w-full items-stretch gap-2 @3xl:grid-cols-3",
            for fact in FACTS.iter() {
                ToggleGroupItem {
                    key: "{fact_id_text(fact.id)}",
                    value: fact_id_text(fact.id),
                    class: cn(&[FACT_ITEM, pressed_quiet_of(pressed == Some(fact.id))]),
                    span { class: "text-foreground text-sm font-medium", "{fact.title}" }
                    span { class: "text-muted-foreground text-[13px] font-normal text-pretty",
                        "{fact.detail}"
                    }
                }
            }
        }
    }
}
