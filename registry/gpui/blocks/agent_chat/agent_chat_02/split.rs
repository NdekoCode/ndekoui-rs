use gpui::{DefiniteLength, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

pub const DEFAULT_SPLIT: f64 = 42.0;

const MIN_SPLIT: f64 = 30.0;

const MAX_SPLIT: f64 = 62.0;

const KEY_STEP: f64 = 2.0;

fn handle_look() -> Look {
    Look::new()
        .group("handle")
        .hidden()
        .w_3()
        .flex_shrink_0()
        .cursor_col_resize()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(768.0), |look| look.flex())
}

fn handle_line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .h_8()
        .w_1()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("handle", |look| look.bg(theme().foreground.opacity(0.35)))
        .group_active("handle", |look| look.bg(theme().primary))
}

fn bounded(percent: f64) -> f64 {
    let at_least = percent.max(MIN_SPLIT);
    at_least.min(MAX_SPLIT)
}

fn split_from_key(key: &WebKey, split: f64) -> Option<f64> {
    match key {
        WebKey::ArrowLeft => Some(bounded(split - KEY_STEP)),
        WebKey::ArrowRight => Some(bounded(split + KEY_STEP)),
        WebKey::Home => Some(MIN_SPLIT),
        WebKey::End => Some(MAX_SPLIT),
        _ => None,
    }
}

pub fn split_value_of(split: f64) -> DefiniteLength {
    let share = split / 100.0;
    relative(share as f32)
}

async fn percent_of(container: Option<FocusHandle>, client_x: f64) -> Option<f64> {
    let container = container?;
    let rect = page::rect_of(&container).ok()?;
    let offset = client_x - rect.origin.x;
    let share = offset / rect.size.width;
    Some(share * 100.0)
}

pub struct ResizeHandle {
    key: Key,
    split: f64,
    container: Signal<Option<FocusHandle>>,
    on_drag: EventHandler<f64>,
    on_split_change: EventHandler<f64>,
}

component!(ResizeHandle);

#[allow(dead_code)]
impl ResizeHandle {
    #[track_caller]
    pub fn new(container: Signal<Option<FocusHandle>>) -> Self {
        Self {
            key: Key::here(),
            split: 0.0,
            container,
            on_drag: Callback::new(|_| {}),
            on_split_change: Callback::new(|_| {}),
        }
    }

    pub fn split(mut self, split: f64) -> Self {
        self.split = split;
        self
    }

    pub fn on_drag(mut self, on_drag: impl Fn(f64) + 'static) -> Self {
        self.on_drag = Callback::new(on_drag);
        self
    }

    pub fn on_split_change(mut self, on_split_change: impl Fn(f64) + 'static) -> Self {
        self.on_split_change = Callback::new(on_split_change);
        self
    }
}

impl RenderOnce for ResizeHandle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            split,
            container,
            on_drag,
            on_split_change,
            ..
        } = self;

        let dragged = use_hook(window, cx, || CopyValue::new(None::<f64>));
        let start_drag = {
            let dragged = dragged.clone();
            let split = split.clone();
            move |_: PointerEvent| {
                dragged.set(Some(split));
            }
        };
        let drag = {
            let dragged = dragged.clone();
            move |event: PointerEvent| {
                let is_dragging = dragged.cloned().is_some();
                if !is_dragging {
                    return;
                }
                let client_x = event.client_coordinates().x;
                let element = container.cloned();
                spawn({
                    let dragged = dragged.clone();
                    let on_drag = on_drag.clone();
                    async move {
                        let Some(percent) = percent_of(element, client_x).await else {
                            return;
                        };
                        let is_still_dragging = dragged.cloned().is_some();
                        if !is_still_dragging {
                            return;
                        }
                        let next = bounded(percent);
                        dragged.set(Some(next));
                        on_drag.call(next);
                    }
                });
            }
        };
        let end_drag = {
            let on_split_change = on_split_change.clone();
            move |_: PointerEvent| {
                let next = dragged.cloned();
                dragged.set(None);
                if let Some(next) = next {
                    on_split_change.call(next.round());
                }
            }
        };
        let move_with_keys = {
            let on_split_change = on_split_change.clone();
            let split = split.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let Some(next) = split_from_key(&key, split) else {
                    return;
                };
                prevent_default();
                on_split_change.call(next);
            }
        };

        html::tag()
            .look(handle_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_label("Resize the conversation and the artifact")
            .aria_min_numeric_value(MIN_SPLIT)
            .aria_max_numeric_value(MAX_SPLIT)
            .aria_numeric_value(split)
            .captures_pointer(true)
            .on_pointer_down(start_drag)
            .on_pointer_move(drag)
            .on_pointer_up(end_drag.clone())
            .on_pointer_cancel(end_drag)
            .on_double_click(move |_| on_split_change.call(DEFAULT_SPLIT))
            .on_key_down(move_with_keys)
            .child(div().look(handle_line_look()))
    }
}
