use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Fleet, MissionRow, VehicleView};
use super::parts::{BatteryMeter, StatusBadge};

#[component]
fn Fact(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="flex justify-between gap-3 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="truncate font-medium tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn Offer(id: u32, row: MissionRow, fleet: RwSignal<Fleet>) -> impl IntoView {
    let mission = row.id;
    let label = format!("Send for {}", row.cargo);
    view! {
        <li class="flex items-center gap-2">
            <span class="flex min-w-0 flex-1 flex-col leading-tight">
                <span class="truncate text-[13px]">{row.cargo}</span>
                <span class="text-muted-foreground truncate text-xs">{row.route}</span>
            </span>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-label=label
                on_click=move |_| fleet.update(|fleet| fleet.send(id, mission))
            >
                "Send"
            </Button>
        </li>
    }
}

#[component]
fn Offers(id: u32, fleet: RwSignal<Fleet>) -> impl IntoView {
    let rows = Memo::new(move |_| fleet.with(Fleet::waiting_rows));
    move || {
        let shown = rows.get();
        if shown.is_empty() {
            return view! {
                <p class="text-muted-foreground text-xs">"No mission is waiting."</p>
            }
            .into_any();
        }
        let items = shown
            .into_iter()
            .map(|row| view! { <Offer id=id row=row fleet=fleet /> })
            .collect_view();
        view! {
            <section class="flex flex-col gap-1.5">
                <h3 class="text-[13px] font-medium">"Give it a mission"</h3>
                <ul class="flex flex-col gap-1">{items}</ul>
            </section>
        }
        .into_any()
    }
}

#[component]
pub fn Detail(vehicle: VehicleView, fleet: RwSignal<Fleet>) -> impl IntoView {
    let id = vehicle.id;
    let cannot_hold = !vehicle.can_hold;
    let cannot_return = !vehicle.can_return;
    let offers = vehicle
        .can_take
        .then(|| view! { <Offers id=id fleet=fleet /> });
    let motion = if vehicle.is_stopped {
        view! {
            <Button
                size=ButtonSize::Sm
                on_click=move |_| fleet.update(|fleet| fleet.resume(id))
            >
                "Resume"
            </Button>
        }
        .into_any()
    } else {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                disabled=cannot_hold
                on_click=move |_| fleet.update(|fleet| fleet.hold(id))
            >
                "Hold"
            </Button>
        }
        .into_any()
    };
    view! {
        <div class="flex flex-col gap-4 p-4">
            <div class="flex items-start gap-2">
                <div class="flex min-w-0 flex-1 flex-col">
                    <h2 class="truncate text-sm font-semibold">{vehicle.name}</h2>
                    <p class="text-muted-foreground text-xs">{vehicle.kind} " " {id}</p>
                </div>
                <StatusBadge status=vehicle.status />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close the vehicle"
                    on_click=move |_| fleet.update(|fleet| fleet.selected = None)
                    class="-me-1.5 -mt-1.5"
                >
                    <XIcon />
                </Button>
            </div>
            <dl class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                <div class="flex items-center justify-between gap-3 text-[13px]">
                    <dt class="text-muted-foreground">"Battery"</dt>
                    <dd>
                        <BatteryMeter battery=vehicle.battery />
                    </dd>
                </div>
                <Fact label="Mission" value=vehicle.mission />
                <Fact label="To next stop" value=vehicle.left />
            </dl>
            <div class="grid grid-cols-2 gap-2">
                {motion}
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=cannot_return
                    on_click=move |_| fleet.update(|fleet| fleet.recall(id))
                >
                    "Return to dock"
                </Button>
            </div>
            {offers}
        </div>
    }
}
