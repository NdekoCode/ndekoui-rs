use gpui::Role;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{RedoIcon, UndoIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::canvas_frame::OverlayName;
use super::session::{Notice, RunTotals};
use super::use_viewport::{Viewport, percent_of};
use super::viewport::ViewStore;

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const SECONDS_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

fn divider_look() -> Look {
    Look::new()
        .bg(theme().border)
        .mx_0p5()
        .h_4()
        .w(theme().hairline)
        .flex_shrink_0()
}

fn notice_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .py_1()
        .pl_2p5()
        .pr_1()
        .text_size(px(13.0))
}

fn toolbar_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .max_w_full()
        .flex_wrap()
        .items_center()
        .gap_y_0p5()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const NO_TOTALS: RunTotals = RunTotals {
    duration_ms: 0.0,
    cost_usd: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryEcho {
    Undo,
    Redo,
}

struct ZoomValue {
    key: Key,
    store: ViewStore,
}

component!(ZoomValue);

impl ZoomValue {
    #[track_caller]
    pub fn new(store: ViewStore) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for ZoomValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let percent = percent_of(store.shown_rest());
        html::inline()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_10()
                    .flex_shrink_0()
                    .text_center()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(div().look(Look::new().sr_only()).child("Zoom "))
            .child(format!("{percent}%"))
    }
}

fn has_figures_of(last_run: Option<RunTotals>, has_run_started: bool) -> bool {
    let has_last_run = last_run.is_some();
    has_last_run || has_run_started
}

struct RunFigures {
    key: Key,
    last_run: Option<RunTotals>,
    has_run_started: bool,
}

component!(RunFigures);

impl RunFigures {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            last_run: None,
            has_run_started: false,
        }
    }

    pub fn last_run(mut self, last_run: Option<RunTotals>) -> Self {
        self.last_run = last_run;
        self
    }

    pub fn has_run_started(mut self, has_run_started: bool) -> Self {
        self.has_run_started = has_run_started;
        self
    }
}

impl RenderOnce for RunFigures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            last_run,
            has_run_started,
            ..
        } = self;

        let has_figures = has_figures_of(last_run, has_run_started);
        if !has_figures {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_1p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("No run yet")
                .into_any_element();
        }
        let totals = last_run.unwrap_or(NO_TOTALS);
        let seconds = totals.duration_ms / 1000.0;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(div().look(Look::new().sr_only()).child("Last run"))
            .child(
                MotionNumber::new()
                    .value(seconds)
                    .format(SECONDS_FORMAT)
                    .suffix("s"),
            )
            .child(
                MotionNumber::new()
                    .value(totals.cost_usd)
                    .format(COST_FORMAT),
            )
            .child(
                Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .child("Illustrative"),
            )
            .into_any_element()
    }
}

fn notices_of(notice: Option<Notice>) -> Vec<Notice> {
    let Some(notice) = notice else {
        return Vec::new();
    };
    vec![notice]
}

fn notice_key_of(notice: &Notice) -> u32 {
    notice.token
}

struct NoticeLine {
    key: Key,
    notice: Notice,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_undo_notice: EventHandler<()>,
}

component!(NoticeLine);

impl NoticeLine {
    #[track_caller]
    pub fn new(notice: Notice, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            notice,
            presence,
            motion,
            on_undo_notice: Callback::new(|_| {}),
        }
    }

    pub fn on_undo_notice(mut self, on_undo_notice: impl Fn(()) + 'static) -> Self {
        self.on_undo_notice = Callback::new(on_undo_notice);
        self
    }
}

impl RenderOnce for NoticeLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice,
            presence,
            motion,
            on_undo_notice,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([notice_look(), presence.look()]))
            .child(
                div()
                    .look(Look::new().min_w_0().py_0p5().pr_1p5())
                    .child(notice.text.clone()),
            )
            .when(notice.can_undo, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().text_color(theme().primary_ink).h_6())
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_undo_notice.call(()))
                        .child("Undo"),
                )
            })
            .carried(presence)
    }
}

fn history_look_of(echo: Option<HistoryEcho>, own: HistoryEcho) -> Look {
    let is_echoed = echo == Some(own);
    cn([
        Look::new().text_color(theme().muted_foreground),
        pressed_quiet_of(is_echoed),
    ])
}

