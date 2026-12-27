use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;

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

fn cargo_of(plan: Option<&Plan>) -> String {
    plan.map_or_else(String::new, |plan| plan.cargo.clone())
}

fn error_of(plan: Option<&Plan>) -> Option<String> {
    plan.and_then(|plan| plan.error.clone())
}

fn from_of(plan: Option<&Plan>) -> String {
    plan.map_or_else(String::new, |plan| PLACES[plan.from].name.to_string())
}

fn to_of(plan: Option<&Plan>) -> String {
    plan.map_or_else(String::new, |plan| PLACES[plan.to].name.to_string())
}

#[component]
fn PlanForm(fleet: RwSignal<Fleet>) -> impl IntoView {
    let cargo = Signal::derive(move || fleet.with(|fleet| cargo_of(fleet.plan.as_ref())));
    let error = Signal::derive(move || fleet.with(|fleet| error_of(fleet.plan.as_ref())));
    let from = Signal::derive(move || fleet.with(|fleet| from_of(fleet.plan.as_ref())));
    let to = Signal::derive(move || fleet.with(|fleet| to_of(fleet.plan.as_ref())));
    let has_error = move || error.get().is_some().to_string();
    let places = Signal::derive(place_choices);
    let change_cargo = Callback::new(move |text: String| {
        fleet.update(|fleet| fleet.change_plan_cargo(text));
    });
    let change_from = Callback::new(move |id: String| {
        fleet.update(|fleet| fleet.change_plan_from(&id));
    });
    let change_to = Callback::new(move |id: String| {
        fleet.update(|fleet| fleet.change_plan_to(&id));
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        fleet.update(Fleet::save_plan);
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            aria-label="New mission"
            class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3"
        >
            <Input
                attr:aria-label="Cargo"
                attr:aria-invalid=has_error
                attr:placeholder="What has to be carried"
                value=cargo
                on_value_change=change_cargo
            />
            <div class="grid grid-cols-2 gap-2">
                <ChoiceMenu
                    label="From"
                    value=from
                    choices=places
                    on_change=change_from
                    class="w-full"
                />
                <ChoiceMenu
                    label="To"
                    value=to
                    choices=places
                    on_change=change_to
                    class="w-full"
                />
            </div>
            <ErrorPresence error=error />
            <div class="flex justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| fleet.update(Fleet::drop_plan)
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm>
                    "Add mission"
                </Button>
            </div>
        </form>
    }
}

#[component]
fn MissionItem(
    row: MissionRow,
    #[prop(into)] is_blocked: Signal<bool>,
    on_send: Callback<u32>,
) -> impl IntoView {
    let id = row.id;
    let label = format!("Send the nearest vehicle for {}", row.cargo);
    let action = row.is_waiting.then(|| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=is_blocked
                attr:aria-label=label
                on_click=move |_| on_send.run(id)
            >
                "Send nearest"
            </Button>
        }
    });
    view! {
        <li class=cn(&[ROW, row_look_of(row.is_done)])>
            <div class="flex min-w-0 flex-1 flex-col leading-snug">
                <span class="truncate text-[13px] font-medium">{row.cargo}</span>
                <span class="text-muted-foreground truncate text-xs">{row.route}</span>
                <span class="text-muted-foreground truncate text-xs">{row.line}</span>
            </div>
            {action}
        </li>
    }
}

#[component]
pub fn Missions(fleet: RwSignal<Fleet>) -> impl IntoView {
    let rows = Memo::new(move |_| fleet.with(Fleet::mission_rows));
    let is_blocked = Signal::derive(move || !fleet.with(Fleet::has_ready));
    let is_planning = Memo::new(move |_| fleet.with(|fleet| fleet.plan.is_some()));
    let send = Callback::new(move |id: u32| fleet.update(|fleet| fleet.send_nearest(id)));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| {
                view! { <MissionItem row=row is_blocked=is_blocked on_send=send /> }
            })
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-2">
            <Show when=move || is_planning.get()>
                <PlanForm fleet=fleet />
            </Show>
            <Show when=move || !is_planning.get()>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-plan-open="true"
                    on_click=move |_| fleet.update(Fleet::start_plan)
                >
                    <PlusIcon />
                    "New mission"
                </Button>
            </Show>
            <Show when=move || is_blocked.get()>
                <p class="text-muted-foreground px-1 text-xs">
                    "No vehicle is ready. Wait for one to finish or charge."
                </p>
            </Show>
            <ul class="flex flex-col gap-1.5">{items}</ul>
        </div>
    }
}
