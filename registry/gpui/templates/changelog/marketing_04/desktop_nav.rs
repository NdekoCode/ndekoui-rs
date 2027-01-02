use gpui::Role;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::navigation_menu::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

use super::data::{FEATURED_GUIDE, MenuLink, PRODUCT_LINKS, RESOURCE_LINKS, SOLUTION_GROUPS};

impl PartialEq for MenuLink {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn is_current_link(link: &MenuLink) -> bool {
    link.is_current
}

fn resources_trigger_look() -> Look {
    let holds_current_page = RESOURCE_LINKS.iter().any(is_current_link);
    if holds_current_page {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
}

struct IconLink {
    key: Key,
    link: &'static MenuLink,
}

component!(IconLink);

impl IconLink {
    #[track_caller]
    pub fn new(link: &'static MenuLink) -> Self {
        Self {
            key: Key::here(),
            link,
        }
    }
}

impl RenderOnce for IconLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { link, .. } = self;

        NavigationMenuLink::new()
            .look(Look::new().flex_row().items_start().gap_3())
            .href(link.href)
            .active(link.is_current)
            .close_on_click(true)
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child((link.icon).draw().into_any_element()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(link.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(link.description),
                    ),
            )
    }
}

struct ProductPanel {
    key: Key,
}

component!(ProductPanel);

impl ProductPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProductPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_1()
                    .sm(|look| look.w(rems(34.0)).grid_cols(2)),
            )
            .role(Role::List)
            .children(
                PRODUCT_LINKS
                    .iter()
                    .map(|link| div().id(link.title).child(IconLink::new(link))),
            )
    }
}

struct SolutionsPanel {
    key: Key,
}

component!(SolutionsPanel);

impl SolutionsPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SolutionsPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_4()
                    .p_1()
                    .sm(|look| look.w_96().grid_cols(2)),
            )
            .children(SOLUTION_GROUPS.iter().map(|group| {
                div()
                    .id(group.label)
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2p5()
                                    .pt_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(group.label),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(group.links.iter().map(|link| {
                                div().id(link.title).child(
                                    NavigationMenuLink::new()
                                        .look(Look::new().text_color(theme().foreground).py_2())
                                        .href(link.href)
                                        .child(link.title),
                                )
                            })),
                    )
            }))
    }
}

struct ResourcesPanel {
    key: Key,
}

component!(ResourcesPanel);

impl ResourcesPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ResourcesPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().grid().gap_2().sm(|look| {
                look.w(rems(38.0))
                    .grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])
            }))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(
                        RESOURCE_LINKS
                            .iter()
                            .map(|link| div().id(link.title).child(IconLink::new(link))),
                    ),
            )
            .child(
                NavigationMenuLink::new()
                    .look(
                        Look::new()
                            .group("guide")
                            .p_0()
                            .transition(Moves::MOVE, 150, Curve::OutStrong)
                            .hover(|look| look.bg(transparent_black()))
                            .active(|look| look.scale(0.97)),
                    )
                    .href(FEATURED_GUIDE.href)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .h_full()
                                    .flex_col()
                                    .justify_between()
                                    .gap_6()
                                    .rounded(theme().radius_lg)
                                    .p_4()
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .group_hover("guide", |look| {
                                        look.bg(theme().foreground.opacity(0.05))
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(FEATURED_GUIDE.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .balance(),
                                            )
                                            .child(FEATURED_GUIDE.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(FEATURED_GUIDE.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Read the guide")
                                    .child(ArrowRightIcon::new().look(Look::new().size_3p5())),
                            ),
                    ),
            )
    }
}

pub struct DesktopNav {
    key: Key,
}

component!(DesktopNav);
ndekoui_gpui::default_new!(DesktopNav);

#[allow(dead_code)]
impl DesktopNav {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DesktopNav {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            navigation_menu_trigger_style(),
            Look::new().flex_row().py_0(),
        ]);
        NavigationMenu::new()
            .look(Look::new().hidden().md(|look| look.block()))
            .child(
                NavigationMenuList::new()
                    .child(
                        NavigationMenuItem::new()
                            .value("product")
                            .child(NavigationMenuTrigger::new().child("Product"))
                            .child(NavigationMenuContent::new().child(ProductPanel::new())),
                    )
                    .child(
                        NavigationMenuItem::new()
                            .value("solutions")
                            .child(NavigationMenuTrigger::new().child("Solutions"))
                            .child(NavigationMenuContent::new().child(SolutionsPanel::new())),
                    )
                    .child(
                        NavigationMenuItem::new()
                            .value("resources")
                            .child(
                                NavigationMenuTrigger::new()
                                    .look(resources_trigger_look())
                                    .child("Resources"),
                            )
                            .child(NavigationMenuContent::new().child(ResourcesPanel::new())),
                    )
                    .child(
                        NavigationMenuItem::new().child(
                            NavigationMenuLink::new()
                                .look(look)
                                .href("#")
                                .child("Pricing"),
                        ),
                    ),
            )
    }
}
