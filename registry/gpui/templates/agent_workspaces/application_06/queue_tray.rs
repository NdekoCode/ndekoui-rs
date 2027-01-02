use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;

use super::session::Outgoing;

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn item_key_of(item: &Outgoing) -> String {
    item.id.to_string()
}

fn position_in(queue: &[Outgoing], id: usize) -> Option<usize> {
    let index = queue.iter().position(|item| item.id == id)?;
    Some(index + 1)
}

struct QueueRow {
    key: Key,
    item: Outgoing,
    position: Option<usize>,
    on_remove: EventHandler<usize>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(QueueRow);

impl QueueRow {
    #[track_caller]
    pub fn new(item: Outgoing, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            position: None,
            on_remove: Callback::new(|_| {}),
            presence,
            motion,
        }
    }

    pub fn position(mut self, position: Option<usize>) -> Self {
        self.position = position;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(usize) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for QueueRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            position,
            on_remove,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let kept_position = use_signal(window, cx, || 1_usize);
        let id = item.id;
        let shown_position = position.unwrap_or(kept_position());
        use_reactive_effect(window, cx, (position,), move |(position,)| {
            if let Some(current) = position {
                kept_position.set(current);
            }
        });
        let label = format!("Remove from the queue: {}", item.text);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .items_center()
                            .gap_2()
                            .pl_2()
                            .pr_1()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_3()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(shown_position.to_string()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(item.text.clone()),
                    )
                    .child(
                        html::button()
                            .look(remove_look())
                            .aria_label(label)
                            .on_click(move |_| on_remove.call(id))
                            .child(XIcon::new().look(Look::new().size_3p5())),
                    ),
            )
            .carried(presence)
    }
}

pub struct QueueTray {
    key: Key,
    queue: Vec<Outgoing>,
    on_remove: EventHandler<usize>,
}

component!(QueueTray);

#[allow(dead_code)]
impl QueueTray {
    #[track_caller]
    pub fn new(queue: Vec<Outgoing>) -> Self {
        Self {
            key: Key::here(),
            queue,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(usize) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for QueueTray {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            queue, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &queue, item_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let count = count_of(queue.len(), "message", None);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .mb_2()
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .p_1(),
            )
            .role(Role::Region)
            .aria_label("Queued messages")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_2()
                            .pt_1()
                            .pb_0p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Up next")
                    .child(div().look(Look::new().tabular()).child(count)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        QueueRow::new(row.item.clone(), row.presence, motion)
                            .key(row.key.clone())
                            .position(position_in(&queue, row.item.id))
                            .on_remove({
                                let on_remove = on_remove.clone();
                                move |event| on_remove.call(event)
                            })
                    })),
            )
    }
}
