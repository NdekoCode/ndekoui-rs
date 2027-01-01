use gpui::{ClickEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Role, canvas};
use gpui_base::TOP_PRIORITY;
use ndekoui_gpui::control;
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::layer::{above_the_page_at, floating};
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::toast::{
    self, Swipe, SwipeAmount, SwipeDirections, SwipeEnd, SwipeOut, ToastAction, ToastContent,
    ToastIcon, ToastId, ToastPosition, ToastRecord, ToastTimer, ToastType, closes_on_its_own,
    toast_duration,
};
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const VISIBLE_TOASTS: usize = 3;

const GAP: f32 = 8.0;

const EDGE: Pixels = px(24.0);

const NARROW_EDGE: Pixels = px(16.0);

const NARROW_WINDOW: Pixels = px(600.0);

const WIDTH_REM: f32 = 22.0;

const MOVE_MS: u64 = 400;

const LEAVE_MS: u64 = 200;

const SCALE_STEP: f32 = 0.05;

fn toast_surface() -> Look {
    Look::new()
        .surface_raised()
        .group("toast")
        .absolute()
        .left_0()
        .right_0()
        .rounded(theme().radius_2xl)
        .text_size(px(13.0))
}

fn toast_row() -> Look {
    Look::new().flex().w_full().items_start().gap_3().p_4()
}

fn toast_title() -> Look {
    Look::new()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
}

fn toast_description() -> Look {
    Look::new()
        .mt_0p5()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
}

fn toast_button() -> Look {
    Look::new()
        .flex()
        .h_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_3()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97))
}

fn action_button() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.14)).blur_radius(px(2.0));
    let top_light = BoxShadow::new(px(0.0), px(1.0), white().opacity(0.12)).inset();
    let look = Look::new()
        .ml_auto()
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .shadow_css(&[shade, top_light])
        .hover(move |look| look.bg(theme.primary.opacity(0.9)))
        .focus_visible(move |look| {
            look.ring(px(2.0), theme.ring)
                .ring_offset(px(2.0), theme.background)
        });
    cn([toast_button(), look])
}

fn cancel_button() -> Look {
    let theme = theme();
    let look = Look::new()
        .bg(theme.card)
        .text_color(theme.foreground)
        .ring(theme.hairline, theme.foreground.opacity(0.12))
        .hover(move |look| look.bg(theme.foreground.opacity(0.03)));
    cn([toast_button(), look])
}

fn close_button() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .top(px(-6.0))
        .left(px(-6.0))
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.popover)
        .text_color(theme.muted_foreground)
        .ring(theme.hairline, theme.border)
        .hover(move |look| look.text_color(theme.foreground))
        .svg_look(|look| look.size_3())
}

fn draw_content(content: &ToastContent) -> AnyElement {
    match content {
        ToastContent::Text(text) => SharedString::from(text.clone()).into_any_element(),
        ToastContent::View(view) => view(),
    }
}

fn tone_of(kind: ToastType) -> Option<StatusOrbTone> {
    match kind {
        ToastType::Default => None,
        ToastType::Success => Some(StatusOrbTone::Success),
        ToastType::Info => Some(StatusOrbTone::Info),
        ToastType::Warning => Some(StatusOrbTone::Warning),
        ToastType::Error => Some(StatusOrbTone::Error),
        ToastType::Loading => Some(StatusOrbTone::Loading),
    }
}

fn icon_of(record: &ToastRecord) -> Option<AnyElement> {
    let icon = record.options.icon.clone().unwrap_or_default();
    match icon {
        ToastIcon::Hidden => None,
        ToastIcon::View(view) => Some(view()),
        ToastIcon::Kind => {
            let tone = tone_of(record.kind)?;
            Some(StatusOrb::new().tone(tone).into_any_element())
        }
    }
}

/// The toasts of the application, over the page. One per window, under its root.
pub struct Toaster {
    key: Key,
}

component!(Toaster);
ndekoui_gpui::default_new!(Toaster);

