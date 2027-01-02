use ndekoui_gpui::icons::{ChevronsLeftIcon, ChevronsRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, PageView};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarRail, use_sidebar,
};

const MAIN: [&str; 6] = ["inbox", "tasks", "orders", "customers", "reports", "files"];

fn fold_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Collapse";
    }
    "Expand"
}

struct FoldButton {
    key: Key,
}

component!(FoldButton);

impl FoldButton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FoldButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sidebar = use_sidebar(window, cx);
        let is_open = sidebar.is_open();
        let label = fold_label_of(is_open);
        SidebarMenuItem::new().child(
            SidebarMenuButton::new()
                .tooltip(label)
                .aria_expanded(is_open)
                .on_click(move |_| sidebar.toggle())
                .map(|parent| {
                    if is_open {
                        return parent.child(ChevronsLeftIcon::new());
                    }
                    parent.child(ChevronsRightIcon::new())
                })
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(label),
                )
                .child(
                    KbdGroup::new()
                        .child(Kbd::new().child("Ctrl"))
                        .child(Kbd::new().child("B")),
                ),
        )
    }
}

pub struct Sidebar02 {
    key: Key,
}

component!(Sidebar02);
ndekoui_gpui::default_new!(Sidebar02);

#[allow(dead_code)]
impl Sidebar02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "orders".to_string());
        let is_open = use_signal(window, cx, || true);
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .open(is_open())
                .on_open_change(move |next: bool| is_open.set(next))
                .child(
                    Sidebar::new()
                        .collapsible(SidebarCollapsible::Icon)
                        .label("Halden navigation")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
                        .child(
                            SidebarContent::new().child(
                                SidebarGroup::new().child(
                                    SidebarMenu::new().children(
                                        pages_of(&MAIN)
                                            .into_iter()
                                            .map(|page| PageButton::new(page, active).key(page.id)),
                                    ),
                                ),
                            ),
                        )
                        .child(
                            SidebarFooter::new().child(SidebarMenu::new().child(FoldButton::new())),
                        )
                        .child(SidebarRail::new()),
                )
                .child(
                    SidebarInset::new()
                        .children(PageView::new(page_of(&active())).roots(window, cx)),
                ),
        )
    }
}
