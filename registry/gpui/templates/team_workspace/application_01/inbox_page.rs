use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{InboxItem, WORKSPACE_NAME};
use super::inbox_list::{InboxList, unread_label_of};

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

pub struct InboxPage {
    key: Key,
    items: Signal<Vec<InboxItem>>,
    on_mark_all_read: EventHandler<()>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxPage);

#[allow(dead_code)]
impl InboxPage {
    #[track_caller]
    pub fn new(items: Signal<Vec<InboxItem>>) -> Self {
        Self {
            key: Key::here(),
            items,
            on_mark_all_read: Callback::new(|_| {}),
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn on_mark_all_read(mut self, on_mark_all_read: impl Fn(()) + 'static) -> Self {
        self.on_mark_all_read = Callback::new(on_mark_all_read);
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

impl RenderOnce for InboxPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            items,
            on_mark_all_read,
            on_open,
            on_toggle_read,
            on_archive,
            ..
        } = self;

        let unread_count = unread_count_of(&items.read());
        let has_unread = unread_count > 0;
        let unread_label = unread_label_of(unread_count);
        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .w_full()
                            .max_w(rems(42.0))
                            .px_4()
                            .py_6()
                            .sm(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Inbox"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!("{unread_label} · {WORKSPACE_NAME}")),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(!has_unread)
                                    .on_click(move |_| on_mark_all_read.call(()))
                                    .child(CheckIcon::new())
                                    .child("Mark all as read"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .mt_4()
                                    .rounded(theme().radius_xl)
                                    .pt_1p5()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .child(
                                InboxList::new(items)
                                    .on_open(move |event| on_open.call(event))
                                    .on_toggle_read(move |event| on_toggle_read.call(event))
                                    .on_archive(move |event| on_archive.call(event)),
                            ),
                    ),
            )
    }
}