pub struct ToolBar {
    key: Key,
    viewport: Viewport,
    can_undo: bool,
    can_redo: bool,
    echo: Option<HistoryEcho>,
    notice: Option<Notice>,
    last_run: Option<RunTotals>,
    has_run_started: bool,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
    on_undo_notice: EventHandler<()>,
}

component!(ToolBar);

#[allow(dead_code)]
impl ToolBar {
    #[track_caller]
    pub fn new(viewport: Viewport) -> Self {
        Self {
            key: Key::here(),
            viewport,
            can_undo: false,
            can_redo: false,
            echo: None,
            notice: None,
            last_run: None,
            has_run_started: false,
            on_undo: Callback::new(|_| {}),
            on_redo: Callback::new(|_| {}),
            on_undo_notice: Callback::new(|_| {}),
        }
    }

    pub fn can_undo(mut self, can_undo: bool) -> Self {
        self.can_undo = can_undo;
        self
    }

    pub fn can_redo(mut self, can_redo: bool) -> Self {
        self.can_redo = can_redo;
        self
    }

    pub fn echo(mut self, echo: Option<HistoryEcho>) -> Self {
        self.echo = echo;
        self
    }

    pub fn notice(mut self, notice: Option<Notice>) -> Self {
        self.notice = notice;
        self
    }

    pub fn last_run(mut self, last_run: Option<RunTotals>) -> Self {
        self.last_run = last_run;
        self
    }

    pub fn has_run_started(mut self, has_run_started: bool) -> Self {
        self.has_run_started = has_run_started;
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn on_redo(mut self, on_redo: impl Fn(()) + 'static) -> Self {
        self.on_redo = Callback::new(on_redo);
        self
    }

    pub fn on_undo_notice(mut self, on_undo_notice: impl Fn(()) + 'static) -> Self {
        self.on_undo_notice = Callback::new(on_undo_notice);
        self
    }
}

impl RenderOnce for ToolBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            viewport,
            can_undo,
            can_redo,
            echo,
            notice,
            last_run,
            has_run_started,
            on_undo,
            on_redo,
            on_undo_notice,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let notice_presence = rise_presence_of(should_reduce_motion());
        let notices = notices_of(notice);
        let list = use_presence_list(window, cx, &notices, notice_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let undo_look = history_look_of(echo, HistoryEcho::Undo);
        let redo_look = history_look_of(echo, HistoryEcho::Redo);
        let store = viewport.store;
        html::tag()
            .look(
                Look::new()
                    .relative()
                    .cursor_default()
                    .flex()
                    .max_w_full()
                    .min_w_0()
                    .flex_col()
                    .items_start()
                    .gap_1p5(),
            )
            .on_pointer_down(|_| stop_propagation())
            .child(viewport.overlay_probe(OverlayName::Bottom).probe())
            .children(rows.into_iter().map(|row| {
                NoticeLine::new(row.item, row.presence, notice_presence)
                    .key(row.key.to_string())
                    .on_undo_notice({
                        let on_undo_notice = on_undo_notice.clone();
                        move |event| on_undo_notice.call(event)
                    })
            }))
            .child(
                div()
                    .look(toolbar_look())
                    .role(Role::Toolbar)
                    .aria_label("Canvas tools")
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Zoom out")
                            .on_click({
                                let viewport = viewport.clone();
                                move |_| viewport.zoom_by(-1)
                            })
                            .child(ZoomOutIcon::new()),
                    )
                    .child(ZoomValue::new(store))
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Zoom in")
                            .on_click({
                                let viewport = viewport.clone();
                                move |_| viewport.zoom_by(1)
                            })
                            .child(ZoomInIcon::new()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_label("Fit the whole flow in view")
                            .on_click(move |_| viewport.fit())
                            .child("Fit"),
                    )
                    .child(div().look(divider_look()))
                    .child(
                        Button::new()
                            .look(undo_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Undo")
                            .disabled(!can_undo)
                            .on_click(move |_| on_undo.call(()))
                            .child(UndoIcon::new()),
                    )
                    .child(
                        Button::new()
                            .look(redo_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Redo")
                            .disabled(!can_redo)
                            .on_click(move |_| on_redo.call(()))
                            .child(RedoIcon::new()),
                    )
                    .child(div().look(divider_look()))
                    .child(
                        RunFigures::new()
                            .last_run(last_run)
                            .has_run_started(has_run_started),
                    ),
            )
    }
}
