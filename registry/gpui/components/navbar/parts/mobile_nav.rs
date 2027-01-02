use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::recipes::{menu_item, menu_label, menu_separator};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::nav_links::{NavLinkIcon, NavLinkItem, is_placeholder_href};

#[derive(Clone)]
struct CloseMenu(Callback<()>);

fn bar_look() -> Look {
    Look::new()
        .origin(0.5, 0.5)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn link_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .cursor_pointer()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .when_data("active", |look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
        .dark(|look| look.when_data("active", |look| look.bg(theme().foreground.opacity(0.1))))
}

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn data_active_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("");
    }
    None
}

struct MenuToggleIcon {
    key: Key,
}

component!(MenuToggleIcon);

impl MenuToggleIcon {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MenuToggleIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let top = cn([
            bar_look(),
            Look::new()
                .translate_y(px(-7.0))
                .group_data("button", "aria-expanded", |look| {
                    look.translate_y(px(0.0)).rotate(315.0)
                }),
        ]);
        let middle = cn([
            bar_look(),
            Look::new().group_data("button", "aria-expanded", |look| look.rotate(45.0)),
        ]);
        let bottom = cn([
            bar_look(),
            Look::new()
                .translate_y(px(7.0))
                .group_data("button", "aria-expanded", |look| {
                    look.translate_y(px(0.0)).rotate(135.0)
                }),
        ]);
        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
                Look::new().pointer_events_none().size_4(),
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::path("M4 12H20")
                    .look(top)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M4 12H20")
                    .look(middle)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M4 12H20")
                    .look(bottom)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}

pub struct MobileNav {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(MobileNav);
ndekoui_gpui::default_new!(MobileNav);

#[allow(dead_code)]
impl MobileNav {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for MobileNav {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MobileNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let change_open = {
            let is_open = is_open.clone();
            move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open)
        };
        let close_menu = use_callback(window, cx, {
            let is_open = is_open.clone();
            move |()| is_open.set(false)
        });

        let menu_label = menu_label_of(is_open());
        let trigger_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
            Look::new().md(|look| look.hidden()),
        ]);
        let caller_looks = look.unwrap_or_default();
        let content_look = cn([
            Look::new().w(rems(11.0)).p_1().md(|look| look.hidden()),
            caller_looks,
        ]);
        let root = Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(menu_label)
                    .child(MenuToggleIcon::new()),
            )
            .child(
                PopoverContent::new()
                    .look(content_look)
                    .align(Align::Start)
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Navigation)
                            .aria_label("Main")
                            .children(children),
                    ),
            );
        provide(CloseMenu(close_menu), root)
    }
}

pub struct MobileNavLink {
    key: Key,
    href: &'static str,
    is_active: bool,
    on_click: Option<Callback<()>>,
    children: Vec<AnyElement>,
}

component!(MobileNavLink);
ndekoui_gpui::default_new!(MobileNavLink);

#[allow(dead_code)]
impl MobileNavLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            href: "",
            is_active: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn href(mut self, href: &'static str) -> Self {
        self.href = href;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for MobileNavLink {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MobileNavLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            href,
            is_active,
            on_click,
            children,
            ..
        } = self;

        let close_menu = try_use_context::<CloseMenu>(window, cx);
        let follow = {
            let href = href;
            move |_: ClickEvent| {
                if is_placeholder_href(href) {
                    prevent_default();
                }
                if let Some(on_click) = on_click.clone() {
                    on_click.call(());
                }
                if let Some(CloseMenu(close)) = close_menu.clone() {
                    close.call(());
                }
            }
        };
        let look = cn([menu_item(), link_row_look()]);
        html::anchor()
            .look(look)
            .href(href)
            .when_some(aria_current_of(is_active), |parent, text| {
                parent.aria_current(text)
            })
            .data("active", data_active_of(is_active).is_some())
            .data("active=false", !data_active_of(is_active).is_some())
            .data("active=true", data_active_of(is_active).is_some())
            .on_click(follow)
            .children(children)
    }
}

pub struct MobileNavLinks {
    key: Key,
    links: &'static [NavLinkItem],
    active_label: String,
    on_navigate: EventHandler<String>,
    shows_icons: bool,
}

component!(MobileNavLinks);

#[allow(dead_code)]
impl MobileNavLinks {
    #[track_caller]
    pub fn new(links: &'static [NavLinkItem]) -> Self {
        Self {
            key: Key::here(),
            links,
            active_label: String::new(),
            on_navigate: Callback::new(|_| {}),
            shows_icons: false,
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

    pub fn shows_icons(mut self, shows_icons: bool) -> Self {
        self.shows_icons = shows_icons;
        self
    }
}

impl RenderOnce for MobileNavLinks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            links,
            active_label,
            on_navigate,
            shows_icons,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .children(links.iter().map(|link| {
                div().id(link.label).child(
                    MobileNavLink::new()
                        .href(link.href)
                        .is_active(link.label == active_label)
                        .on_click({
                            let link = link;
                            let on_navigate = on_navigate.clone();
                            move |()| on_navigate.call(link.label.to_string())
                        })
                        .when(shows_icons, |parent| parent.child(NavLinkIcon::new(link)))
                        .child(link.label),
                )
            }))
    }
}

pub struct MobileNavHeading {
    key: Key,
    children: Vec<AnyElement>,
}

component!(MobileNavHeading);
ndekoui_gpui::default_new!(MobileNavHeading);

#[allow(dead_code)]
impl MobileNavHeading {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for MobileNavHeading {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MobileNavHeading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div().look(menu_label()).children(children)
    }
}

pub struct MobileNavSeparator {
    key: Key,
}

component!(MobileNavSeparator);
ndekoui_gpui::default_new!(MobileNavSeparator);

#[allow(dead_code)]
impl MobileNavSeparator {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MobileNavSeparator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(menu_separator()).role(Role::Splitter)
    }
}