impl Toaster {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

fn position_of(record: &ToastRecord) -> ToastPosition {
    record
        .options
        .position
        .unwrap_or(ToastPosition::BottomRight)
}

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let records = toast::shown();
        if records.is_empty() {
            return floating(None);
        }
        let mut positions = Vec::new();
        for record in &records {
            let position = position_of(record);
            if !positions.contains(&position) {
                positions.push(position);
            }
        }
        let mut whole = div().size_full();
        for position in positions {
            let mine = records
                .iter()
                .filter(|record| position_of(record) == position);
            let stack = ToastStack {
                key: Key::here(),
                position,
                records: mine.cloned().collect(),
            };
            whole = whole.child(stack.key(position.as_str()));
        }
        floating(Some(above_the_page_at(whole, TOP_PRIORITY, window)))
    }
}

type Heights = Signal<Vec<(ToastId, f32)>>;

/// The toasts of one corner: piled up, and spread when the pointer is on them.
struct ToastStack {
    key: Key,
    position: ToastPosition,
    records: Vec<ToastRecord>,
}

component!(ToastStack);

fn is_at_top(position: ToastPosition) -> bool {
    position.y() == "top"
}

fn stack_look(position: ToastPosition, window: &Window) -> Look {
    let width = window.viewport_size().width;
    let is_narrow = width <= NARROW_WINDOW;
    let mut edge = EDGE;
    if is_narrow {
        edge = NARROW_EDGE;
    }
    let mut look = Look::new().absolute();
    if is_at_top(position) {
        look = look.top(edge);
    } else {
        look = look.bottom(edge);
    }
    if is_narrow {
        return look.left(edge).right(edge);
    }
    let look = look.w(rems(WIDTH_REM));
    match position.x() {
        "left" => look.left(edge),
        "right" => look.right(edge),
        _ => look.left(relative(0.5)).translate_x(relative(-0.5)),
    }
}

fn height_in(heights: &[(ToastId, f32)], id: &ToastId) -> f32 {
    let found = heights.iter().find(|(known, _)| known == id);
    found.map_or(0.0, |(_, height)| *height)
}

impl RenderOnce for ToastStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_expanded = use_signal(window, cx, || false);
        let heights: Heights = use_signal(window, cx, Vec::new);
        let known = heights.get();
        let is_spread = is_expanded.get() && self.records.len() > 1;
        let mut offset = 0.0;
        let mut index = 0;
        let mut front_height = 0.0;
        let mut rows = Vec::new();
        for record in self.records {
            let height = height_in(&known, &record.id);
            if rows.is_empty() {
                front_height = height;
            }
            let is_staying = !record.is_leaving;
            let id = record.id.to_string();
            let row = ToastRow {
                key: Key::here(),
                record,
                position: self.position,
                heights,
                place: Place {
                    index,
                    offset,
                    front_height,
                    is_spread,
                },
                is_held: is_expanded.get(),
            };
            rows.push(row.key(id));
            if is_staying {
                index += 1;
                offset += height + GAP;
            }
        }
        let shown = index.min(VISIBLE_TOASTS);
        let behind = shown.saturating_sub(1) as f32;
        let mut height = front_height + behind * GAP;
        if is_spread {
            height = (offset - GAP).max(front_height);
        }
        // The last toast written is on top: it is drawn last.
        rows.reverse();
        div()
            .id("stack")
            .role(Role::Region)
            .aria_label("Notifications")
            .look(stack_look(self.position, window))
            .h(px(height))
            .occlude()
            .on_hover(move |is_over, _, _| is_expanded.set(*is_over))
            .children(rows)
    }
}

#[derive(Clone, Copy)]
struct Place {
    /// How many toasts are in front of this one.
    index: usize,
    offset: f32,
    front_height: f32,
    is_spread: bool,
}

struct ToastRow {
    key: Key,
    record: ToastRecord,
    position: ToastPosition,
    heights: Heights,
    place: Place,
    is_held: bool,
}

