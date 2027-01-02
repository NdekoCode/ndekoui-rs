use gpui::Role;
use ndekoui_gpui::icons::{BellIcon, CheckIcon};
use ndekoui_gpui::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::agent_of;
use super::session::NotificationEntry;

const DOT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().background)
        .absolute()
        .right_1()
        .top_1()
        .size_2()
        .rounded_full()
}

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
    PresenceMotion {
        initial: hidden,
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Notifications, nothing unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn unread_line_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}

fn unread_count_of(notifications: &[NotificationEntry]) -> usize {
    let unread = notifications.iter().filter(|note| note.is_unread);
    unread.count()
}

struct NotificationRow {
    key: Key,
    note: NotificationEntry,
}

component!(NotificationRow);

impl NotificationRow {
    #[track_caller]
    pub fn new(note: NotificationEntry) -> Self {
        Self {
            key: Key::here(),
            note,
        }
    }
}

impl RenderOnce for NotificationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { note, .. } = self;

        let agent = agent_of(note.agent_id);
        let color = series_color_of(agent.series);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .rounded(theme().radius_lg)
                    .px_2()
                    .py_2(),
            )
            .child(
                MeshTile::new()
                    .seed(agent.name)
                    .color(color)
                    .size(MeshTileSize::Lg),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child(note.text.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(note.age),
                    ),
            )
            .when(note.is_unread, |parent| {
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary)
                                    .mt_2()
                                    .size_1p5()
                                    .flex_shrink_0()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(div().look(Look::new().sr_only()).child("Unread"))
            })
    }
}

pub struct NotificationMenu {
    key: Key,
    notifications: Vec<NotificationEntry>,
    on_read_all: EventHandler<()>,
}

component!(NotificationMenu);

#[allow(dead_code)]
impl NotificationMenu {
    #[track_caller]
    pub fn new(notifications: Vec<NotificationEntry>) -> Self {
        Self {
            key: Key::here(),
            notifications,
            on_read_all: Callback::new(|_| {}),
        }
    }

    pub fn on_read_all(mut self, on_read_all: impl Fn(()) + 'static) -> Self {
        self.on_read_all = Callback::new(on_read_all);
        self
    }
}

impl RenderOnce for NotificationMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notifications,
            on_read_all,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let dot_motion = dot_motion_of(should_reduce_motion());
        let unread_count = unread_count_of(&notifications);
        let has_unread = unread_count > 0;
        let dot = use_presence(window, cx, has_unread, dot_motion);
        let bell_label = bell_label_of(unread_count);
        let unread_line = unread_line_of(unread_count);
        let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([
            trigger_variant,
            Look::new().text_color(theme().muted_foreground),
        ]);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(bell_label)
                    .child(BellIcon::new())
                    .when(dot.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([dot_look(), dot.look()]))
                                .data("aria-hidden", true)
                                .carried(dot),
                        )
                    }),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_96().max_w(vw(100.0) + px(-16.0)).p_0())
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
                                            .child("Notifications"),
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
                                            .child(unread_line),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(!has_unread)
                                    .on_click(move |_| on_read_all.call(()))
                                    .child(CheckIcon::new())
                                    .child("Mark all as read"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .max_h(rems(22.0))
                                    .overflow_y_scroll()
                                    .px_1p5()
                                    .pb_1p5(),
                            )
                            .role(Role::List)
                            .aria_label("Notifications")
                            .children(
                                notifications
                                    .into_iter()
                                    .map(|note| NotificationRow::new(note.clone()).key(note.id)),
                            ),
                    ),
            )
    }
}
