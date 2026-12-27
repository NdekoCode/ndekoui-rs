use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::data::PLACES;
use super::model::{Fleet, MissionRow, Plan};

const ROW: &str = "bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3 transition-colors duration-200 motion-reduce:transition-none";

fn row_look_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground";
    }
    "text-foreground"
}

fn place_choices() -> Vec<Choice> {
    let places = PLACES.iter().skip(1);
    let choices = places.map(|place| Choice::new(place.name, place.name));
    choices.collect()
}

#[component]
fn PlanForm(plan: Plan, fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let has_error = plan.error.is_some();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        fleet.write().save_plan();
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            "aria-label": "New mission",
            class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
            Input {
                aria_label: "Cargo",
                aria_invalid: "{has_error}",
                placeholder: "What has to be carried",
                value: plan.cargo,
                on_value_change: move |text: String| fleet.write().change_plan_cargo(text),
            }
            div { class: "grid grid-cols-2 gap-2",
                ChoiceMenu {
                    label: "From",
                    value: PLACES[plan.from].name,
                    choices: place_choices(),
                    on_change: move |id: String| fleet.write().change_plan_from(&id),
                    class: "w-full",
                }
                ChoiceMenu {
                    label: "To",
                    value: PLACES[plan.to].name,
                    choices: place_choices(),
                    on_change: move |id: String| fleet.write().change_plan_to(&id),
                    class: "w-full",
                }
            }
            ErrorPresence { error: plan.error }
            div { class: "flex justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| fleet.write().drop_plan(),
                    "Cancel"
                }
                Button { r#type: "submit", size: ButtonSize::Sm, "Add mission" }
            }
        }
    }
}

#[component]
fn MissionItem(row: MissionRow, can_send: bool, on_send: EventHandler<u32>) -> Element {
    let id = row.id;
    rsx! {
        li { class: cn(&[ROW, row_look_of(row.is_done)]),
            div { class: "flex min-w-0 flex-1 flex-col leading-snug",
                span { class: "truncate text-[13px] font-medium", "{row.cargo}" }
                span { class: "text-muted-foreground truncate text-xs", "{row.route}" }
                span { class: "text-muted-foreground truncate text-xs", "{row.line}" }
            }
            if row.is_waiting {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !can_send,
                    aria_label: "Send the nearest vehicle for {row.cargo}",
                    onclick: move |_| on_send.call(id),
                    "Send nearest"
                }
            }
        }
    }
}

#[component]
pub fn Missions(fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let rows = fleet.read().mission_rows();
    let can_send = fleet.read().has_ready();
    let plan = fleet.read().plan.clone();
    let is_planning = plan.is_some();
    rsx! {
        div { class: "flex flex-col gap-2",
            if let Some(plan) = plan {
                PlanForm { plan, fleet }
            }
            if !is_planning {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "data-plan-open": "true",
                    onclick: move |_| fleet.write().start_plan(),
                    PlusIcon {}
                    "New mission"
                }
            }
            if !can_send {
                p { class: "text-muted-foreground px-1 text-xs", "No vehicle is ready. Wait for one to finish or charge." }
            }
            ul { class: "flex flex-col gap-1.5",
                for row in rows {
                    MissionItem {
                        key: "{row.id}",
                        row,
                        can_send,
                        on_send: move |id: u32| fleet.write().send_nearest(id),
                    }
                }
            }
        }
    }
}
