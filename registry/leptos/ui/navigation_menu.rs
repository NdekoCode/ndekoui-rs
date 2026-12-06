#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::navigation_menu::{
    AlignAvoidance, CollisionAvoidance, FallbackAxisSide,
    NavigationMenuContent as NavigationMenuContentPrimitive, NavigationMenuIcon,
    NavigationMenuItem as NavigationMenuItemPrimitive,
    NavigationMenuLink as NavigationMenuLinkPrimitive,
    NavigationMenuList as NavigationMenuListPrimitive, NavigationMenuPopup, NavigationMenuPortal,
    NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuTrigger as NavigationMenuTriggerPrimitive, NavigationMenuViewport, SideAvoidance,
    Sides,
};
pub use ndekoui_leptos::navigation_menu::{OpenChangeReason, Orientation};

/// The variables the positioner, the popup and the contents morph with.
const MORPH_STYLE: &str = "--duration: 0.25s; --easing: var(--ease-out-strong);";

const POSITIONER: &str = "z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) transition-[top,left,right,bottom] duration-(--duration) ease-(--easing) before:absolute before:content-[''] data-instant:transition-none data-[side=bottom]:before:inset-x-0 data-[side=bottom]:before:-top-2.5 data-[side=bottom]:before:h-2.5";

const POPUP: &str = "surface-raised relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) overflow-hidden rounded-xl transition-[opacity,scale,width,height] duration-(--duration) ease-(--easing) outline-none data-ending-style:scale-95 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0";

/// The look of a top-level trigger, for a link drawn like one.
pub const NAVIGATION_MENU_TRIGGER_STYLE: &str = "inline-flex h-8 items-center justify-center gap-1 rounded-md px-3 text-[13px] font-medium text-muted-foreground outline-none transition-colors hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 data-popup-open:text-foreground";

const CONTENT: &str = "w-[calc(100vw-2.5rem)] p-2 sm:w-max sm:min-w-80 transition-[opacity,translate] duration-(--duration) ease-(--easing) data-starting-style:opacity-0 data-ending-style:opacity-0 data-starting-style:data-[activation-direction=left]:-translate-x-1/2 data-starting-style:data-[activation-direction=right]:translate-x-1/2 data-ending-style:data-[activation-direction=left]:translate-x-1/2 data-ending-style:data-[activation-direction=right]:-translate-x-1/2";

/// The look of a link, for a link another part draws.
pub const LINK: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 data-active:bg-primary/[0.06] flex flex-col gap-1 rounded-lg p-2.5 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

/// The popup keeps the side under its trigger.
const SIDE_KEPT: CollisionAvoidance = CollisionAvoidance {
    side: SideAvoidance::None,
    align: AlignAvoidance::Flip,
    fallback_axis_side: FallbackAxisSide::End,
};

fn collision_padding() -> Sides {
    Sides {
        top: 5.0,
        bottom: 5.0,
        left: 16.0,
        right: 16.0,
    }
}

fn classes_with(base: &str, class: MaybeProp<String>) -> String {
    let caller_class = class.get();
    let caller_classes = caller_class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

/// A menu of links whose items open panels in one shared popup.
/// Attributes added with `attr:`, such as `aria-label`, land on its `<nav>`.
#[component]
pub fn NavigationMenu(
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] on_value_change: Option<Callback<(Option<String>, OpenChangeReason)>>,
    #[prop(optional)] orientation: Orientation,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with("relative min-w-max", class));
    view! {
        <NavigationMenuRoot
            nostrip:value=value
            nostrip:default_value=default_value
            nostrip:on_value_change=on_value_change
            orientation=orientation
            class=classes
            attr:data-slot="navigation-menu"
        >
            {children()}
            <NavigationMenuPortal>
                <NavigationMenuPositioner
                    side_offset=8.0
                    collision_padding=collision_padding()
                    collision_avoidance=SIDE_KEPT
                    style=MORPH_STYLE
                    class=POSITIONER
                >
                    <NavigationMenuPopup class=POPUP>
                        <NavigationMenuViewport class="relative h-full w-full overflow-hidden" />
                    </NavigationMenuPopup>
                </NavigationMenuPositioner>
            </NavigationMenuPortal>
        </NavigationMenuRoot>
    }
}

/// The row of items.
#[component]
pub fn NavigationMenuList(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with("relative flex items-center gap-1", class));
    view! {
        <NavigationMenuListPrimitive class=classes attr:data-slot="navigation-menu-list">
            {children()}
        </NavigationMenuListPrimitive>
    }
}

/// One item: a trigger with its content, or a link.
#[component]
pub fn NavigationMenuItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with("relative", class));
    view! {
        <NavigationMenuItemPrimitive
            nostrip:value=value
            class=classes
            attr:data-slot="navigation-menu-item"
        >
            {children()}
        </NavigationMenuItemPrimitive>
    }
}

/// The button that opens its item's content, with its turning chevron.
#[component]
pub fn NavigationMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with(NAVIGATION_MENU_TRIGGER_STYLE, class));
    view! {
        <NavigationMenuTriggerPrimitive
            class=classes
            disabled=disabled
            attr:data-slot="navigation-menu-trigger"
        >
            {children()}
            <NavigationMenuIcon class="transition-transform duration-200 ease-(--ease-out-strong) data-popup-open:rotate-180">
                <ChevronDownIcon class="size-3.5" />
            </NavigationMenuIcon>
        </NavigationMenuTriggerPrimitive>
    }
}

/// The panel of an item, shown in the popup while the item is open.
#[component]
pub fn NavigationMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with(CONTENT, class));
    view! {
        <NavigationMenuContentPrimitive class=classes attr:data-slot="navigation-menu-content">
            {children()}
        </NavigationMenuContentPrimitive>
    }
}

/// A link of the menu. `href` and other attributes go on it with `attr:`.
#[component]
pub fn NavigationMenuLink(
    #[prop(into, optional)] active: Signal<bool>,
    #[prop(optional)] close_on_click: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || classes_with(LINK, class));
    view! {
        <NavigationMenuLinkPrimitive
            active=active
            close_on_click=close_on_click
            class=classes
            attr:data-slot="navigation-menu-link"
        >
            {children()}
        </NavigationMenuLinkPrimitive>
    }
}
