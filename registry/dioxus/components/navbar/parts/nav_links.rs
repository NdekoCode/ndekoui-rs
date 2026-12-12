use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Icon, IconProps};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::navigation_menu::NavigationMenuLink as NavigationMenuLinkPrimitive;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::navigation_menu::{
    LINK, NavigationMenu, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipStore, TooltipTrigger, TriggerRender, use_tooltip_handle,
};

/// One link of a navbar.
pub struct NavLinkItem {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<Icon>,
}

impl PartialEq for NavLinkItem {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// How the active link is marked: a filled pill or a line under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavIndicator {
    #[default]
    Pill,
    Underline,
}

/// What a link shows: its label, its icon before its label, or its icon
/// alone, named by a tooltip and read aloud from a hidden label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavLinkDisplay {
    #[default]
    Label,
    IconLabel,
    Icon,
}

const SLIDE_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const LINK_BASE: &str = "relative flex-row items-center gap-2 py-0 font-medium text-muted-foreground hover:bg-transparent hover:text-foreground data-active:bg-transparent data-active:text-foreground";

const ICON_ONLY_SHAPE: &str = "size-8 justify-center px-0";

fn link_shape_of(indicator: NavIndicator) -> &'static str {
    match indicator {
        NavIndicator::Pill => "h-8 rounded-md px-3",
        NavIndicator::Underline => "h-full rounded-sm px-0.5",
    }
}

/// The square shape of a link that shows its icon alone.
fn icon_shape_of(display: NavLinkDisplay) -> &'static str {
    if display == NavLinkDisplay::Icon {
        return ICON_ONLY_SHAPE;
    }
    ""
}

fn list_class_of(indicator: NavIndicator) -> &'static str {
    match indicator {
        NavIndicator::Pill => "gap-1",
        NavIndicator::Underline => "h-full gap-6",
    }
}

fn item_class_of(indicator: NavIndicator) -> &'static str {
    match indicator {
        NavIndicator::Pill => "",
        NavIndicator::Underline => "h-full",
    }
}

fn indicator_class_of(indicator: NavIndicator) -> &'static str {
    match indicator {
        NavIndicator::Pill => {
            "absolute inset-0 rounded-md bg-foreground/[0.06] dark:bg-foreground/10"
        }
        NavIndicator::Underline => "absolute inset-x-0 bottom-0 h-0.5 rounded-full bg-primary",
    }
}

fn nav_class_of(indicator: NavIndicator) -> &'static str {
    match indicator {
        NavIndicator::Pill => "",
        NavIndicator::Underline => "h-full",
    }
}

fn slide_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    SLIDE_TRANSITION
}

/// Whether `href` leads nowhere yet, so following it must not scroll.
pub fn is_placeholder_href(href: &str) -> bool {
    href == "#"
}

/// The icon of a link, when it has one.
#[component]
pub fn NavLinkIcon(link: &'static NavLinkItem) -> Element {
    let Some(link_icon) = link.icon else {
        return rsx! {};
    };
    link_icon(IconProps {
        class: Some("size-4".to_string()),
        ..IconProps::default()
    })
}

/// The mark under the active link, which slides to the next active link,
/// as a `layoutId` does.
#[component]
fn ActiveMark(travel: TravelGroup, transition: Transition, class: &'static str) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// One link of the menu, or, when it shows its icon alone, a tooltip
/// trigger drawn as that link, which hands its label to the shared tooltip.
#[component]
fn NavLinksItem(
    link: &'static NavLinkItem,
    is_active: bool,
    indicator: NavIndicator,
    display: NavLinkDisplay,
    travel: TravelGroup,
    transition: Transition,
    link_hint: TooltipHandle<&'static str>,
    on_navigate: EventHandler<String>,
) -> Element {
    let is_icon_only = display == NavLinkDisplay::Icon;
    let shows_icon = display != NavLinkDisplay::Label;
    let link_class = cn(&[LINK_BASE, link_shape_of(indicator), icon_shape_of(display)]);
    let icon_link_class = cn(&[LINK, &link_class]);
    let mark_class = indicator_class_of(indicator);
    let follow = move |event: MouseEvent| {
        if is_placeholder_href(link.href) {
            event.prevent_default();
        }
        on_navigate.call(link.label.to_string());
    };
    // The trigger of an icon link is drawn as the menu's own link with the
    // ui link's look; the trigger hands it its id, attributes and listeners.
    let render = use_callback(move |trigger: TriggerRender| {
        rsx! {
            NavigationMenuLinkPrimitive {
                active: is_active,
                class: icon_link_class.clone(),
                attributes: trigger.attributes,
                id: trigger.id,
                href: link.href,
                {trigger.children}
            }
        }
    });
    let content = rsx! {
        if is_active {
            ActiveMark { travel, transition, class: mark_class }
        }
        span { class: "relative flex items-center gap-2",
            if shows_icon {
                NavLinkIcon { link }
            }
            if is_icon_only {
                span { class: "sr-only", "{link.label}" }
            }
            if !is_icon_only {
                "{link.label}"
            }
        }
    };
    if is_icon_only {
        return rsx! {
            NavigationMenuItem { class: item_class_of(indicator),
                TooltipTrigger {
                    handle: TooltipStore::from(link_hint),
                    payload: TooltipPayload::new(link.label),
                    close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
                    onclick: follow,
                    render,
                    {content}
                }
            }
        };
    }
    // The menu's link takes no click handler of its own, so the listener
    // joins its attributes.
    let follow = dioxus_elements::events::onclick(follow);
    rsx! {
        NavigationMenuItem { class: item_class_of(indicator),
            NavigationMenuLink {
                active: is_active,
                class: link_class,
                attributes: vec![follow],
                href: link.href,
                {content}
            }
        }
    }
}

/// The main links of a navbar, the active one marked by a pill or a line
/// that slides from link to link. Links that show their icon alone share
/// one tooltip that glides from link to link with their label.
#[component]
pub fn NavLinks(
    links: &'static [NavLinkItem],
    active_label: String,
    on_navigate: EventHandler<String>,
    #[props(default)] indicator: NavIndicator,
    #[props(default)] display: NavLinkDisplay,
    #[props(into)] class: Option<String>,
) -> Element {
    let travel = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = slide_transition_of(should_reduce_motion());
    let link_hint = use_tooltip_handle::<&'static str>();
    let is_icon_only = display == NavLinkDisplay::Icon;
    let caller_classes = class.unwrap_or_default();
    let nav_class = cn(&[nav_class_of(indicator), &caller_classes]);
    rsx! {
        TooltipProvider {
            NavigationMenu { aria_label: "Main", class: nav_class,
                NavigationMenuList { class: list_class_of(indicator),
                    for link in links.iter() {
                        NavLinksItem {
                            key: "{link.label}",
                            link,
                            is_active: link.label == active_label,
                            indicator,
                            display,
                            travel,
                            transition,
                            link_hint,
                            on_navigate,
                        }
                    }
                }
            }
            if is_icon_only {
                Tooltip { handle: TooltipStore::from(link_hint),
                    TooltipContent { glide: true, side: Side::Bottom,
                        if let Some(label) = link_hint.payload() {
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
