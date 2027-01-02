pub mod data;
pub mod inbox_glyphs;
pub mod inbox_row;

use gpui::Role;
use ndekoui_gpui::icons::{BellIcon, CheckIcon, ChevronRightIcon, InboxIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use self::data::{ASSIGNED_TASKS, INBOX, InboxItem, TEAM_KEY, WORKSPACE_NAME};
use self::inbox_glyphs::IssueTypeGem;
use self::inbox_row::InboxRow;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const DOT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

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

fn unread_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

fn mark_read(items: &mut [InboxItem], item_id: &str) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = false;
        }
    }
}

fn toggle_read(items: &mut [InboxItem], item_id: &str) {
    let found = items.iter_mut().find(|item| item.id == item_id);
    let Some(item) = found else {
        return;
    };
    item.is_unread = !item.is_unread;
}

fn mark_all_read(items: &mut [InboxItem]) {
    for item in items.iter_mut() {
        item.is_unread = false;
    }
}

fn key_of(item: &InboxItem) -> &'static str {
    item.id
}

struct InboxPane {
    key: Key,
    items: Vec<InboxItem>,
    presence: PresenceRow,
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
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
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
        div()
            .look(cn([
                Look::new().max_h_96().overflow_y_scroll().px_1p5().pb_1p5(),
                presence.look(),
            ]))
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

struct InboxBody {
    key: Key,
    items: Signal<Vec<InboxItem>>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxBody);

impl InboxBody {
    #[track_caller]
    pub fn new(items: Signal<Vec<InboxItem>>) -> Self {
        Self {
            key: Key::here(),
            items,
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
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

impl RenderOnce for InboxBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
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

pub struct Notifications01 {
    key: Key,
}

component!(Notifications01);
ndekoui_gpui::default_new!(Notifications01);

#[allow(dead_code)]
impl Notifications01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notifications01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let items = use_signal(window, cx, || INBOX.to_vec());
        let unread_count = unread_count_of(&items.read());
        let has_unread = unread_count > 0;
        let dot_motion = dot_motion_of(should_reduce_motion());
        let dot = use_presence(window, cx, has_unread, dot_motion);
        let bell_label = bell_label_of(unread_count);
        let unread_label = unread_label_of(unread_count);
        let open = {
            let items = items.clone();
            move |item_id: &'static str| {
                let mut current = items.write();
                mark_read(&mut current, item_id);
            }
        };
        let toggle = {
            let items = items.clone();
            move |item_id: &'static str| {
                let mut current = items.write();
                toggle_read(&mut current, item_id);
            }
        };
        let archive = {
            let items = items.clone();
            move |item_id: &'static str| {
                let mut current = items.write();
                current.retain(|item| item.id != item_id);
            }
        };
        let read_all = {
            let items = items.clone();
            move |_| {
                let mut current = items.write();
                mark_all_read(&mut current);
            }
        };
        let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = trigger_variants;
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h_11()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Navigation)
                            .aria_label("Breadcrumb")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(WORKSPACE_NAME),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                    .child("My issues"),
                            ),
                    )
                    .child(
                        Popover::new()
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
                                    .look(
                                        Look::new()
                                            .w(rems(26.0))
                                            .max_w(vw(100.0) + px(-16.0))
                                            .p_0(),
                                    )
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
                                                    .look(
                                                        Look::new().flex().items_baseline().gap_2(),
                                                    )
                                                    .child(
                                                        PopoverTitle::new()
                                                            .look(
                                                                Look::new()
                                                                    .text_size(px(13.0))
                                                                    .line_height(relative(1.0))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    ),
                                                            )
                                                            .child("Inbox"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(unread_label),
                                                    ),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .disabled(!has_unread)
                                                    .on_click(read_all)
                                                    .child(CheckIcon::new())
                                                    .child("Mark all as read"),
                                            ),
                                    )
                                    .child(
                                        InboxBody::new(items)
                                            .on_open(open)
                                            .on_toggle_read(toggle)
                                            .on_archive(archive),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .w_full()
                            .max_w(rems(42.0))
                            .px_4()
                            .py_8()
                            .sm(|look| look.px_6()),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("My issues"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("Assigned to you in {WORKSPACE_NAME} Web")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .children_look(|look| {
                                        look.not_last(|look| {
                                            look.border_b(theme().hairline)
                                                .border_color(theme().border)
                                        })
                                    })
                                    .mt_4()
                                    .overflow_hidden()
                                    .rounded(theme().radius_xl)
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .role(Role::List)
                            .children(ASSIGNED_TASKS.iter().map(|task| {
                                div()
                                    .id(task.number.to_string())
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_11()
                                            .items_center()
                                            .gap_3()
                                            .px_3()
                                            .text_size(px(13.0)),
                                    )
                                    .child(IssueTypeGem::new(task.issue_type))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w(rems(3.5))
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!("{TEAM_KEY}-{}", task.number)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(task.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .hidden()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .sm(|look| look.block()),
                                            )
                                            .child(task.status),
                                    )
                            })),
                    ),
            )
    }
}
