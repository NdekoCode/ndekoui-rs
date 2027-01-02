use ndekoui_gpui::menu::MenuLinkItem;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_item;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

use super::parts::ghost_select::{GhostSelect, GhostSelectOption};
use super::parts::logo::Logo;
use super::parts::notification_menu::NotificationMenu;
use super::parts::user_menu::UserMenu;

const PARENT_PAGES: [&str; 2] = ["Personal account", "Projects"];

const PROJECTS: [GhostSelectOption; 2] = [
    GhostSelectOption {
        value: "main",
        label: "Main project",
    },
    GhostSelectOption {
        value: "side",
        label: "Side project",
    },
];

fn menu_trigger_look() -> Look {
    Look::new()
        .flex()
        .rounded(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("popup-open", |look| look.text_color(theme().foreground))
}

pub struct Navbar07 {
    key: Key,
}

component!(Navbar07);
ndekoui_gpui::default_new!(Navbar07);

#[allow(dead_code)]
impl Navbar07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        Breadcrumb::new().child(
                            BreadcrumbList::new()
                                .child(
                                    BreadcrumbItem::new().child(
                                        BreadcrumbLink::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .flex()
                                                    .rounded(px(9.0)),
                                            )
                                            .href("#")
                                            .aria_label("Home")
                                            .child(Logo::new()),
                                    ),
                                )
                                .child(BreadcrumbSeparator::new().child("/"))
                                .child(
                                    BreadcrumbItem::new()
                                        .look(Look::new().md(|look| look.hidden()))
                                        .child(
                                            DropdownMenu::new()
                                                .child(
                                                    DropdownMenuTrigger::new()
                                                        .look(menu_trigger_look())
                                                        .aria_label("Show parent pages")
                                                        .child(BreadcrumbEllipsis::new()),
                                                )
                                                .child(DropdownMenuContent::new().children(
                                                    PARENT_PAGES.into_iter().map(|page| {
                                                        MenuLinkItem::new()
                                                            .key(page)
                                                            .look(menu_item())
                                                            .href("#")
                                                            .close_on_click(true)
                                                            .child(page)
                                                    }),
                                                )),
                                        ),
                                )
                                .child(
                                    BreadcrumbItem::new()
                                        .look(Look::new().max_md(|look| look.hidden()))
                                        .child(
                                            BreadcrumbLink::new()
                                                .href("#")
                                                .child("Personal account"),
                                        ),
                                )
                                .child(
                                    BreadcrumbSeparator::new()
                                        .look(Look::new().max_md(|look| look.hidden()))
                                        .child("/"),
                                )
                                .child(
                                    BreadcrumbItem::new()
                                        .look(Look::new().max_md(|look| look.hidden()))
                                        .child(BreadcrumbLink::new().href("#").child("Projects")),
                                )
                                .child(BreadcrumbSeparator::new().child("/"))
                                .child(
                                    BreadcrumbItem::new().child(
                                        GhostSelect::new(&PROJECTS)
                                            .look(Look::new().px_1p5())
                                            .default_value("main")
                                            .label("Select project"),
                                    ),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_4())
                            .child(NotificationMenu::new())
                            .child(UserMenu::new()),
                    ),
            )
    }
}
