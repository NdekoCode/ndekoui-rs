use ndekoui_gpui::icons::HomeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

pub struct Breadcrumb07 {
    key: Key,
}

component!(Breadcrumb07);
ndekoui_gpui::default_new!(Breadcrumb07);

#[allow(dead_code)]
impl Breadcrumb07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Breadcrumb07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Breadcrumb::new().child(
            BreadcrumbList::new()
                .look(
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .rounded(theme().radius_lg)
                        .px_3()
                        .py_2()
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                            .blur_radius(px(2.0))]),
                )
                .child(
                    BreadcrumbItem::new().child(
                        BreadcrumbLink::new()
                            .href("#")
                            .aria_label("Home")
                            .child(HomeIcon::new().look(Look::new().size_4())),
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