component!(ToastRow);

fn remember_height(heights: Heights, id: ToastId, height: f32) {
    heights.with_mut(|heights| {
        heights.retain(|(known, _)| *known != id);
        heights.push((id, height));
    });
}

/// How far the toast is from its corner, and how small it is behind the others.
fn resting(look: Look, place: Place, lift: f32) -> Look {
    if place.is_spread {
        return look.translate_y(px(lift * place.offset));
    }
    let index = place.index as f32;
    look.translate_y(px(lift * GAP * index))
        .scale(1.0 - SCALE_STEP * index)
}

fn leaving(look: Look, place: Place, lift: f32, out: Option<SwipeOut>) -> Look {
    let look = look.opacity(0.0).transition_duration(LEAVE_MS);
    if let Some(out) = out {
        return match out {
            SwipeOut::Left => look.translate_x(relative(-1.0)),
            SwipeOut::Right => look.translate_x(relative(1.0)),
            SwipeOut::Up => look.translate_y(relative(-1.0)),
            SwipeOut::Down => look.translate_y(relative(1.0)),
        };
    }
    let is_front = place.index == 0;
    if is_front {
        return look.translate_y(relative(-lift));
    }
    if place.is_spread {
        return look.translate_y_calc(-lift, px(lift * place.offset));
    }
    look.translate_y(relative(0.4))
}

fn spoken_text(record: &ToastRecord) -> String {
    let parts = [&record.title, &record.options.description];
    let mut words = Vec::new();
    for part in parts.into_iter().flatten() {
        if let ToastContent::Text(text) = part {
            words.push(text.clone());
        }
    }
    words.join(". ")
}

#[derive(Clone, Copy)]
struct Closing {
    timer: CopyValue<ToastTimer>,
    waiting: CopyValue<Option<Timer>>,
    revision: CopyValue<u64>,
}

#[derive(Clone, PartialEq)]
struct ClosingState {
    revision: u64,
    is_paused: bool,
    is_leaving: bool,
}

/// Dismisses the toast once it has been seen long enough. The time stands still while the
/// pointer is on the stack, and while the window is hidden.
#[track_caller]
fn use_closing(window: &mut Window, cx: &mut App, record: &ToastRecord, is_paused: bool) {
    let own_duration = record.options.duration;
    let duration = toast_duration(own_duration, None);
    let closes = closes_on_its_own(Some(record.kind), own_duration);
    let closing = Closing {
        timer: use_hook(window, cx, || CopyValue::new(ToastTimer::new(duration))),
        waiting: use_hook(window, cx, || CopyValue::new(None)),
        revision: use_hook(window, cx, || CopyValue::new(0)),
    };
    let state = ClosingState {
        revision: record.revision,
        is_paused,
        is_leaving: record.is_leaving,
    };
    let id = record.id.clone();
    let on_auto_close = record.options.on_auto_close.clone();
    use_reactive_effect(window, cx, state, move |state: ClosingState| {
        let waiting = closing.waiting.write().take();
        if let Some(waiting) = waiting {
            waiting.clear();
        }
        let is_new = closing.revision.get() != state.revision;
        if is_new {
            closing.revision.set(state.revision);
            closing.timer.set(ToastTimer::new(duration));
        }
        if !closes || state.is_leaving {
            return;
        }
        if state.is_paused {
            closing.timer.with_mut(|timer| timer.pause(now_ms()));
            return;
        }
        let remaining = closing.timer.with_mut(|timer| timer.start(now_ms()));
        let Some(remaining) = remaining else {
            return;
        };
        let id = id.clone();
        let on_auto_close = on_auto_close.clone();
        let close = move || {
            if let Some(on_auto_close) = on_auto_close {
                on_auto_close(&id);
            }
            toast::dismiss(id);
        };
        let waiting = start_timeout(close, remaining.max(0.0) as u64);
        closing.waiting.set(Some(waiting));
    });
}

