use gpui::{ClickEvent, Empty};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::Icon;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::navigation_menu::NavigationMenuLink as NavigationMenuLinkPrimitive;
use ndekoui_gpui::prelude::*;

use crate::components::ui::navigation_menu::{
    NavigationMenu, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, link,
};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipStore, TooltipTrigger, TriggerRender, use_tooltip_handle,
};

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavIndicator {
    #[default]
    Pill,
    Underline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavLinkDisplay {
    #[default]
    Label,
    IconLabel,
    Icon,
}

const SLIDE_TRANSITION: Transition = Transition::spring(0.3, 0.0);

fn link_base_look() -> Look {
    Look::new()
        .relative()
        .flex_row()
        .items_center()
        .gap_2()
        .py_0()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(transparent_black()).text_color(theme().foreground))
        .when_data("active", |look| {
            look.bg(transparent_black()).text_color(theme().foreground)
        })
}

fn icon_only_shape_look() -> Look {
    Look::new().size_8().justify_center().px_0()
}

fn link_shape_of(indicator: NavIndicator) -> Look {
    match indicator {
        NavIndicator::Pill => Look::new().h_8().rounded(theme().radius_md).px_3(),
        NavIndicator::Underline => Look::new().h_full().rounded(theme().radius_sm).px_0p5(),
    }
}

fn icon_shape_of(display: NavLinkDisplay) -> Look {
    if display == NavLinkDisplay::Icon {
        return icon_only_shape_look();
    }
    Look::new()
}

fn list_look_of(indicator: NavIndicator) -> Look {
    match indicator {
        NavIndicator::Pill => Look::new().gap_1(),
        NavIndicator::Underline => Look::new().h_full().gap_6(),
    }
}

fn item_look_of(indicator: NavIndicator) -> Look {
    match indicator {
        NavIndicator::Pill => Look::new(),
        NavIndicator::Underline => Look::new().h_full(),
    }
}

fn indicator_look_of(indicator: NavIndicator) -> Look {
    match indicator {
        NavIndicator::Pill => Look::new()
            .absolute()
            .inset_0()
            .rounded(theme().radius_md)
            .bg(theme().foreground.opacity(0.06))
            .dark(|look| look.bg(theme().foreground.opacity(0.1))),
        NavIndicator::Underline => Look::new()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h_0p5()
            .rounded_full()
            .bg(theme().primary),
    }
}

fn nav_look_of(indicator: NavIndicator) -> Look {
    match indicator {
        NavIndicator::Pill => Look::new(),
        NavIndicator::Underline => Look::new().h_full(),
    }
}

fn slide_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    SLIDE_TRANSITION
}

pub fn is_placeholder_href(href: &str) -> bool {
    href == "#"
}

pub struct NavLinkIcon {
    key: Key,
    link: &'static NavLinkItem,
}

component!(NavLinkIcon);

#[allow(dead_code)]
impl NavLinkIcon {
    #[track_caller]
    pub fn new(link: &'static NavLinkItem) -> Self {
        Self {
            key: Key::here(),
            link,
        }
    }
}

impl RenderOnce for NavLinkIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { link, .. } = self;

        let Some(link_icon) = link.icon else {
            return Empty.into_any_element();
        };
        link_icon
            .draw()
            .look(Look::new().size_4())
            .into_any_element()
    }
}

struct ActiveMark {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
    look: Look,
}

component!(ActiveMark);

impl ActiveMark {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ActiveMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel,
            transition,
            look,
            ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(look).carried(mark)
    }
}

struct NavLinksItem {
    key: Key,
    link: &'static NavLinkItem,
    is_active: bool,
    indicator: NavIndicator,
    display: NavLinkDisplay,
    travel: TravelGroup,
    transition: Transition,
    link_hint: TooltipHandle<&'static str>,
    on_navigate: EventHandler<String>,
}

component!(NavLinksItem);

