use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::navigation_menu::{
    NavigationMenuItem, NavigationMenuLink, NavigationMenuPopup, NavigationMenuPortal,
    NavigationMenuPositioner, NavigationMenuRoot, NavigationMenuViewport, Sides,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::library_card::{LIBRARY_CARD, LibraryCardBody};
use super::navigation::{
    GUIDE_SECTIONS, LIBRARY_KEY, LIBRARY_SECTIONS, LibrarySection, SectionLink, is_current_section,
    is_in_library, lit_key_of,
};
use crate::components::ui::navigation_menu::{
    NavigationMenuContent, NavigationMenuList, NavigationMenuTrigger, OpenChangeReason,
};

const PANEL_TIMING: &str = "--duration: 0.25s; --easing: var(--ease-out-strong);";

const PANEL_GAP: f64 = 10.0;

const PANEL_MARGIN: f64 = 16.0;

const POSITIONER: &str = "z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) before:absolute before:inset-x-0 before:-top-2.5 before:h-2.5 before:content-['']";

const POPUP: &str = "surface-raised relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) overflow-hidden rounded-xl transition-[opacity,scale] duration-(--duration) ease-(--easing) outline-none data-ending-style:scale-95 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0";

const BAR_LINK: &str = "text-muted-foreground data-active:text-foreground hover:text-foreground focus-visible:ring-ring/25 relative flex h-8 items-center rounded-full px-3 text-[13px] font-medium transition-colors outline-none focus-visible:ring-[3px]";

const BAR_TRIGGER: &str =
    "relative rounded-full hover:bg-transparent data-popup-open:bg-transparent";

const PILL_TRAVEL: Transition = Transition::spring(0.3, 0.0);

fn travel_transition_of(prefers_reduced_motion: bool) -> Transition {
    if prefers_reduced_motion {
        return Transition::Instant;
    }
    PILL_TRAVEL
}

fn trigger_class_of(is_current: bool) -> String {
    let mut ink = "";
    if is_current {
        ink = "text-foreground";
    }
    cn(&[BAR_TRIGGER, ink])
}

#[component]
fn HoverPill(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let pill = use_travel(travel, transition);
    view! {
        <span
            node_ref=pill.node()
            aria-hidden="true"
            class="bg-foreground/[0.06] absolute inset-0 rounded-full"
        ></span>
    }
}

#[derive(Clone, Copy)]
struct BarLight {
    hovered: RwSignal<Option<&'static str>>,
    lit_key: Memo<Option<&'static str>>,
    visit: RwSignal<u32>,
    travel: TravelGroup,
    transition: Signal<Transition>,
}

impl BarLight {
    fn light(self, key: &'static str) {
        self.hovered.set(Some(key));
    }

    fn clear(self) {
        self.hovered.set(None);
        self.visit.update(|visit| *visit += 1);
    }

    fn pill_view_of(self, key: &'static str) -> impl IntoView {
        let is_lit = Memo::new(move |_| self.lit_key.get() == Some(key));
        move || {
            is_lit.get().then(|| {
                let visit = self.visit.get_untracked().to_string();
                let travel = self.travel.part(&visit);
                view! { <HoverPill travel transition=self.transition /> }
            })
        }
    }
}

fn use_bar_light(is_library_open: RwSignal<bool>) -> BarLight {
    let hovered = RwSignal::new(None);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    BarLight {
        hovered,
        lit_key: Memo::new(move |_| lit_key_of(hovered.get(), is_library_open.get())),
        visit: RwSignal::new(0),
        travel: use_travel_group(),
        transition: Signal::derive(move || travel_transition_of(prefers_reduced_motion.get())),
    }
}

#[component]
fn LibraryPanel(path: StoredValue<String>) -> impl IntoView {
    let card_of = move |section: &'static LibrarySection| {
        let is_current = path.with_value(|path| is_current_section(path, section.href));
        view! {
            <li>
                <NavigationMenuLink
                    active=is_current
                    close_on_click=true
                    class=LIBRARY_CARD
                    attr:href=section.href
                >
                    <LibraryCardBody section is_current />
                </NavigationMenuLink>
            </li>
        }
    };
    view! {
        <ul class="grid grid-cols-2 gap-1.5">
            {LIBRARY_SECTIONS.iter().map(card_of).collect_view()}
        </ul>
    }
}

#[component]
fn LibraryPopup() -> impl IntoView {
    view! {
        <NavigationMenuPortal>
            <NavigationMenuPositioner
                align=Align::Start
                side_offset=PANEL_GAP
                collision_padding=Sides::all(PANEL_MARGIN)
                style=PANEL_TIMING
                class=POSITIONER
            >
                <NavigationMenuPopup class=POPUP>
                    <NavigationMenuViewport class="relative h-full w-full overflow-hidden" />
                </NavigationMenuPopup>
            </NavigationMenuPositioner>
        </NavigationMenuPortal>
    }
}

#[component]
pub fn SectionNavigation(path: StoredValue<String>) -> impl IntoView {
    let is_library_open = RwSignal::new(false);
    let light = use_bar_light(is_library_open);
    let follow_panel = move |(open_key, _): (Option<String>, OpenChangeReason)| {
        is_library_open.set(open_key.is_some());
    };
    let is_library_current = path.with_value(|path| is_in_library(path));
    let guide_of = move |link: &'static SectionLink| {
        let is_current = path.with_value(|path| is_current_section(path, link.href));
        view! {
            <NavigationMenuItem
                class="relative"
                on:pointerenter=move |_| light.light(link.href)
                on:focusin=move |_| light.light(link.href)
                on:focusout=move |_| light.clear()
            >
                <NavigationMenuLink active=is_current class=BAR_LINK attr:href=link.href>
                    {light.pill_view_of(link.href)}
                    <span class="relative">{link.label}</span>
                </NavigationMenuLink>
            </NavigationMenuItem>
        }
    };
    view! {
        <NavigationMenuRoot
            on_value_change=follow_panel
            class="-ms-3 hidden md:block"
            attr:aria-label="Sections"
            on:pointerleave=move |_| light.clear()
        >
            <NavigationMenuList class="gap-0">
                <NavigationMenuItem
                    value=LIBRARY_KEY
                    class="relative"
                    on:pointerenter=move |_| light.light(LIBRARY_KEY)
                    on:focusin=move |_| light.light(LIBRARY_KEY)
                    on:focusout=move |_| light.clear()
                >
                    <NavigationMenuTrigger class=trigger_class_of(
                        is_library_current,
                    )>
                        {light.pill_view_of(LIBRARY_KEY)} <span class="relative">"Library"</span>
                    </NavigationMenuTrigger>
                    <NavigationMenuContent class="p-1.5 sm:w-[27rem]">
                        <LibraryPanel path />
                    </NavigationMenuContent>
                </NavigationMenuItem>
                {GUIDE_SECTIONS.iter().map(guide_of).collect_view()}
            </NavigationMenuList>
            <LibraryPopup />
        </NavigationMenuRoot>
    }
}