#[derive(Clone, Copy)]
struct Swiping {
    swipe: CopyValue<Swipe>,
    /// Where the toast is drawn while it is held.
    amount: Signal<Option<SwipeAmount>>,
    directions: SwipeDirections,
}

fn place_of(position: gpui::Point<Pixels>) -> (f64, f64) {
    let x = f32::from(position.x);
    let y = f32::from(position.y);
    (f64::from(x), f64::from(y))
}

impl Swiping {
    fn press(&self, event: &MouseDownEvent) {
        let (x, y) = place_of(event.position);
        self.swipe
            .with_mut(|swipe| swipe.press(x, y, now_ms(), false));
    }

    fn drag(&self, event: &MouseMoveEvent) {
        let is_tracking = self.swipe.peek().is_tracking();
        if !is_tracking {
            return;
        }
        let (x, y) = place_of(event.position);
        let directions = self.directions;
        let amount = self
            .swipe
            .with_mut(|swipe| swipe.drag(x, y, directions, false));
        if amount.is_some() {
            self.amount.set(amount);
        }
    }

    fn release(&self, dismiss: &Callback<()>) {
        let is_tracking = self.swipe.peek().is_tracking();
        if !is_tracking {
            return;
        }
        let directions = self.directions;
        let end = self
            .swipe
            .with_mut(|swipe| swipe.release(now_ms(), directions));
        self.amount.set(None);
        let is_out = matches!(end, SwipeEnd::Dismiss(_));
        if is_out {
            dismiss.call(());
        }
    }

    fn probe(self, dismiss: Callback<()>) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                    if phase.capture() {
                        self.drag(event);
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                    if phase.capture() {
                        self.release(&dismiss);
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

struct ToastButton {
    id: &'static str,
    look: Look,
    action: ToastAction,
    dismiss: Callback<()>,
}

impl ToastButton {
    fn draw(self) -> impl IntoElement {
        let on_click = self.action.on_click;
        let dismiss = self.dismiss;
        div()
            .id(self.id)
            .role(Role::Button)
            .focusable()
            .tab_index(0)
            .look(self.look)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |event: &ClickEvent, window, cx| {
                let asked = control::handle(window, cx, || on_click(event));
                if !asked.prevents_default {
                    dismiss.call(());
                }
            })
            .child(draw_content(&self.action.label))
    }
}

fn usual_toast(record: &ToastRecord, dismiss: &Callback<()>) -> Boxed {
    let icon = icon_of(record).map(|icon| {
        let look = Look::new().flex().flex_shrink_0();
        div().look(look).child(icon)
    });
    let title = record.title.as_ref().map(draw_content);
    let description = record.options.description.as_ref().map(draw_content);
    let words = Look::new().flex().min_w_0().flex_1().flex_col();
    let words = div()
        .look(words)
        .children(title.map(|title| div().look(toast_title()).child(title)))
        .children(description.map(|text| div().look(toast_description()).child(text)));
    let cancel = record.options.cancel.clone().map(|action| {
        let button = ToastButton {
            id: "cancel",
            look: cancel_button(),
            action,
            dismiss: dismiss.clone(),
        };
        button.draw()
    });
    let action = record.options.action.clone().map(|action| {
        let button = ToastButton {
            id: "action",
            look: action_button(),
            action,
            dismiss: dismiss.clone(),
        };
        button.draw()
    });
    div()
        .look(toast_row())
        .children(icon)
        .child(words)
        .children(cancel)
        .children(action)
}

fn draw_close(dismiss: Callback<()>) -> impl IntoElement {
    div()
        .id("close")
        .role(Role::Button)
        .aria_label("Close toast")
        .focusable()
        .tab_index(0)
        .look(close_button())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, _| dismiss.call(()))
        .child(XIcon::new())
}

impl RenderOnce for ToastRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let record = self.record;
        let place = self.place;
        let is_leaving = record.is_leaving;
        let swiping = Swiping {
            swipe: use_hook(window, cx, || CopyValue::new(Swipe::default())),
            amount: use_signal(window, cx, || None),
            directions: SwipeDirections::of_position(self.position),
        };
        let amount = swiping.amount.get();
        let is_visible = use_document_visible(window, cx).get();
        let is_paused = self.is_held || !is_visible || amount.is_some();
        use_closing(window, cx, &record, is_paused);
        let left = record.id.clone();
        use_reactive_effect(window, cx, is_leaving, move |is_leaving| {
            if is_leaving {
                let left = left.clone();
                start_timeout(move || toast::forget(&left), LEAVE_MS);
            }
        });
        let words = spoken_text(&record);
        use_reactive_effect(window, cx, record.revision, move |_| {
            announce(&words, Politeness::Polite, DEFAULT_TIMEOUT_MS);
        });
        let measured = use_measured_size(window, cx);
        let height = measured.size().map(|size| size.height as f32);
        let heights = self.heights;
        let measured_id = record.id.clone();
        use_reactive_effect(window, cx, height, move |height| {
            if let Some(height) = height {
                remember_height(heights, measured_id.clone(), height);
            }
        });
        let gone_id = record.id.clone();
        use_drop(window, cx, move || {
            if let Ok(mut heights) = heights.try_write() {
                heights.retain(|(known, _)| *known != gone_id);
            }
        });

