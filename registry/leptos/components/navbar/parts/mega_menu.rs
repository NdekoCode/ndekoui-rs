use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::navigation_menu::{
    NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuTrigger, NavigationMenuViewport, OpenChangeReason, Side, ValueCheck,
};
use ndekoui_leptos::time::now_ms;

use super::mega_model::{MegaMenuEntry, NavLink};
use super::mega_panel::MegaPanel;

const PATIENT_CLICK_MS: f64 = 500.0;

const MORPH_STYLE: &str = "--duration: 0.25s; --easing: var(--ease-out-strong);";

const BAR_ITEM: &str = "inline-flex h-8 w-max items-center rounded-md px-4 text-sm font-medium text-muted-foreground outline-none hover:bg-foreground/5 hover:text-foreground focus:bg-foreground/5 focus-visible:ring-3 focus-visible:ring-ring/50";

const TRIGGER: &str = "group/trigger cursor-pointer justify-center transition-[color,box-shadow] focus:text-foreground data-popup-open:bg-foreground/5 data-popup-open:text-foreground";

const FLAT_LINK: &str =
    "transition-[color,background-color,box-shadow] dark:focus:bg-foreground/12";

const CONTENT: &str = "h-full w-[min(64rem,calc(100vw-2rem))] p-2 transition-[opacity,translate] duration-(--duration) ease-(--easing) data-starting-style:opacity-0 data-ending-style:opacity-0 data-starting-style:data-[activation-direction=left]:-translate-x-10 data-starting-style:data-[activation-direction=right]:translate-x-10 data-ending-style:data-[activation-direction=left]:translate-x-10 data-ending-style:data-[activation-direction=right]:-translate-x-10";

const POSITIONER: &str = "isolate z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) transition-[top,left,right,bottom] duration-(--duration) ease-(--easing) before:absolute before:content-[''] data-instant:transition-none data-[side=bottom]:before:inset-x-0 data-[side=bottom]:before:-top-2.5 data-[side=bottom]:before:h-2.5";

const POPUP: &str = "surface-raised relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) rounded-2xl transition-[opacity,scale,width,height] duration-(--duration) ease-(--easing) outline-none data-ending-style:scale-95 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0";

// NOTE: the headless menu forgets the hover that opened it when the pointer comes from another open
// menu, so the click that follows would close the menu it just reached.
fn use_click_after_switch() -> ValueCheck {
    let is_open = StoredValue::new(false);
    let switched_at = StoredValue::new(0.0);
    Callback::new(move |(value, reason): (Option<String>, OpenChangeReason)| {
        let now = now_ms();
        let since_switch = now - switched_at.get_value();
        let is_closing = value.is_none();
        let is_press = reason == OpenChangeReason::TriggerPress;
        let just_switched = since_switch < PATIENT_CLICK_MS;
        let closes_too_soon = is_closing && is_press && just_switched;
        if closes_too_soon {
            return false;
        }
        let was_open = is_open.get_value();
        let is_hover = reason == OpenChangeReason::TriggerHover;
        if was_open && is_hover {
            switched_at.set_value(now);
        }
        is_open.set_value(!is_closing);
        true
    })
}

#[component]
fn MenuItems(menus: &'static [MegaMenuEntry]) -> impl IntoView {
    let menu_items = menus.iter().map(|menu| {
        let trigger_class = cn(&[BAR_ITEM, TRIGGER]);
        view! {
            <NavigationMenuItem value=menu.label>
                <NavigationMenuTrigger class=trigger_class>
                    {menu.label}
                    <ChevronDownIcon
                        stroke_width=1.5
                        class="relative top-px ml-1.5 size-3 opacity-75 transition-transform duration-200 ease-(--ease-out-strong) group-data-popup-open/trigger:rotate-180"
                    />
                </NavigationMenuTrigger>
                <NavigationMenuContent class=CONTENT>
                    <MegaPanel columns=menu.columns />
                </NavigationMenuContent>
            </NavigationMenuItem>
        }
    });
    menu_items.collect_view()
}

#[component]
fn LinkItems(links: &'static [NavLink]) -> impl IntoView {
    let link_items = links.iter().map(|link| {
        let link_class = cn(&[BAR_ITEM, FLAT_LINK]);
        view! {
            <NavigationMenuItem>
                <NavigationMenuLink close_on_click=true attr:href=link.href class=link_class>
                    {link.label}
                </NavigationMenuLink>
            </NavigationMenuItem>
        }
    });
    link_items.collect_view()
}

#[component]
pub fn MegaMenu(
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    anchor_ref: NodeRef<Div>,
) -> impl IntoView {
    let accepts_change = use_click_after_switch();
    let anchor = Signal::derive_local(move || {
        let bar = anchor_ref.get();
        bar.map(Element::from)
    });
    view! {
        <NavigationMenuRoot accepts_change=accepts_change attr:aria-label="Main">
            <NavigationMenuList class="flex items-center gap-1">
                <MenuItems menus=menus />
                <LinkItems links=links />
            </NavigationMenuList>
            <NavigationMenuPortal>
                <NavigationMenuPositioner
                    side=Side::Bottom
                    side_offset=8.0
                    anchor=anchor
                    style=MORPH_STYLE
                    class=POSITIONER
                >
                    <NavigationMenuPopup class=POPUP>
                        <NavigationMenuViewport class="relative size-full overflow-hidden" />
                    </NavigationMenuPopup>
                </NavigationMenuPositioner>
            </NavigationMenuPortal>
        </NavigationMenuRoot>
    }
}
