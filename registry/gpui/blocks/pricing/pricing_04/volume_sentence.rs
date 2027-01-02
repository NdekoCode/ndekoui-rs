use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::motion_presets::row_presence_of;

use super::data::SECTION;
use super::volume_model::{format_volume, position_of, stop_above, stop_below, volume_at};

const PX_PER_STOP: f64 = 8.0;

const DRAG_THRESHOLD_PX: f64 = 4.0;

const MAX_TYPED_CHARACTERS: &str = "11";

fn number_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .col_start(1)
        .row_start(1)
        .w_full()
        .min_w_0()
        .cursor_text()
        .rounded(theme().radius_xl)
        .px_2()
        .tabular()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.15)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("over", |look| look.bg(theme().primary.opacity(0.15)))
        .when_data("scrubbing", |look| look.bg(theme().primary.opacity(0.2)))
}

/// Lies over the number until it has the focus: a drag changes it, a press lets it be typed.
fn scrub_area_look() -> Look {
    Look::new().absolute().inset_0().cursor_ew_resize()
}

#[derive(Clone, Copy)]
struct DragStart {
    x: f64,
    position: f64,
}

fn set_when_new(signal: Signal<bool>, value: bool) {
    let is_same = *signal.peek() == value;
    if !is_same {
        signal.set(value);
    }
}

#[allow(dead_code)]
pub struct VolumeSentence {
    key: Key,
    volume: f64,
    draft: Option<String>,
    is_over_limit: bool,
    is_demo_scrubbing: bool,
    hint_id: String,
    on_type: EventHandler<String>,
    on_commit: EventHandler<()>,
    on_scrub: EventHandler<f64>,
}

component!(VolumeSentence);
ndekoui_gpui::default_new!(VolumeSentence);

#[allow(dead_code)]
impl VolumeSentence {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            volume: 0.0,
            draft: None,
            is_over_limit: false,
            is_demo_scrubbing: false,
            hint_id: String::new(),
            on_type: Callback::new(|_| {}),
            on_commit: Callback::new(|_| {}),
            on_scrub: Callback::new(|_| {}),
        }
    }

    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = Some(draft.into());
        self
    }

    pub fn is_over_limit(mut self, is_over_limit: bool) -> Self {
        self.is_over_limit = is_over_limit;
        self
    }

    pub fn is_demo_scrubbing(mut self, is_demo_scrubbing: bool) -> Self {
        self.is_demo_scrubbing = is_demo_scrubbing;
        self
    }

    pub fn hint_id(mut self, hint_id: impl Into<String>) -> Self {
        self.hint_id = hint_id.into();
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_commit(mut self, on_commit: impl Fn(()) + 'static) -> Self {
        self.on_commit = Callback::new(on_commit);
        self
    }

    pub fn on_scrub(mut self, on_scrub: impl Fn(f64) + 'static) -> Self {
        self.on_scrub = Callback::new(on_scrub);
        self
    }
}