        let is_dismissible = record.options.dismissible.unwrap_or(true);
        let dismissed_id = record.id.clone();
        let on_dismiss = record.options.on_dismiss.clone();
        let dismiss = Callback::new(move |()| {
            if !is_dismissible {
                return;
            }
            if let Some(on_dismiss) = &on_dismiss {
                on_dismiss(&dismissed_id);
            }
            toast::dismiss(dismissed_id.clone());
        });

        let is_front = place.index == 0;
        let is_behind = !is_front && !place.is_spread;
        let mut lift = -1.0;
        let mut corner = Look::new().bottom_0();
        if is_at_top(self.position) {
            lift = 1.0;
            corner = Look::new().top_0();
        }
        let is_custom = record.custom.is_some();
        let mut surface = toast_surface();
        if is_custom {
            surface = Look::new().absolute().left_0().right_0();
        }
        let motion = Look::new()
            .transition(
                Moves::MOVE | Moves::OPACITY | Moves::SIZE,
                MOVE_MS,
                Curve::Standard,
            )
            .starting(move |look| look.opacity(0.0).translate_y(relative(-lift)));
        let given = record.options.look.clone().unwrap_or_default();
        let mut look = resting(cn([surface, corner, motion, given]), place, lift);
        let is_hidden = place.index >= VISIBLE_TOASTS;
        if is_hidden {
            look = look.opacity(0.0);
        }
        if is_behind {
            look = look.h(px(place.front_height)).overflow_hidden();
        } else if let Some(height) = height {
            look = look.h(px(height));
        }
        if let Some(amount) = amount {
            let mut down = amount.y as f32;
            if place.is_spread {
                down += lift * place.offset;
            }
            look = look
                .no_transition()
                .translate(px(amount.x as f32), px(down));
        }
        if is_leaving {
            let out = swiping.swipe.peek().out();
            look = leaving(look, place, lift, out);
        }
        let content = match &record.custom {
            Some(custom) => div().look(Look::new().w_full()).child(custom()),
            None => usual_toast(&record, &dismiss),
        };
        let shows_close = record.options.close_button.unwrap_or(false) && !is_custom;
        let is_usable = !is_leaving && !is_hidden;
        div()
            .id("toast")
            .look(look)
            .when(is_usable && is_dismissible, |toast| {
                toast
                    .on_mouse_down(MouseButton::Left, move |event, _, _| swiping.press(event))
                    .child(swiping.probe(dismiss.clone()))
            })
            .child(content.child(measured.probe()))
            .when(shows_close, |toast| toast.child(draw_close(dismiss)))
    }
}
