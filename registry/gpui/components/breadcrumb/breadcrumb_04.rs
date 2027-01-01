use ndekoui_gpui::icons::{ComponentIcon, HomeIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

pub struct Breadcrumb04 {
    key: Key,
}

component!(Breadcrumb04);
ndekoui_gpui::default_new!(Breadcrumb04);

#[allow(dead_code)]
impl Breadcrumb04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Breadcrumb04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Breadcrumb::new().child(
            BreadcrumbList::new()
                .child(
                    BreadcrumbItem::new().child(
                        BreadcrumbLink::new()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .href("#")
                            .child(HomeIcon::new().look(Look::new().size_4()))
                            .child("Home"),
                    ),
                )
                .child(BreadcrumbSeparator::new())
                .child(
                    BreadcrumbItem::new().child(
                        BreadcrumbLink::new()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .href("#")
                            .child(ComponentIcon::new().look(Look::new().size_4()))
                            .child("Components"),
                    ),
                )
                .child(BreadcrumbSeparator::new())
                .child(BreadcrumbItem::new().child(BreadcrumbPage::new().child("Breadcrumb"))),
        )
    }
}
