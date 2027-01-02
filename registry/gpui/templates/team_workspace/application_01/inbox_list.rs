use gpui::Role;
use ndekoui_gpui::icons::InboxIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;

use super::data::InboxItem;
use super::inbox_row::InboxRow;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

fn key_of(item: &InboxItem) -> &'static str {
    item.id
}

struct InboxPane {
    key: Key,
    items: Vec<InboxItem>,
    presence: PresenceRow,
    list_look: Look,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxPane);

impl InboxPane {
    #[track_caller]
    pub fn new(items: Vec<InboxItem>, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            items,
            presence,
            list_look: Look::new(),
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn list_look(mut self, list_look: Look) -> Self {
        self.list_look = list_look;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_toggle_read(mut self, on_toggle_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_read = Callback::new(on_toggle_read);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }
}

impl RenderOnce for InboxPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            presence,
            list_look,
            on_open,
            on_toggle_read,
            on_archive,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_MOTION);
        let list = use_presence_list(window, cx, &items, key_of, PresenceMode::Sync);
        let rows = list.rows();
        if items.is_empty() {
            return div()
                .look(presence.look())
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_center()
                                .px_6()
                                .py_10()
                                .text_center(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .keycap_3d()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_9()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_lg),
                                )
                                .child(InboxIcon::new()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .mt_3()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("No notifications"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_1()
                                        .max_w_64()
                                        .text_size(px(13.0))
                                        .balance(),
                                )
                                .child(
                                    "Mentions, assignments and comments on your tasks arrive here",
                                ),
                        ),
                )
                .carried(presence)
                .into_any_element();
        }
        let look = cn([Look::new().px_1p5().pb_1p5(), list_look]);
        div()
            .look(cn([look, presence.look()]))
            .role(Role::List)
            .aria_label("Notifications")
            .children(rows.into_iter().map(|row| {
                InboxRow::new(row.item, row.presence)
                    .key(row.key)
                    .on_open({
                        let on_open = on_open.clone();
                        move |event| on_open.call(event)
                    })
                    .on_toggle_read({
                        let on_toggle_read = on_toggle_read.clone();
                        move |event| on_toggle_read.call(event)
                    })
                    .on_archive({
                        let on_archive = on_archive.clone();
                        move |event| on_archive.call(event)
                    })
            }))
            .carried(presence)
            .into_any_element()
    }
}

pub struct InboxList {
    key: Key,
    items: Signal<Vec<InboxItem>>,
    list_look: Look,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxList);

#[allow(dead_code)]
impl InboxList {
    #[track_caller]
    pub fn new(items: Signal<Vec<InboxItem>>) -> Self {
        Self {
            key: Key::here(),
            items,
            list_look: Look::new(),
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn list_look(mut self, list_look: Look) -> Self {
        self.list_look = list_look;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_toggle_read(mut self, on_toggle_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_read = Callback::new(on_toggle_read);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }
}

impl RenderOnce for InboxList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            list_look,
            on_open,
            on_toggle_read,
            on_archive,
            ..
        } = self;

        let current = items.read().clone();
        let swap = use_swap(window, cx, &current, |list: &Vec<InboxItem>| {
            !list.is_empty()
        });
        let panes = swap.rows();
        AnimatedSize::new().child(div().look(Look::new().relative()).children(
            panes.into_iter().map(|pane| {
                InboxPane::new(pane.item, pane.presence)
                    .key(pane.key.to_string())
                    .list_look(list_look.clone())
                    .on_open({
                        let on_open = on_open.clone();
                        move |event| on_open.call(event)
                    })
                    .on_toggle_read({
                        let on_toggle_read = on_toggle_read.clone();
                        move |event| on_toggle_read.call(event)
                    })
                    .on_archive({
                        let on_archive = on_archive.clone();
                        move |event| on_archive.call(event)
                    })
            }),
        ))
    }
}

pub fn unread_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}
