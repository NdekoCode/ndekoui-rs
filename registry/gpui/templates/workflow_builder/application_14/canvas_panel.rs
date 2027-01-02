use gpui::{Empty, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PlusIcon, SlidersIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::canvas::Canvas;
use super::canvas_frame::OverlayName;
use super::catalog::PaletteEntry;
use super::layout::FlowLayout;
use super::mini_map::MiniMap;
use super::model::{InsertAt, Workflow};
use super::run::{Decision, has_run, is_busy};
use super::sample_card::SampleCard;
use super::samples::{SampleId, other_sample_of, sample_of};
use super::session::BuilderState;
use super::tool_bar::{HistoryEcho, ToolBar};
use super::use_viewport::Viewport;

struct SampleSlot {
    key: Key,
    sample_id: SampleId,
    is_shown: bool,
    is_running: bool,
    pressed: Option<&'static str>,
    probe: BoxProbe,
    on_run: EventHandler<SampleId>,
    on_clear: EventHandler<()>,
}

component!(SampleSlot);

impl SampleSlot {
    #[track_caller]
    pub fn new(sample_id: SampleId, probe: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            sample_id,
            is_shown: false,
            is_running: false,
            pressed: None,
            probe,
            on_run: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(SampleId) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SampleSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sample_id,
            is_shown,
            is_running,
            pressed,
            probe,
            on_run,
            on_clear,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_shown, motion);
        let sample = sample_of(sample_id);
        let other = other_sample_of(sample_id);
        if presence.is_mounted() {
            div()
                .look(cn([
                    presence.look(),
                    Look::new().w_full().max_w(rems(19.0)),
                ]))
                .child(
                    SampleCard::new(sample.clone(), other.clone(), probe)
                        .is_running(is_running)
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                        .on_run(move |event| on_run.call(event))
                        .on_clear(move |event| on_clear.call(event)),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

/// A box over the canvas: a press on it is not a press on the canvas.
#[track_caller]
fn over_canvas() -> html::Tag {
    html::tag().on_pointer_down(|_| stop_propagation())
}

pub struct CanvasPanel {
    key: Key,
    state: BuilderState,
    shown_flow: Workflow,
    layout: FlowLayout,
    viewport: Viewport,
    pressed: Option<&'static str>,
    echo: Option<HistoryEcho>,
    has_mini_map: bool,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_rename: EventHandler<(String, String)>,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
    on_undo_notice: EventHandler<()>,
    on_undo_key: EventHandler<()>,
    on_redo_key: EventHandler<()>,
    on_run: EventHandler<SampleId>,
    on_clear_run: EventHandler<()>,
    on_open_palette: EventHandler<()>,
    on_open_inspector: EventHandler<()>,
}

component!(CanvasPanel);

#[allow(dead_code)]
impl CanvasPanel {
    #[track_caller]
    pub fn new(
        state: BuilderState,
        shown_flow: Workflow,
        layout: FlowLayout,
        viewport: Viewport,
    ) -> Self {
        Self {
            key: Key::here(),
            state,
            shown_flow,
            layout,
            viewport,
            pressed: None,
            echo: None,
            has_mini_map: false,
            on_select: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_duplicate: Callback::new(|_| {}),
            on_insert: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
            on_rename: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
            on_redo: Callback::new(|_| {}),
            on_undo_notice: Callback::new(|_| {}),
            on_undo_key: Callback::new(|_| {}),
            on_redo_key: Callback::new(|_| {}),
            on_run: Callback::new(|_| {}),
            on_clear_run: Callback::new(|_| {}),
            on_open_palette: Callback::new(|_| {}),
            on_open_inspector: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn echo(mut self, echo: Option<HistoryEcho>) -> Self {
        self.echo = echo;
        self
    }

    pub fn has_mini_map(mut self, has_mini_map: bool) -> Self {
        self.has_mini_map = has_mini_map;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn((String, bool)) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_duplicate(mut self, on_duplicate: impl Fn(String) + 'static) -> Self {
        self.on_duplicate = Callback::new(on_duplicate);
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn((InsertAt, PaletteEntry)) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((String, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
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

    pub fn on_undo_key(mut self, on_undo_key: impl Fn(()) + 'static) -> Self {
        self.on_undo_key = Callback::new(on_undo_key);
        self
    }

    pub fn on_redo_key(mut self, on_redo_key: impl Fn(()) + 'static) -> Self {
        self.on_redo_key = Callback::new(on_redo_key);
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(SampleId) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }

    pub fn on_clear_run(mut self, on_clear_run: impl Fn(()) + 'static) -> Self {
        self.on_clear_run = Callback::new(on_clear_run);
        self
    }

    pub fn on_open_palette(mut self, on_open_palette: impl Fn(()) + 'static) -> Self {
        self.on_open_palette = Callback::new(on_open_palette);
        self
    }

    pub fn on_open_inspector(mut self, on_open_inspector: impl Fn(()) + 'static) -> Self {
        self.on_open_inspector = Callback::new(on_open_inspector);
        self
    }
}

impl RenderOnce for CanvasPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            shown_flow,
            layout,
            viewport,
            pressed,
            echo,
            has_mini_map,
            on_select,
            on_remove,
            on_duplicate,
            on_insert,
            on_decide,
            on_rename,
            on_undo,
            on_redo,
            on_undo_notice,
            on_undo_key,
            on_redo_key,
            on_run,
            on_clear_run,
            on_open_palette,
            on_open_inspector,
            ..
        } = self;

        let run = state.run;
        let selected_id = state.selected_id;
        let is_running = is_busy(&run);
        let has_run_started = has_run(&run);
        let can_undo = !state.past.is_empty();
        let can_redo = !state.future.is_empty();
        let edit_count = state.past.len() + state.future.len();
        let has_edits = edit_count > 0;
        viewport.note_overlays(!has_mini_map, has_run_started);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .container_named("canvas")
                    .relative()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .at_container_named("app", px(768.0), |look| {
                        look.ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))])
                    }),
            )
            .role(Role::Main)
            .child(
                Canvas::new(shown_flow, layout.clone(), viewport, run.clone())
                    .selected_id(selected_id.clone())
                    .arrived_id(state.arrived_id)
                    .has_edits(has_edits)
                    .pressed(pressed)
                    .on_select(move |event| on_select.call(event))
                    .on_remove(move |event| on_remove.call(event))
                    .on_duplicate(move |event| on_duplicate.call(event))
                    .on_rename(move |event| on_rename.call(event))
                    .on_insert(move |event| on_insert.call(event))
                    .on_decide(move |event| on_decide.call(event))
                    .on_undo(move |event| on_undo_key.call(event))
                    .on_redo(move |event| on_redo_key.call(event)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .left_3()
                            .right_3()
                            .top_3()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap_2(),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .at_container_named("app", px(1024.0), |look| look.hidden()),
                            )
                            .child(viewport.overlay_probe(OverlayName::Top).probe())
                            .child(
                                over_canvas().child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .data("sheet-open=palette", true)
                                        .aria_haspopup("dialog")
                                        .on_click(move |_| on_open_palette.call(()))
                                        .child(PlusIcon::new())
                                        .child("Add step"),
                                ),
                            )
                            .child(
                                over_canvas()
                                    .look(Look::new().at_container_named(
                                        "app",
                                        px(768.0),
                                        |look| look.hidden(),
                                    ))
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .aria_haspopup("dialog")
                                            .on_click(move |_| on_open_inspector.call(()))
                                            .child(SlidersIcon::new())
                                            .child("Step setup"),
                                    ),
                            ),
                    )
                    .child(
                        SampleSlot::new(run.sample_id, viewport.overlay_probe(OverlayName::Card))
                            .is_shown(has_run_started)
                            .is_running(is_running)
                            .pressed(pressed)
                            .on_run(move |event| on_run.call(event))
                            .on_clear(move |event| on_clear_run.call(event)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .left_3()
                            .right_3()
                            .bottom_3()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        ToolBar::new(viewport)
                            .can_undo(can_undo)
                            .can_redo(can_redo)
                            .echo(echo)
                            .notice(state.notice)
                            .last_run(state.last_run)
                            .has_run_started(has_run_started)
                            .on_undo(move |event| on_undo.call(event))
                            .on_redo(move |event| on_redo.call(event))
                            .on_undo_notice(move |event| on_undo_notice.call(event)),
                    )
                    .when(has_mini_map, |parent| {
                        parent.child(
                            MiniMap::new(layout, viewport, run)
                                .look(Look::new().hidden().flex_shrink_0().at_container_named(
                                    "app",
                                    px(1024.0),
                                    |look| look.block(),
                                ))
                                .when_some(selected_id, |parent, selected_id| {
                                    parent.selected_id(selected_id)
                                }),
                        )
                    }),
            )
    }
}
