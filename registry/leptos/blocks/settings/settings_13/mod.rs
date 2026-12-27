pub mod accounts;
pub mod dialogs;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{PlugIcon, SearchIcon};

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::accounts::AccountRow;
use self::dialogs::{ConsentDialog, DisconnectDialog};
use self::model::{ALL, Hub, KINDS, Service};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CONNECT_MS: u64 = 1_000;

fn kind_segments() -> Vec<Segment> {
    let kinds = KINDS.into_iter();
    let mut segments: Vec<Segment> = kinds
        .map(|kind| Segment::new(kind.label(), kind.label()))
        .collect();
    segments.insert(0, Segment::new(ALL, ALL));
    segments
}

#[component]
fn OfferRow(service: &'static Service, hub: RwSignal<Hub>) -> impl IntoView {
    view! {
        <li class="bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3">
            <BrandTile brand=service.brand />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{service.name}</p>
                <p class="text-muted-foreground text-xs text-pretty">{service.hint}</p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-label=format!("Connect {}", service.name)
                on_click=move |_| hub.update(|hub| hub.ask(service.name))
            >
                "Connect"
            </Button>
        </li>
    }
}

#[component]
fn Offers(hub: RwSignal<Hub>) -> impl IntoView {
    let offered = Memo::new(move |_| hub.with(Hub::offered));
    let has_offers = move || offered.with(|offered| !offered.is_empty());
    let query = Signal::derive(move || hub.with(|hub| hub.query.clone()));
    let kind = Signal::derive(move || hub.with(|hub| hub.kind.clone()));
    let segments = Signal::derive(kind_segments);
    let rows = move || {
        let offered = offered.get().into_iter();
        offered
            .map(|service| view! { <OfferRow service=service hub=hub /> })
            .collect_view()
    };
    let empty = move || {
        view! {
            <EmptyState
                title="Nothing left to add here"
                description="Every service that matches is connected, or the name is different."
            >
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| hub.update(Hub::clear)
                >
                    "Show every service"
                </Button>
            </EmptyState>
        }
    };
    view! {
        <section class=cn(&[CARD, "flex flex-col gap-4"])>
            <h2 class="text-sm font-medium">"Add a service"</h2>
            <div class="flex flex-col gap-2 @xl:flex-row">
                <div class="relative min-w-0 flex-1">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Search a service"
                        attr:placeholder="Search a service"
                        value=query
                        on_value_change=move |text: String| hub.update(|hub| hub.query = text)
                        class="pl-8"
                    />
                </div>
                <Segments
                    label="Kind of service"
                    value=kind
                    segments=segments
                    on_value_change=move |label: String| hub.update(|hub| hub.kind = label)
                />
            </div>
            <Show when=has_offers fallback=empty>
                <ul class="grid gap-2 @2xl:grid-cols-2">{rows}</ul>
            </Show>
        </section>
    }
}

#[component]
pub fn Settings13() -> impl IntoView {
    let hub = RwSignal::new(Hub::new());
    let is_working = Memo::new(move |_| hub.with(|hub| hub.working.is_some()));
    Effect::new(move |_| {
        if !is_working.get() {
            return;
        }
        let timer = start_timeout(move || hub.update(Hub::finish), CONNECT_MS);
        on_cleanup(move || timer.clear());
    });
    let accounts = Memo::new(move |_| hub.with(Hub::accounts));
    let is_empty = move || accounts.with(Vec::is_empty);
    let message = Signal::derive(move || hub.with(|hub| hub.spoken.clone()));
    let rows = move || {
        let accounts = accounts.get().into_iter();
        accounts
            .map(|account| view! { <AccountRow account=account hub=hub /> })
            .collect_view()
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <div class="mx-auto flex max-w-3xl flex-col gap-5">
                <header>
                    <h1 class="text-xl font-semibold">"Integrations"</h1>
                    <p class="text-muted-foreground text-[13px]">
                        "The services Loom talks to, and what each one may do."
                    </p>
                </header>
                <section class=CARD>
                    <h2 class="text-sm font-medium">"Connected accounts"</h2>
                    <Show when=is_empty>
                        <EmptyState
                            icon=|| view! { <PlugIcon /> }
                            title="Nothing is connected"
                            description="Pick a service below to start."
                        />
                    </Show>
                    <ul class="mt-1 flex flex-col">{rows}</ul>
                </section>
                <Offers hub=hub />
            </div>
            <ConsentDialog hub=hub />
            <DisconnectDialog hub=hub />
            <LiveRegion message=message />
        </div>
    }
}
