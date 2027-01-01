use ndekoui_gpui::icons::HomeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

pub struct Breadcrumb05 {
    key: Key,
}

component!(Breadcrumb05);
ndekoui_gpui::default_new!(Breadcrumb05);

#[allow(dead_code)]
impl Breadcrumb05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Breadcrumb05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Breadcrumb::new().child(
            BreadcrumbList::new()
                .child(
                    BreadcrumbItem::new().child(
                        BreadcrumbLink::new()
                            .href("#")
                            .aria_label("Home")
                            .child(HomeIcon::new().look(Look::new().size_4())),
                    ),
                )
                .child(BreadcrumbSeparator::new().child("/"))
                .child(
                    BreadcrumbItem::new()
                        .child(BreadcrumbLink::new().href("#").child("Components")),
                )
                .child(BreadcrumbSeparator::new().child("/"))
                .child(BreadcrumbItem::new().child(BreadcrumbPage::new().child("Breadcrumb"))),
        )
    }
}
