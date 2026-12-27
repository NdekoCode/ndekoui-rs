use leptos::prelude::*;
use ndekoui_leptos::icons::TriangleAlertIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{AlertRow, Fleet};
use super::parts::EmptyList;

#[component]
fn AlertItem(
    row: AlertRow,
    on_locate: Callback<u32>,
    on_acknowledge: Callback<u32>,
) -> impl IntoView {
    let id = row.id;
    let vehicle = row.vehicle;
    let label = format!("Show {}", row.name);
    let state = if row.is_read {
        view! { <span class="text-muted-foreground text-xs">"Acknowledged"</span> }.into_any()
    } else {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=move |_| on_acknowledge.run(id)
            >
                "Acknowledge"
            </Button>
        }
        .into_any()
    };
    view! {
        <li class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
            <div class="flex gap-2.5">
                <TriangleAlertIcon class="text-warning-foreground mt-0.5 size-4 shrink-0" />
                <div class="flex min-w-0 flex-col leading-snug">
                    <span class="text-[13px] font-medium">{row.name}</span>
                    <span class="text-muted-foreground text-xs text-pretty">{row.text}</span>
                </div>
            </div>
            <div class="flex items-center gap-2 ps-6.5">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:aria-label=label
                    on_click=move |_| on_locate.run(vehicle)
                >
                    "Show vehicle"
                </Button>
                {state}
            </div>
        </li>
    }
}

#[component]
pub fn Alerts(fleet: RwSignal<Fleet>) -> impl IntoView {
    let rows = Memo::new(move |_| fleet.with(Fleet::alert_rows));
    let show_fleet = Callback::new(move |()| fleet.update(|fleet| fleet.show_panel("fleet")));
    let locate = Callback::new(move |id: u32| fleet.update(|fleet| fleet.selected = Some(id)));
    let acknowledge = Callback::new(move |id: u32| fleet.update(|fleet| fleet.acknowledge(id)));
    move || {
        let shown = rows.get();
        if shown.is_empty() {
            return view! {
                <EmptyList
                    title="No alert"
                    line="A blocked vehicle or a low battery shows up here."
                    action="See the fleet"
                    on_action=show_fleet
                />
            }
            .into_any();
        }
        let items = shown
            .into_iter()
            .map(|row| {
                view! { <AlertItem row=row on_locate=locate on_acknowledge=acknowledge /> }
            })
            .collect_view();
        view! { <ul class="flex flex-col gap-1.5">{items}</ul> }.into_any()
    }
}
