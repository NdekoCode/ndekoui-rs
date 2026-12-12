use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::navigation_menu::NavigationMenuLink as NavigationMenuLinkPrimitive;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::navigation_menu::{
    LINK, NavigationMenu, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipTrigger, TriggerRender, use_tooltip_handle,
};

/// One link of a navbar.
pub struct NavLinkItem {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<Icon>,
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
pub fn NavLinkIcon(icon: Option<Icon>) -> impl IntoView {
    icon.map(|link_icon| link_icon(IconProps::builder().class("size-4").build()))
}

/// The mark under the active link, which slides to the next active link,
/// as a `layoutId` does.
#[component]
fn ActiveMark(
    travel: TravelGroup,
    transition: Signal<Transition>,
    class: &'static str,
) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=class></span> }
}

/// One link of the menu, or, when it shows its icon alone, a tooltip
/// trigger drawn as that link, which hands its label to the shared tooltip.
#[component]
fn NavLinksItem(
    link: &'static NavLinkItem,
    active_label: Signal<String>,
    indicator: NavIndicator,
    display: NavLinkDisplay,
    travel: TravelGroup,
    transition: Signal<Transition>,
    link_hint: TooltipHandle<&'static str>,
    on_navigate: Callback<String>,
) -> impl IntoView {
    let is_active = Signal::derive(move || active_label.with(|label| label == link.label));
    let is_icon_only = display == NavLinkDisplay::Icon;
    let shows_icon = display != NavLinkDisplay::Label;
    let link_class = cn(&[LINK_BASE, link_shape_of(indicator), icon_shape_of(display)]);
    let mark_class = indicator_class_of(indicator);
    let follow = move |event: ev::MouseEvent| {
        if is_placeholder_href(link.href) {
            event.prevent_default();
        }
        on_navigate.run(link.label.to_string());
    };
    let active_mark = move || {
        is_active
            .get()
            .then(|| view! { <ActiveMark travel=travel transition=transition class=mark_class /> })
    };
    let icon = shows_icon.then(|| view! { <NavLinkIcon icon=link.icon /> });
    let hidden_label = is_icon_only.then(|| view! { <span class="sr-only">{link.label}</span> });
    let shown_label = (!is_icon_only).then_some(link.label);
    // Drawn inside the link, so the mark reads the link's context.
    let content = move || {
        view! {
            {active_mark}
            <span class="relative flex items-center gap-2">{icon}{hidden_label}{shown_label}</span>
        }
    };
    if is_icon_only {
        // The trigger is drawn as the menu's own link with the ui link's
        // look; the trigger hands it its id, attributes and listeners.
        let render = Callback::new(move |trigger: TriggerRender| {
            let TriggerRender {
                id,
                on_click,
                on_pointer_down,
                trigger_attribute,
                disabled_attribute,
                popup_open,
                children,
            } = trigger;
            let click = move |event: ev::MouseEvent| on_click.run(event);
            let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
            let class = cn(&[LINK, &link_class]);
            view! {
                <NavigationMenuLinkPrimitive
                    active=is_active
                    class=class
                    attr:id=id
                    attr:href=link.href
                    attr:data-base-ui-tooltip-trigger=trigger_attribute
                    attr:data-trigger-disabled=disabled_attribute
                    attr:data-popup-open=popup_open
                    on:click=click
                    on:pointerdown=pointer_down
                >
                    {children()}
                </NavigationMenuLinkPrimitive>
            }
            .into_any()
        });
        return view! {
            <NavigationMenuItem class=item_class_of(indicator)>
                <TooltipTrigger
                    handle=link_hint
                    payload=TooltipPayload::new(link.label)
                    close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                    on_click=follow
                    render=render
                >
                    {content()}
                </TooltipTrigger>
            </NavigationMenuItem>
        }
        .into_any();
    }
    view! {
        <NavigationMenuItem class=item_class_of(indicator)>
            <NavigationMenuLink active=is_active class=link_class attr:href=link.href on:click=follow>
                {content()}
            </NavigationMenuLink>
        </NavigationMenuItem>
    }
    .into_any()
}

/// The main links of a navbar, the active one marked by a pill or a line
/// that slides from link to link. Links that show their icon alone share
/// one tooltip that glides from link to link with their label.
#[component]
pub fn NavLinks(
    links: &'static [NavLinkItem],
    #[prop(into)] active_label: Signal<String>,
    #[prop(into)] on_navigate: Callback<String>,
    #[prop(optional)] indicator: NavIndicator,
    #[prop(optional)] display: NavLinkDisplay,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let travel = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || slide_transition_of(should_reduce_motion.get()));
    let is_icon_only = display == NavLinkDisplay::Icon;
    let link_hint = use_tooltip_handle::<&'static str>();
    let nav_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[nav_class_of(indicator), &caller_classes])
    });
    // Drawn inside the menu, so each link reads the menu's context.
    let items = move || {
        let items = links.iter().map(|link| {
            view! {
                <NavLinksItem
                    link=link
                    active_label=active_label
                    indicator=indicator
                    display=display
                    travel=travel
                    transition=transition
                    link_hint=link_hint
                    on_navigate=on_navigate
                />
            }
        });
        items.collect_view()
    };
    // Drawn inside the provider, so the tooltip joins its group.
    let link_tooltip = move || {
        is_icon_only.then(|| {
            view! {
                <Tooltip handle=link_hint>
                    <TooltipContent glide=true side=Side::Bottom>
                        {move || link_hint.payload()}
                    </TooltipContent>
                </Tooltip>
            }
        })
    };
    view! {
        <TooltipProvider>
            <NavigationMenu attr:aria-label="Main" class=nav_class>
                <NavigationMenuList class=list_class_of(indicator)>{items}</NavigationMenuList>
            </NavigationMenu>
            {link_tooltip}
        </TooltipProvider>
    }
}
