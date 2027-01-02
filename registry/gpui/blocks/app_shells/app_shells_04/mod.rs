pub mod area_rail;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod records;

use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::area_rail::{AreaRail, AreaTabs};
use self::data::TEAM;
use self::glyphs::icon_of_view;
use self::model::{Desk, View};
use self::records::RecordsPage;

struct ViewItem {
    key: Key,
    view: View,
    desk: Signal<Desk>,
}

component!(ViewItem);

impl ViewItem {
    #[track_caller]
    pub fn new(view: View, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            view,
            desk,
        }
    }
}

impl RenderOnce for ViewItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, desk, .. } = self;

        let desk = desk;
        let is_active = desk.read().view() == view;
        let count = desk.read().count(view);
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .is_active(is_active)
                    .on_click({
                        let view = view.clone();
                        move |_| desk.write().open_view(view)
                    })
                    .child(icon_of_view(view).draw().into_any_element())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(view.label()),
                    ),
            )
            .when(count > 0, |parent| {
                parent.child(SidebarMenuBadge::new().child(count.to_string()))
            })
    }
}

pub struct AppShells04 {
    key: Key,
}

component!(AppShells04);
ndekoui_gpui::default_new!(AppShells04);

#[allow(dead_code)]
impl AppShells04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Desk::new);
        let area = desk.read().area;
        let message = desk.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .h(vh(100.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .child(AreaRail::new(desk))
                    .child(
                        Sidebar::new()
                            .label("Views")
                            .width("14rem")
                            .child(
                                SidebarHeader::new().child(AreaTabs::new(desk)).child(
                                    div()
                                        .look(Look::new().flex().flex_col().px_2().pt_1p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(area.label()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(area.hint()),
                                        ),
                                ),
                            )
                            .child(SidebarContent::new().child(
                                SidebarGroup::new().child(
                                    SidebarMenu::new().children(
                                        area.views().iter().copied().map(|view| {
                                            ViewItem::new(view, desk).key(view.label())
                                        }),
                                    ),
                                ),
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_4()
                                            .py_3()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(TEAM),
                            ),
                    )
                    .child(SidebarInset::new().children(RecordsPage::new(desk).roots(window, cx))),
            )
            .child(LiveRegion::new().message(message))
    }
}
