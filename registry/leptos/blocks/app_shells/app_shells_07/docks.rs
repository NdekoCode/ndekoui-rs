use leptos::prelude::*;
use ndekoui_leptos::icons::{MapPinIcon, SearchIcon, TimerIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarVariant,
};

use super::model::{City, Dock, NEEDS, Need, supply_text_of};

fn need_segments() -> Vec<Segment> {
    let needs = NEEDS.iter();
    let segments = needs.map(|need| Segment::new(need.label(), need.label()));
    segments.collect()
}

fn hold_variant_of(is_held: bool) -> ButtonVariant {
    if is_held {
        return ButtonVariant::Outline;
    }
    ButtonVariant::default()
}

fn hold_label_of(is_held: bool) -> &'static str {
    if is_held {
        return "Let the bike go";
    }
    "Hold a bike"
}

#[component]
fn DockCard(dock: Dock, city: RwSignal<City>) -> impl IntoView {
    let is_held = Memo::new(move |_| city.with(|city| city.held == Some(dock.id)));
    let current = Memo::new(move |_| {
        let selected = city.with(City::selected_dock);
        selected.unwrap_or(dock)
    });
    let supply = move || supply_text_of(&current.get());
    let variant = Signal::derive(move || hold_variant_of(is_held.get()));
    let cannot_press = Signal::derive(move || {
        let is_empty = current.get().bikes == 0;
        is_empty && !is_held.get()
    });
    let press = move |_| {
        if is_held.get_untracked() {
            city.update(City::let_go);
            return;
        }
        city.update(|city| city.hold(dock.id));
    };
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3">
            <div class="min-w-0">
                <p class="truncate text-sm font-medium">{dock.name}</p>
                <p class="text-muted-foreground truncate text-xs">{dock.street}</p>
                <p class="mt-1 text-[13px] tabular-nums">{supply}</p>
            </div>
            <Button variant=variant disabled=cannot_press on_click=press>
                {move || hold_label_of(is_held.get())}
            </Button>
        </div>
    }
}

#[component]
fn HeldNote(dock: Dock, city: RwSignal<City>) -> impl IntoView {
    view! {
        <div class="bg-primary/10 text-primary-ink flex items-center gap-2 rounded-lg py-1.5 pr-1.5 pl-3 text-xs font-medium transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <TimerIcon class="size-4 shrink-0" />
            <span class="min-w-0 flex-1">"Held at " {dock.name} " for 10 minutes"</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Let the bike go"
                on_click=move |_| city.update(City::let_go)
            >
                <XIcon />
            </Button>
        </div>
    }
}

#[component]
pub fn DocksSidebar(city: RwSignal<City>) -> impl IntoView {
    let docks = Memo::new(move |_| city.with(City::shown));
    let has_no_dock = move || docks.with(Vec::is_empty);
    let selected = Memo::new(move |_| city.with(City::selected_dock));
    let held = Memo::new(move |_| city.with(City::held_dock));
    let need = Signal::derive(move || city.with(|city| city.need.label().to_string()));
    let query = Signal::derive(move || city.with(|city| city.query.clone()));
    let segments = Signal::derive(need_segments);
    let change_need = move |label: String| {
        city.update(|city| city.need = Need::named(&label));
    };
    let held_note = move || {
        let dock = held.get();
        dock.map(|dock| {
            view! {
                <SidebarFooter>
                    <HeldNote dock=dock city=city />
                </SidebarFooter>
            }
        })
    };
    let rows = move || {
        let docks = docks.get().into_iter();
        docks
            .map(|dock| {
                let is_active =
                    Signal::derive(move || city.with(|city| city.selected == Some(dock.id)));
                view! {
                    <SidebarMenuItem>
                        <SidebarMenuButton
                            is_active=is_active
                            on_click=move |_| city.update(|city| city.select(dock.id))
                        >
                            <MapPinIcon />
                            <span class="min-w-0 flex-1 truncate">{dock.name}</span>
                        </SidebarMenuButton>
                        <SidebarMenuBadge>{dock.bikes}</SidebarMenuBadge>
                    </SidebarMenuItem>
                }
            })
            .collect_view()
    };
    view! {
        <Sidebar variant=SidebarVariant::Floating label="Docks" width="18rem">
            <SidebarHeader class="p-3">
                <p class="text-sm font-semibold">"City bikes"</p>
                <div class="relative">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Search a dock"
                        attr:placeholder="Search a dock"
                        value=query
                        on_value_change=move |text: String| city.update(|city| city.query = text)
                        class="pl-8"
                    />
                </div>
                <Segments
                    label="What you need"
                    value=need
                    segments=segments
                    on_value_change=change_need
                />
                <For each=move || selected.get() key=|dock| dock.id let:dock>
                    <DockCard dock=dock city=city />
                </For>
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <Show when=has_no_dock>
                        <EmptyState
                            title="No dock matches"
                            description="Try another name, or show all docks."
                        />
                    </Show>
                    <SidebarMenu>{rows}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
            {held_note}
        </Sidebar>
    }
}
