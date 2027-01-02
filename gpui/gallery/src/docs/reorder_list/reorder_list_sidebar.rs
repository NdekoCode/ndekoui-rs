use ndekoui_gpui::icons::{CalendarIcon, ChartLineIcon, Icon, InboxIcon, LayersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::reorder_list::ReorderList;

#[derive(Clone, Copy)]
struct Shortcut {
    id: &'static str,
    name: &'static str,
    icon: Icon,
}

impl PartialEq for Shortcut {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

const SHORTCUTS: [Shortcut; 4] = [
    Shortcut {
        id: "inbox",
        name: "Inbox",
        icon: InboxIcon,
    },
    Shortcut {
        id: "projects",
        name: "Projects",
        icon: LayersIcon,
    },
    Shortcut {
        id: "calendar",
        name: "Calendar",
        icon: CalendarIcon,
    },
    Shortcut {
        id: "reports",
        name: "Reports",
        icon: ChartLineIcon,
    },
];

fn key_of(shortcut: Shortcut) -> String {
    shortcut.id.to_string()
}

fn label_of(shortcut: Shortcut) -> String {
    shortcut.name.to_string()
}

fn render_shortcut(shortcut: Shortcut) -> AnyElement {
    let icon = (shortcut.icon)
        .draw()
        .look(Look::new().size_3p5())
        .into_any_element();
    div()
        .look(Look::new().flex().items_center().gap_2p5())
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .size_7()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_md),
                )
                .child(icon),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(shortcut.name),
        )
        .into_any_element()
}

pub struct ReorderListSidebar {
    key: Key,
}

component!(ReorderListSidebar);
ndekoui_gpui::default_new!(ReorderListSidebar);

#[allow(dead_code)]
impl ReorderListSidebar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReorderListSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shortcuts = use_signal(window, cx, || SHORTCUTS.to_vec());
        div()
            .look(Look::new().flex().w_full().max_w_64().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Sidebar order"),
            )
            .child(
                ReorderList::new()
                    .aria_label("Sidebar order")
                    .items(shortcuts())
                    .on_reorder(move |next: Vec<Shortcut>| shortcuts.set(next))
                    .get_key(key_of)
                    .get_label(label_of)
                    .render_item(render_shortcut),
            )
    }
}
