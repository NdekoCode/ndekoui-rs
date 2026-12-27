use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, TriangleAlertIcon, UnlinkIcon};

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::model::{Account, Health, Hub, service_named};

const CHEVRON: &str = "transition-transform duration-200 motion-reduce:transition-none";

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide the details of";
    }
    "Show the details of"
}

fn state_line_of(account: &Account) -> AnyView {
    if account.health == Health::Working {
        return view! {
            <p class="text-muted-foreground truncate text-xs">{account.synced}</p>
        }
        .into_any();
    }
    view! {
        <p class="text-warning-foreground flex items-center gap-1 text-xs">
            <TriangleAlertIcon class="size-3.5 shrink-0" />
            {account.synced}
        </p>
    }
    .into_any()
}

#[component]
pub fn AccountRow(account: Account, hub: RwSignal<Hub>) -> impl IntoView {
    let name = account.name;
    let service = service_named(name);
    let is_open = Signal::derive(move || hub.with(|hub| hub.opened == Some(name)));
    let is_broken = account.health == Health::Broken;
    let state_line = state_line_of(&account);
    let renew = is_broken.then(|| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| hub.update(|hub| hub.ask(name))
            >
                "Renew access"
            </Button>
        }
    });
    let rights = service
        .rights
        .iter()
        .map(|right| {
            view! {
                <li class="flex items-center gap-2 text-[13px]">
                    <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                    {*right}
                </li>
            }
        })
        .collect_view();
    let chevron = Signal::derive(move || cn(&[CHEVRON, turn_of(is_open.get())]));
    view! {
        <li class="flex flex-col py-2">
            <div class="flex items-center gap-3">
                <BrandTile brand=service.brand />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{name}</p>
                    {state_line}
                </div>
                {renew}
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-expanded=move || is_open.get().to_string()
                    attr:aria-label=move || format!("{} {name}", detail_label_of(is_open.get()))
                    on_click=move |_| hub.update(|hub| hub.toggle_open(name))
                >
                    <ChevronDownIcon class=chevron />
                </Button>
            </div>
            <Fold open=is_open>
                <div class="flex flex-col gap-3 pt-3 pb-1 pl-12">
                    <p class="text-muted-foreground text-xs">
                        "Connected as " {account.owner} ". It can:"
                    </p>
                    <ul class="flex flex-col gap-1.5">{rights}</ul>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        class="text-destructive-ink self-start"
                        on_click=move |_| hub.update(|hub| hub.ask_to_leave(name))
                    >
                        <UnlinkIcon />
                        "Disconnect"
                    </Button>
                </div>
            </Fold>
        </li>
    }
}
