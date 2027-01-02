pub mod bottom_bar;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod top_bar;

use gpui::Role;
use ndekoui_gpui::icons::FolderIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::bottom_bar::BottomBar;
use self::data::Entry;
use self::glyphs::icon_of;
use self::model::{Page, Shell};
use self::top_bar::TopBar;

fn title_look() -> Look {
    Look::new()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn title_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through();
    }
    Look::new().text_color(theme().foreground)
}

struct EntryRow {
    key: Key,
    entry: &'static Entry,
    shell: Signal<Shell>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(entry: &'static Entry, shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            entry,
            shell,
        }
    }
}

impl RenderOnce for EntryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, shell, .. } = self;

        let shell = shell;
        let is_done = shell.read().is_done(entry.title);
        let is_task = entry.page == Page::Today;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_3()
                    .transition(Moves::COLORS, 150, Curve::Default)
                    .hover(|look| look.bg(theme().foreground.opacity(0.02))),
            )
            .map(|parent| {
                if is_task {
                    return parent.child(
                        Checkbox::new()
                            .checked(is_done)
                            .aria_label(format!("Done: {}", entry.title))
                            .on_checked_change(move |_: bool| {
                                shell.write().toggle_done(entry.title)
                            }),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .svg_look(|look| look.size_4()),
                        )
                        .data("aria-hidden", true)
                        .child(icon_of(entry.page).draw().into_any_element()),
                )
            })
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(cn([title_look(), title_look_of(is_done)]))
                            .child(entry.title),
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
                            .child(entry.hint),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(entry.meta),
            )
    }
}

struct Rooms {
    key: Key,
    shell: Signal<Shell>,
}

component!(Rooms);

impl Rooms {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for Rooms {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let workspace = shell.read().workspace();
        let current = shell.read().room;
        Sidebar::new().label("Projects").width("14rem").child(
            SidebarContent::new().child(
                SidebarGroup::new()
                    .child(SidebarGroupLabel::new().child(workspace.name))
                    .when(workspace.rooms.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("No project here yet."),
                        )
                    })
                    .child(
                        SidebarMenu::new().children(workspace.rooms.iter().copied().map(|room| {
                            SidebarMenuItem::new().key(room).child(
                                SidebarMenuButton::new()
                                    .is_active(current == Some(room))
                                    .on_click({
                                        let room = room;
                                        let shell = shell.clone();
                                        move |_| shell.write().open_room(room)
                                    })
                                    .child(FolderIcon::new())
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(room),
                                    ),
                            )
                        })),
                    ),
            ),
        )
    }
}

pub struct AppShells08 {
    key: Key,
}

component!(AppShells08);
ndekoui_gpui::default_new!(AppShells08);

#[allow(dead_code)]
impl AppShells08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shell = use_signal(window, cx, Shell::new);
        let workspace = shell.read().workspace();
        let title = shell.read().title();
        let page = shell.read().page;
        let entries = shell.read().entries();
        let message = shell.read().spoken.clone();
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
                    .look(Look::new().h_full().flex_col())
                    .child(TopBar::new(shell))
                    .child(
                        div()
                            .look(Look::new().flex().min_h_0().flex_1())
                            .child(Rooms::new(shell))
                            .child(
                                SidebarInset::new().child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mx_auto()
                                                .flex()
                                                .min_h_0()
                                                .w_full()
                                                .max_w(rems(42.0))
                                                .flex_1()
                                                .flex_col()
                                                .gap_4()
                                                .overflow_y_scroll()
                                                .px_4()
                                                .py_6(),
                                        )
                                        .role(Role::Main)
                                        .child(
                                            div()
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_xl()
                                                                .line_height(rems(1.75))
                                                                .font_weight(FontWeight::SEMIBOLD),
                                                        )
                                                        .child(title),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(format!(
                                                            "{}, {}",
                                                            workspace.name, workspace.plan
                                                        )),
                                                ),
                                        )
                                        .map(|parent| {
                                            if entries.is_empty() {
                                                return parent.child(
                                                    EmptyState::new()
                                                        .title("Nothing here yet")
                                                        .description(page.empty_hint()),
                                                );
                                            }
                                            parent.child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().card)
                                                            .ring(theme().hairline, theme().border)
                                                            .flex()
                                                            .flex_col()
                                                            .overflow_hidden()
                                                            .rounded(theme().radius_xl)
                                                            .py_1()
                                                            .shadow_css(&[BoxShadow::new(
                                                                px(0.0),
                                                                px(1.0),
                                                                black().opacity(0.04),
                                                            )
                                                            .blur_radius(px(2.0))]),
                                                    )
                                                    .role(Role::List)
                                                    .children(entries.into_iter().map(|entry| {
                                                        EntryRow::new(entry, shell).key(format!(
                                                            "{}-{}",
                                                            workspace.id, entry.title
                                                        ))
                                                    })),
                                            )
                                        }),
                                ),
                            ),
                    )
                    .child(BottomBar::new(shell)),
            )
            .child(LiveRegion::new().message(message))
    }
}
