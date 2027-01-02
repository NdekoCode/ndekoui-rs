use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};

pub struct BreadcrumbDemo {
    key: Key,
}

component!(BreadcrumbDemo);
ndekoui_gpui::default_new!(BreadcrumbDemo);

#[allow(dead_code)]
impl BreadcrumbDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BreadcrumbDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_5())
            .child(
                Breadcrumb::new().child(
                    BreadcrumbList::new()
                        .child(
                            BreadcrumbItem::new()
                                .child(BreadcrumbLink::new().href("#crumb-atlas").child("Atlas")),
                        )
                        .child(BreadcrumbSeparator::new())
                        .child(
                            BreadcrumbItem::new().child(
                                BreadcrumbLink::new()
                                    .href("#crumb-projects")
                                    .child("Projects"),
                            ),
                        )
                        .child(BreadcrumbSeparator::new())
                        .child(
                            BreadcrumbItem::new()
                                .child(BreadcrumbPage::new().child("Website redesign")),
                        ),
                ),
            )
            .child(
                Breadcrumb::new()
                    .aria_label("Breadcrumb with hidden levels")
                    .child(
                        BreadcrumbList::new()
                            .child(
                                BreadcrumbItem::new().child(
                                    BreadcrumbLink::new()
                                        .href("#crumb-atlas-docs")
                                        .child("Atlas"),
                                ),
                            )
                            .child(BreadcrumbSeparator::new())
                            .child(BreadcrumbItem::new().child(BreadcrumbEllipsis::new()))
                            .child(BreadcrumbSeparator::new())
                            .child(
                                BreadcrumbItem::new().child(
                                    BreadcrumbLink::new().href("#crumb-design").child("Design"),
                                ),
                            )
                            .child(BreadcrumbSeparator::new())
                            .child(
                                BreadcrumbItem::new()
                                    .child(BreadcrumbPage::new().child("Hero section")),
                            ),
                    ),
            )
    }
}
