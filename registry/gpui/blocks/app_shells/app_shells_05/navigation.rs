use ndekoui_gpui::icons::{PinIcon, PinOffIcon, StoreIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarVariant,
};

use super::data::{Page, SHOP};
use super::glyphs::icon_of;
use super::model::{Shell, children_of, page_of, root_pages};

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

struct PinnedItem {
    key: Key,
    id: &'static str,
    shell: Signal<Shell>,
}

component!(PinnedItem);

impl PinnedItem {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            id: "",
            shell,
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for PinnedItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, shell, .. } = self;

        let shell = shell;
        let label = page_of(id).label;
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .on_click({
                        let id = id;
                        let shell = shell.clone();
                        move |_| shell.write().open(id)
                    })
                    .child(PinIcon::new())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(label),
                    ),
            )
            .child(
                SidebarMenuAction::new()
                    .label(format!("Unpin {label}"))
                    .shows_on_hover(true)
                    .on_click(move |_| shell.write().toggle_pin(id))
                    .child(PinOffIcon::new()),
            )
    }
}

struct RootItem {
    key: Key,
    page: &'static Page,
    shell: Signal<Shell>,
}

component!(RootItem);

impl RootItem {
    #[track_caller]
    pub fn new(page: &'static Page, shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            page,
            shell,
        }
    }
}

impl RenderOnce for RootItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, shell, .. } = self;

        let shell = shell;
        let current = shell.read().page().id;
        let is_inside = shell.read().is_inside(page.id);
        let children = children_of(page.id);
        let is_unfolded = is_inside && !children.is_empty();
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .is_active(current == page.id)
                    .on_click({
                        let page = page;
                        let shell = shell.clone();
                        move |_| shell.write().open(page.id)
                    })
                    .child(icon_of(page.id).draw().into_any_element())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(page.label),
                    ),
            )
            .when(is_unfolded, |parent| {
                parent.child(
                    SidebarMenuSub::new().children(children.into_iter().map(|child| {
                        SidebarMenuSubItem::new().key(child.id).child(
                            SidebarMenuSubButton::new()
                                .is_active(shell.read().is_inside(child.id))
                                .on_click({
                                    let child = child;
                                    let shell = shell.clone();
                                    move |_| shell.write().open(child.id)
                                })
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(child.label),
                                ),
                        )
                    })),
                )
            })
    }
}

pub struct Navigation {
    key: Key,
    shell: Signal<Shell>,
}

component!(Navigation);

#[allow(dead_code)]
impl Navigation {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for Navigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let pinned = shell.read().pinned.clone();
        let has_pinned = !pinned.is_empty();
        Sidebar::new()
            .variant(SidebarVariant::Inset)
            .label("Pages")
            .child(
                SidebarHeader::new().child(
                    div()
                        .look(Look::new().flex().h_9().items_center().gap_2().px_1())
                        .child(
                            div()
                                .look(mark_look())
                                .data("aria-hidden", true)
                                .child(StoreIcon::new()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .truncate()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(SHOP),
                        ),
                ),
            )
            .child(
                SidebarContent::new()
                    .when(has_pinned, |parent| {
                        parent.child(
                            SidebarGroup::new()
                                .child(SidebarGroupLabel::new().child("Pinned"))
                                .child(
                                    SidebarMenu::new().children(
                                        pinned
                                            .into_iter()
                                            .map(|id| PinnedItem::new(shell).key(id).id(id)),
                                    ),
                                ),
                        )
                    })
                    .child(
                        SidebarGroup::new()
                            .child(SidebarGroupLabel::new().child("Kitchen"))
                            .child(
                                SidebarMenu::new().children(
                                    root_pages()
                                        .into_iter()
                                        .map(|page| RootItem::new(page, shell).key(page.id)),
                                ),
                            ),
                    ),
            )
            .child(
                SidebarFooter::new().child(
                    div()
                        .look(Look::new().flex().items_center().gap_2().px_1().py_1())
                        .child(Avatar::new().look(Look::new().size_7()).seed("Ade Bauer"))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Ade Bauer"),
                        ),
                ),
            )
    }
}
