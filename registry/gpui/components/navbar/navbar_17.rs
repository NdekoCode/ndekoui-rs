use ndekoui_gpui::icons::{BookmarkIcon, HomeIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::date_picker::DatePicker;
use super::parts::filters::Filters;

pub struct Navbar17 {
    key: Key,
}

component!(Navbar17);
ndekoui_gpui::default_new!(Navbar17);

#[allow(dead_code)]
impl Navbar17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar17 {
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
                            .gap_2()
                            .sm(|look| look.gap_4()),
                    )
                    .child(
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
                                .child(BreadcrumbSeparator::new())
                                .child(
                                    BreadcrumbItem::new()
                                        .child(BreadcrumbPage::new().child("Reports")),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(DatePicker::new())
                            .child(Filters::new())
                            .child(
                                Button::new()
                                    .look(Look::new().max_sm(|look| look.aspect_square().px_0()))
                                    .variant(ButtonVariant::Outline)
                                    .child(
                                        BookmarkIcon::new()
                                            .look(Look::new().text_color(theme().muted_foreground)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().max_sm(|look| look.sr_only()))
                                            .child("Saved"),
                                    ),
                            ),
                    ),
            )
    }
}
