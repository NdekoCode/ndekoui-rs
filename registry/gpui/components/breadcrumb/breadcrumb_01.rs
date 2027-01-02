use ndekoui_gpui::menu::MenuLinkItem;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_item;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

const HIDDEN_PAGES: [&str; 3] = ["Documentation", "Themes", "GitHub"];

fn menu_trigger_look() -> Look {
    Look::new()
        .flex()
        .rounded(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("popup-open", |look| look.text_color(theme().foreground))
}

pub struct Breadcrumb01 {
    key: Key,
}

component!(Breadcrumb01);
ndekoui_gpui::default_new!(Breadcrumb01);

#[allow(dead_code)]
impl Breadcrumb01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Breadcrumb01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Breadcrumb::new().child(
            BreadcrumbList::new()
                .child(BreadcrumbItem::new().child(BreadcrumbLink::new().href("#").child("Home")))
                .child(BreadcrumbSeparator::new())
                .child(
                    BreadcrumbItem::new().child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(menu_trigger_look())
                                    .aria_label("Show hidden pages")
                                    .child(BreadcrumbEllipsis::new()),
                            )
                            .child(DropdownMenuContent::new().children(
                                HIDDEN_PAGES.into_iter().map(|page| {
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
                .child(BreadcrumbSeparator::new())
                .child(
                    BreadcrumbItem::new()
                        .child(BreadcrumbLink::new().href("#").child("Components")),
                )
                .child(BreadcrumbSeparator::new())
                .child(BreadcrumbItem::new().child(BreadcrumbPage::new().child("Breadcrumb"))),
        )
    }
}
