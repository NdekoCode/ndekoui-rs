use ndekoui_gpui::icons::{BellIcon, CheckIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::InboxItem;
use super::inbox_list::{InboxList, unread_label_of};

const DOT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Inbox, nothing unread".to_string();
    }
    if unread_count == 1 {
        return "Inbox, 1 unread".to_string();
    }
    format!("Inbox, {unread_count} unread")
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

pub struct InboxPopover {
    key: Key,
    items: Signal<Vec<InboxItem>>,
    on_mark_all_read: EventHandler<()>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxPopover);

#[allow(dead_code)]
impl InboxPopover {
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

impl RenderOnce for InboxPopover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            on_mark_all_read,
            on_open,
            on_toggle_read,
            on_archive,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_open = use_signal(window, cx, || false);
        let unread_count = unread_count_of(&items.read());
        let has_unread = unread_count > 0;
        let dot_motion = dot_motion_of(should_reduce_motion());
        let dot = use_presence(window, cx, has_unread, dot_motion);
        let bell_label = bell_label_of(unread_count);
        let unread_label = unread_label_of(unread_count);
        let change_open = {
            let is_open = is_open.clone();
            move |(next_open, _reason): (bool, OpenChangeReason)| {
                is_open.set(next_open);
            }
        };
        let open_item = {
            let is_open = is_open.clone();
            move |item_id: &'static str| {
                is_open.set(false);
                on_open.call(item_id);
            }
        };
        let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([
            trigger_variants,
            Look::new().text_color(theme().muted_foreground),
        ]);
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(bell_label)
                    .child(BellIcon::new())
                    .when(dot.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .bg(theme().primary)
                                        .ring(px(2.0), theme().background)
                                        .absolute()
                                        .top_1()
                                        .right_1()
                                        .size_2()
                                        .rounded_full(),
                                    dot.look(),
                                ]))
                                .data("aria-hidden", true)
                                .carried(dot),
                        )
                    }),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w(rems(26.0)).max_w(vw(100.0) + px(-16.0)).p_0())
                    .align(Align::End)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_11()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .pl_4()
                                    .pr_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().gap_2())
                                    .child(
                                        PopoverTitle::new()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(relative(1.0))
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
                                            .child(unread_label),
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
                        InboxList::new(items)
                            .list_look(Look::new().max_h_96().overflow_y_scroll())
                            .on_open(open_item)
                            .on_toggle_read(move |event| on_toggle_read.call(event))
                            .on_archive(move |event| on_archive.call(event)),
                    ),
            )
    }
}