impl NavLinksItem {
    #[track_caller]
    pub fn new(
        link: &'static NavLinkItem,
        indicator: NavIndicator,
        display: NavLinkDisplay,
        travel: TravelGroup,
        transition: Transition,
        link_hint: TooltipHandle<&'static str>,
    ) -> Self {
        Self {
            key: Key::here(),
            link,
            is_active: false,
            indicator,
            display,
            travel,
            transition,
            link_hint,
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(String) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for NavLinksItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            link: item,
            is_active,
            indicator,
            display,
            travel,
            transition,
            link_hint,
            on_navigate,
            ..
        } = self;

        let is_icon_only = display == NavLinkDisplay::Icon;
        let shows_icon = display != NavLinkDisplay::Label;
        let own_link_look = cn([
            link_base_look(),
            link_shape_of(indicator),
            icon_shape_of(display),
        ]);
        let icon_link_look = cn([link(), own_link_look.clone()]);
        let mark_look = indicator_look_of(indicator);
        let follow = Callback::new(move |_: ClickEvent| {
            if is_placeholder_href(item.href) {
                prevent_default();
            }
            on_navigate.call(item.label.to_string());
        });
        let followed = follow.clone();
        let render = use_callback(window, cx, move |trigger: TriggerRender| {
            let follow = follow.clone();
            NavigationMenuLinkPrimitive::new()
                .look(icon_link_look.clone())
                .active(is_active)
                .when_some(trigger.id, |link, id| link.id(id))
                .href(item.href)
                .on_click(move |event| follow.call(event))
                .children(trigger.children)
                .into_any_element()
        });
        let content = Roots::new()
            .when(is_active, |parent| {
                parent.child(ActiveMark::new(travel, transition).look(mark_look))
            })
            .child(
                div()
                    .look(Look::new().relative().flex().items_center().gap_2())
                    .when(shows_icon, |parent| parent.child(NavLinkIcon::new(item)))
                    .when(is_icon_only, |parent| {
                        parent.child(div().look(Look::new().sr_only()).child(item.label))
                    })
                    .when(!is_icon_only, |parent| parent.child(item.label)),
            );
        if is_icon_only {
            return NavigationMenuItem::new()
                .look(item_look_of(indicator))
                .child(
                    TooltipTrigger::new()
                        .handle(TooltipStore::from(link_hint))
                        .payload(TooltipPayload::new(item.label))
                        .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                        .render(Callback::new(move |event| render.call(event)))
                        .children(content),
                )
                .into_any_element();
        }
        NavigationMenuItem::new()
            .look(item_look_of(indicator))
            .child(
                NavigationMenuLink::new()
                    .look(own_link_look)
                    .active(is_active)
                    .href(item.href)
                    .on_click(move |event| followed.call(event))
                    .children(content),
            )
            .into_any_element()
    }
}

pub struct NavLinks {
    key: Key,
    links: &'static [NavLinkItem],
    active_label: String,
    on_navigate: EventHandler<String>,
    indicator: NavIndicator,
    display: NavLinkDisplay,
    look: Option<Look>,
}

component!(NavLinks);

#[allow(dead_code)]
impl NavLinks {
    #[track_caller]
    pub fn new(links: &'static [NavLinkItem]) -> Self {
        Self {
            key: Key::here(),
            links,
            active_label: String::new(),
            on_navigate: Callback::new(|_| {}),
            indicator: Default::default(),
            display: Default::default(),
            look: None,
        }
    }

    pub fn active_label(mut self, active_label: impl Into<String>) -> Self {
        self.active_label = active_label.into();
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(String) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }

    pub fn indicator(mut self, indicator: NavIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    pub fn display(mut self, display: NavLinkDisplay) -> Self {
        self.display = display;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for NavLinks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            links,
            active_label,
            on_navigate,
            indicator,
            display,
            look,
            ..
        } = self;

        let travel = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = slide_transition_of(should_reduce_motion());
        let link_hint = use_tooltip_handle::<&'static str>(window, cx);
        let is_icon_only = display == NavLinkDisplay::Icon;
        let caller_looks = look.unwrap_or_default();
        let nav_look = cn([nav_look_of(indicator), caller_looks]);
        TooltipProvider::new()
            .child(
                NavigationMenu::new()
                    .look(nav_look)
                    .aria_label("Main")
                    .child(
                        NavigationMenuList::new()
                            .look(list_look_of(indicator))
                            .children(links.iter().map(|link| {
                                NavLinksItem::new(
                                    link, indicator, display, travel, transition, link_hint,
                                )
                                .key(link.label)
                                .is_active(link.label == active_label)
                                .on_navigate({
                                    let on_navigate = on_navigate.clone();
                                    move |event| on_navigate.call(event)
                                })
                            })),
                    ),
            )
            .when(is_icon_only, |parent| {
                parent.child(
                    Tooltip::new().handle(TooltipStore::from(link_hint)).child(
                        TooltipContent::new()
                            .glide(true)
                            .side(Side::Bottom)
                            .when_some(link_hint.payload(), |parent, label| parent.child(label)),
                    ),
                )
            })
    }
}
