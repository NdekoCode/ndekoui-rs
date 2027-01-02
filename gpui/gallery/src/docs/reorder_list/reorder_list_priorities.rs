use ndekoui_gpui::prelude::*;

use crate::components::core::reorder_list::ReorderList;

#[derive(Clone, Copy, PartialEq)]
struct Priority {
    id: &'static str,
    title: &'static str,
    owner: &'static str,
}

const PRIORITIES: [Priority; 4] = [
    Priority {
        id: "billing",
        title: "Ship the new billing page",
        owner: "Amara Okafor",
    },
    Priority {
        id: "onboarding",
        title: "Shorten onboarding to three steps",
        owner: "Léo Martin",
    },
    Priority {
        id: "search",
        title: "Fix slow search on large workspaces",
        owner: "Sofia Brandt",
    },
    Priority {
        id: "export",
        title: "Add CSV export to reports",
        owner: "Kenji Mori",
    },
];

fn key_of(priority: Priority) -> String {
    priority.id.to_string()
}

fn label_of(priority: Priority) -> String {
    priority.title.to_string()
}

fn render_priority(priority: Priority) -> AnyElement {
    div()
        .look(Look::new().flex().flex_col())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .truncate()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(priority.title),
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
                .child(priority.owner),
        )
        .into_any_element()
}

pub struct ReorderListPriorities {
    key: Key,
}

component!(ReorderListPriorities);
ndekoui_gpui::default_new!(ReorderListPriorities);

#[allow(dead_code)]
impl ReorderListPriorities {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReorderListPriorities {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let priorities = use_signal(window, cx, || PRIORITIES.to_vec());
        ReorderList::new()
            .look(Look::new().w_full().max_w_96())
            .aria_label("Priorities this week")
            .items(priorities())
            .on_reorder(move |next: Vec<Priority>| priorities.set(next))
            .get_key(key_of)
            .get_label(label_of)
            .render_item(render_priority)
    }
}
