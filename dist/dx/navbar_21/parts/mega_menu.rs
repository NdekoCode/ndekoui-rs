use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::navigation_menu::{
    NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuTrigger, NavigationMenuViewport, OpenChangeReason, Side, ValueCheck,
};
use ndekoui_dioxus::position::Anchor;
use ndekoui_dioxus::time::now_ms;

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
    let mut is_open = use_hook(|| CopyValue::new(false));
    let mut switched_at = use_hook(|| CopyValue::new(0.0));
    use_callback(move |(value, reason): (Option<String>, OpenChangeReason)| {
        let now = now_ms();
        let since_switch = now - switched_at.cloned();
        let is_closing = value.is_none();
        let is_press = reason == OpenChangeReason::TriggerPress;
        let just_switched = since_switch < PATIENT_CLICK_MS;
        let closes_too_soon = is_closing && is_press && just_switched;
        if closes_too_soon {
            return false;
        }
        let was_open = is_open.cloned();
        let is_hover = reason == OpenChangeReason::TriggerHover;
        if was_open && is_hover {
            switched_at.set(now);
        }
        is_open.set(!is_closing);
        true
    })
}

#[component]
pub fn MegaMenu(
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    anchor: Anchor,
) -> Element {
    let accepts_change = use_click_after_switch();
    let trigger_class = cn(&[BAR_ITEM, TRIGGER]);
    let link_class = cn(&[BAR_ITEM, FLAT_LINK]);
    rsx! {
        NavigationMenuRoot { accepts_change, aria_label: "Main",
            NavigationMenuList { class: "flex items-center gap-1",
                for menu in menus.iter() {
                    NavigationMenuItem { key: "{menu.label}", value: menu.label,
                        NavigationMenuTrigger { class: trigger_class.clone(),
                            "{menu.label}"
                            ChevronDownIcon {
                                stroke_width: 1.5,
                                class: "relative top-px ml-1.5 size-3 opacity-75 transition-transform duration-200 ease-(--ease-out-strong) group-data-popup-open/trigger:rotate-180",
                            }
                        }
                        NavigationMenuContent { class: CONTENT,
                            MegaPanel { columns: menu.columns }
                        }
                    }
                }
                for link in links.iter() {
                    NavigationMenuItem { key: "{link.label}",
                        NavigationMenuLink {
                            close_on_click: true,
                            href: link.href,
                            class: link_class.clone(),
                            "{link.label}"
                        }
                    }
                }
            }
            NavigationMenuPortal {
                NavigationMenuPositioner {
                    side: Side::Bottom,
                    side_offset: 8.0,
                    anchor,
                    style: MORPH_STYLE,
                    class: POSITIONER,
                    NavigationMenuPopup { class: POPUP,
                        NavigationMenuViewport { class: "relative size-full overflow-hidden" }
                    }
                }
            }
        }
    }
}
