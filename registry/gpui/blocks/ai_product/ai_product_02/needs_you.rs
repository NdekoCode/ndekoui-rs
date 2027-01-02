use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{WAITING, Waiting, WaitingId};

fn tone_of(is_done: bool) -> Look {
    if is_done {
        return Look::new().opacity(0.6);
    }
    Look::new()
}

fn waiting_variant_of(waiting: usize) -> BadgeVariant {
    if waiting == 0 {
        return BadgeVariant::Secondary;
    }
    BadgeVariant::Warning
}

fn state_key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "open"
}

fn arrived_rows_of(arrived: usize) -> Vec<Waiting> {
    let shown = arrived.min(WAITING.len());
    WAITING[..shown].to_vec()
}

fn is_listed_in(arrived: usize, id: WaitingId) -> bool {
    let rows = arrived_rows_of(arrived);
    rows.iter().any(|row| row.id == id)
}

struct WaitingRow {
    key: Key,
    waiting: Waiting,
    presence: PresenceRow,
    is_listed: bool,
    is_done: bool,
    is_pressed: bool,
    on_act: EventHandler<WaitingId>,
}

component!(WaitingRow);

impl WaitingRow {
    #[track_caller]
    pub fn new(waiting: Waiting, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            waiting,
            presence,
            is_listed: false,
            is_done: false,
            is_pressed: false,
            on_act: Callback::new(|_| {}),
        }
    }

    pub fn is_listed(mut self, is_listed: bool) -> Self {
        self.is_listed = is_listed;
        self
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_act(mut self, on_act: impl Fn(WaitingId) + 'static) -> Self {
        self.on_act = Callback::new(on_act);
        self
    }
}

impl RenderOnce for WaitingRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            waiting,
            presence,
            is_listed,
            is_done,
            is_pressed,
            on_act,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let kept = use_hook(window, cx, || CopyValue::new(is_done));
        if is_listed {
            kept.set(is_done);
        }
        let shown_done = kept.cloned();
        let text_look = cn([
            Look::new()
                .flex()
                .min_w_0()
                .flex_1()
                .flex_col()
                .gap_0p5()
                .transition(Moves::OPACITY, 200, Curve::Default),
            tone_of(shown_done),
        ]);
        let id = waiting.id;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1()
                            .py_2p5()
                            .at_container(px(448.0), |look| {
                                look.grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
                            }),
                    )
                    .child(
                        MeshTile::new()
                            .seed(waiting.agent)
                            .color(series_color_of(waiting.series))
                            .size(MeshTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(text_look)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .gap_2()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(waiting.agent)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::NORMAL)
                                                    .tabular(),
                                            )
                                            .child(waiting.waited),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(waiting.ask),
                            ),
                    )
                    .child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .col_start(2)
                                    .mr_auto()
                                    .at_container(px(448.0), |look| {
                                        look.col_start(3).mr_0().ml_auto()
                                    }),
                            )
                            .swap_key(state_key_of(shown_done))
                            .content(move || {
                                Roots::new()
                                    .when(!shown_done, |parent| {
                                        parent.child(
                                            Button::new()
                                                .look(pressed_quiet_of(is_pressed))
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Outline)
                                                .on_click({
                                                    let id = id.clone();
                                                    let on_act = on_act.clone();
                                                    move |_| on_act.call(id)
                                                })
                                                .child(waiting.action),
                                        )
                                    })
                                    .when(shown_done, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().success_foreground)
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(
                                                    DrawnCheck::new()
                                                        .tone(DrawnCheckTone::Success)
                                                        .entrance(DrawnCheckEntrance::Draw),
                                                )
                                                .child(waiting.done),
                                        )
                                    })
                            }),
                    ),
            )
            .carried(presence)
    }
}

pub struct NeedsYou {
    key: Key,
    arrived: usize,
    resolved: Vec<WaitingId>,
    waiting: usize,
    pressed: Option<&'static str>,
    on_act: EventHandler<WaitingId>,
}

component!(NeedsYou);

#[allow(dead_code)]
impl NeedsYou {
    #[track_caller]
    pub fn new(resolved: Vec<WaitingId>) -> Self {
        Self {
            key: Key::here(),
            arrived: 0,
            resolved,
            waiting: 0,
            pressed: None,
            on_act: Callback::new(|_| {}),
        }
    }

    pub fn arrived(mut self, arrived: usize) -> Self {
        self.arrived = arrived;
        self
    }

    pub fn waiting(mut self, waiting: usize) -> Self {
        self.waiting = waiting;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_act(mut self, on_act: impl Fn(WaitingId) + 'static) -> Self {
        self.on_act = Callback::new(on_act);
        self
    }
}

impl RenderOnce for NeedsYou {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            arrived,
            resolved,
            waiting,
            pressed,
            on_act,
            ..
        } = self;

        let rows = arrived_rows_of(arrived);
        let list = use_presence_list(
            window,
            cx,
            &rows,
            |row: &Waiting| row.id.key(),
            PresenceMode::Sync,
        );
        let shown = list.rows();
        let variant = waiting_variant_of(waiting);
        let count = waiting as f64;
        let is_nobody_waiting = waiting == 0;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container(px(672.0), |look| look.p_5())
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .role(Role::Region)
            .aria_label("Agents that need you")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Needs you"),
                    )
                    .child(
                        Badge::new()
                            .variant(variant)
                            .child(MotionNumber::new().value(count))
                            .child("waiting"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(shown.into_iter().map(|row| {
                        WaitingRow::new(row.item, row.presence)
                            .key(row.key)
                            .is_listed(is_listed_in(arrived, row.item.id))
                            .is_done(resolved.contains(&row.item.id))
                            .is_pressed(pressed == Some(row.item.id.press()))
                            .on_act({
                                let on_act = on_act.clone();
                                move |event| on_act.call(event)
                            })
                    })),
            )
            .when(is_nobody_waiting, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_6()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("Nothing is waiting on you"),
                )
            })
    }
}