impl RenderOnce for VolumeSentence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            volume,
            draft,
            is_over_limit,
            is_demo_scrubbing,
            on_type,
            on_commit,
            on_scrub,
            ..
        } = self;

        let is_scrubbing = use_signal(window, cx, || false);
        let is_over = use_signal(window, cx, || false);
        let has_focus = use_signal(window, cx, || false);
        let drag_start = use_hook(window, cx, || CopyValue::new(None::<DragStart>));
        let has_dragged = use_hook(window, cx, || CopyValue::new(false));
        let volume_at_focus = use_hook(window, cx, || CopyValue::new(volume));
        let pointer = use_pointer_area(window, cx);
        let number_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence_motion = row_presence_of(should_reduce_motion());
        let over_presence = use_presence(window, cx, is_over_limit, presence_motion);
        let shown_text = draft.unwrap_or_else(|| format_volume(volume));
        let is_hand_on_number = is_scrubbing() || is_demo_scrubbing;
        let start_drag = move |x: f64| {
            let position = position_of(volume);
            drag_start.set(Some(DragStart { x, position }));
            has_dragged.set(false);
        };
        let drag = {
            let on_scrub = on_scrub.clone();
            move |x: f64| {
                let Some(start) = *drag_start.peek() else {
                    return;
                };
                let travelled = x - start.x;
                let distance = travelled.abs();
                let was_dragged = *has_dragged.peek();
                let is_still_a_click = !was_dragged && distance < DRAG_THRESHOLD_PX;
                if is_still_a_click {
                    return;
                }
                if !was_dragged {
                    has_dragged.set(true);
                    is_scrubbing.set(true);
                }
                let stops = travelled / PX_PER_STOP;
                let position = start.position + stops;
                let next = volume_at(position);
                if next != volume {
                    on_scrub.call(next);
                }
            }
        };
        let end_drag = {
            let number_id = number_id.clone();
            move || {
                drag_start.set(None);
                if *has_dragged.peek() {
                    is_scrubbing.set(false);
                    return;
                }
                page::select_id(&number_id);
            }
        };
        let follow_pointer = move |step: PointerStep, spot: PointerSpot| {
            let x = f64::from(spot.position.x);
            match step {
                PointerStep::Press => start_drag(x),
                PointerStep::Drag => drag(x),
                PointerStep::Hover => set_when_new(is_over, true),
                PointerStep::Release => end_drag(),
                PointerStep::Leave => set_when_new(is_over, false),
            }
        };
        let remember_volume = {
            let number_id = number_id.clone();
            move |_: ()| {
                has_focus.set(true);
                is_over.set(false);
                volume_at_focus.set(volume);
                page::select_id(&number_id);
            }
        };
        let leave = {
            let on_commit = on_commit.clone();
            move |_: ()| {
                has_focus.set(false);
                on_commit.call(());
            }
        };
        let press_key = move |event: KeyDownEvent| {
            let key = html::key_of(&event);
            if key == WebKey::ArrowUp {
                prevent_default();
                on_scrub.call(stop_above(volume));
                return;
            }
            if key == WebKey::ArrowDown {
                prevent_default();
                on_scrub.call(stop_below(volume));
                return;
            }
            if key == WebKey::Enter {
                prevent_default();
                on_commit.call(());
                return;
            }
            if key == WebKey::Escape {
                prevent_default();
                on_scrub.call(*volume_at_focus.peek());
                on_commit.call(());
            }
        };
        div()
            .look(Look::new().flex().flex_col())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_3xl()
                            .line_height(relative(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance()
                            .at_container(px(672.0), |look| look.text_size(rems(2.25)))
                            .at_container(px(896.0), |look| look.text_size(rems(3.0))),
                    )
                    .child("I expect ")
                    .child(
                        // The space stays with the number: it would start the next line.
                        div()
                            .look(Look::new().flex().flex_shrink_0())
                            .child(
                                div()
                                    .look(Look::new().relative().grid())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .invisible()
                                                    .col_start(1)
                                                    .row_start(1)
                                                    .px_2()
                                                    .whitespace_nowrap()
                                                    .tabular(),
                                            )
                                            .data("aria-hidden", true)
                                            .child(shown_text.clone()),
                                    )
                                    .child(
                                        html::input()
                                            .look(number_look())
                                            .id(number_id)
                                            .r#type("text")
                                            .maxlength(MAX_TYPED_CHARACTERS)
                                            .aria_label("Requests you expect each month")
                                            .data("over", is_over())
                                            .data("scrubbing", is_hand_on_number)
                                            .value(shown_text)
                                            .on_input(move |event| on_type.call(event.value()))
                                            .on_focus(remember_volume)
                                            .on_blur(leave)
                                            .on_key_down(press_key),
                                    )
                                    .when(!has_focus(), |parent| {
                                        parent.child(
                                            div()
                                                .look(scrub_area_look())
                                                .occlude()
                                                .child(pointer.layer(follow_pointer)),
                                        )
                                    }),
                            )
                            .child(" "),
                    )
                    .child(
                        // Kept whole, which gives the two even lines of the web.
                        div()
                            .look(Look::new().flex_shrink_0().whitespace_nowrap())
                            .child("requests a month"),
                    ),
            )
            .when(over_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .overflow_hidden()
                                .text_size(px(13.0)),
                            over_presence.look(),
                        ]))
                        .child(div().look(Look::new().block().pt_3()).child(SECTION.over))
                        .carried(over_presence),
                )
            })
    }
}
