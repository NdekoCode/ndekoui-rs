use std::collections::HashMap;

use gpui::{BoxShadow, CursorStyle, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::look::{Curve, Moves};
use ndekoui_gpui::motion::{
    Carry, DragArea, DragAxis, DragDirection, DragElastic, DragLimits, DragOptions, LayoutSlide,
    PanInfo, Point, ReorderKeyAction, ReorderKeyPress, Transition, reorder_key_action, use_drag,
    use_drag_area, use_layout_slide,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SETTLE: Transition = Transition::spring(0.3, 0.0);

const SETTLE_MS: u64 = 300;

const DRAG_ELASTIC: f64 = 0.08;

const LIFTED: f32 = 1.02;

const IS_RIGHT_TO_LEFT: bool = false;

const HINT: &str = "Drag the handle, use the move buttons, or press Space to pick up the row, the arrow keys to move it and Space to drop it.";

fn list_look() -> Look {
    Look::new().relative().flex().flex_col().gap(px(8.0))
}

fn row_look() -> Look {
    let theme = theme();
    let shade = gpui::black().opacity(0.04);
    let shadow = BoxShadow::new(px(0.0), px(1.0), shade).blur_radius(px(2.0));
    Look::new()
        .relative()
        .flex()
        .items_center()
        .gap(px(4.0))
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .p(px(6.0))
        .ring(theme.hairline, theme.border)
        .shadow_css(&[shadow])
        .focus_visible(|look| look.outline(px(2.0), theme.ring).outline_offset(px(2.0)))
}

fn lift_look(is_held: bool, is_away: bool, reduces_motion: bool) -> Look {
    let is_lifted = is_held && !reduces_motion;
    let mut look = Look::new().transition(Moves::MOVE, SETTLE_MS, Curve::OutStrong);
    look = look.scale(1.0);
    if is_lifted {
        look = look.scale(LIFTED);
    }
    if is_away {
        look = look.z(1);
    }
    look
}

fn is_away(offset: Point) -> bool {
    offset != Point { x: 0.0, y: 0.0 }
}

fn handle_look() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .size(px(28.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor(CursorStyle::OpenHand)
        .rounded(theme.radius_md)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme.foreground.opacity(0.05))
                .text_color(theme.foreground)
        })
        .active(|look| look.cursor(CursorStyle::ClosedHand))
}

fn move_item<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut next = items.to_vec();
    let moved = next.remove(from);
    next.insert(to, moved);
    next
}

fn tab_stop_of(keys: &[String], active: Option<String>) -> Option<String> {
    let focused = active.filter(|key| keys.contains(key));
    focused.or_else(|| keys.first().cloned())
}

fn web_key_of(key: &str) -> &str {
    match key {
        "space" => " ",
        "escape" => "Escape",
        "up" => "ArrowUp",
        "left" => "ArrowLeft",
        "down" => "ArrowDown",
        "right" => "ArrowRight",
        other => other,
    }
}

type Handles = HashMap<String, FocusHandle>;

#[derive(Clone)]
struct List {
    keys: CopyValue<Vec<String>>,
    handles: CopyValue<Handles>,
    active: Signal<Option<String>>,
    area: DragArea,
    slide: LayoutSlide,
    on_move: Callback<(usize, usize)>,
    on_reorder: Callback<(usize, usize)>,
    on_press: Callback<()>,
    on_drag_end: Callback<PanInfo>,
}

fn row_focus(list: &List, key: &str, is_tab_stop: bool, cx: &mut App) -> FocusHandle {
    let mut handles = list.handles.write();
    let handle = handles.entry(key.to_string());
    let handle = handle.or_insert_with(|| cx.focus_handle());
    handle.clone().tab_stop(is_tab_stop)
}

struct ReorderRow {
    key: Key,
    list: List,
    item_key: String,
    label: String,
    index: usize,
    count: usize,
    is_tab_stop: bool,
    content: AnyElement,
}

component!(ReorderRow);

#[derive(Clone, Copy)]
struct Spot {
    index: usize,
    count: usize,
    grabbed_at: Signal<Option<usize>>,
}

fn press_key(list: &List, spot: Spot, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let Spot {
        index,
        count,
        grabbed_at,
    } = spot;
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.alt || modifiers.control || modifiers.platform;
    let grabbed = *grabbed_at.peek();
    let press = ReorderKeyPress {
        key: web_key_of(&event.keystroke.key),
        has_modifier,
        is_repeat: event.is_held,
        is_grabbed: grabbed.is_some(),
        is_right_to_left: IS_RIGHT_TO_LEFT,
    };
    let action = reorder_key_action(press, DragAxis::Y, index, count);
    match action {
        ReorderKeyAction::Pass => return,
        ReorderKeyAction::Hold => {}
        ReorderKeyAction::Grab => grabbed_at.set(Some(index)),
        ReorderKeyAction::Drop => grabbed_at.set(None),
        ReorderKeyAction::Restore => {
            grabbed_at.set(None);
            let from = grabbed.unwrap_or(index);
            let has_moved = from != index;
            if has_moved {
                list.on_move.call((index, from));
            }
        }
        ReorderKeyAction::Move(target) => list.on_move.call((index, target)),
        ReorderKeyAction::Focus(target) => focus_row(list, target, window, cx),
    }
    window.prevent_default();
    cx.stop_propagation();
}

fn focus_row(list: &List, target: usize, window: &mut Window, cx: &mut App) {
    let handle = {
        let keys = list.keys.peek();
        let handles = list.handles.peek();
        let key = keys.get(target);
        key.and_then(|key| handles.get(key).cloned())
    };
    if let Some(handle) = handle {
        handle.focus(window, cx);
    }
}

fn follow_focus(row: &ReorderRow, handle: &FocusHandle, spot: Spot, window: &Window, cx: &App) {
    let has_focus = handle.contains_focused(window, cx);
    if !has_focus {
        let is_grabbed = spot.grabbed_at.peek().is_some();
        if is_grabbed {
            spot.grabbed_at.set(None);
        }
        return;
    }
    let active = row.list.active;
    let is_active = active.peek().as_ref() == Some(&row.item_key);
    if !is_active {
        active.set(Some(row.item_key.clone()));
    }
}

fn move_button(label: String, is_disabled: bool) -> Button {
    let look = Look::new().text_color(theme().muted_foreground);
    Button::new()
        .key(label.clone())
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .look(look)
        .aria_label(label)
        .disabled(is_disabled)
        .focusable_when_disabled(true)
}

impl RenderOnce for ReorderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduces_motion = prefers_reduced_motion(cx);
        let grabbed_at = use_signal(window, cx, || None::<usize>);
        let index = self.index;
        let count = self.count;
        let spot = Spot {
            index,
            count,
            grabbed_at,
        };
        let list = self.list.clone();
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: DragLimits::Inside(list.area),
                elastic: DragElastic::Uniform(DRAG_ELASTIC),
                snaps_to_origin: true,
                listens: false,
                on_end: Some(list.on_drag_end.clone()),
                reorders: Some((list.area, index)),
                on_reorder: Some(list.on_reorder.clone()),
                ..DragOptions::new(Some(DragDirection::Y))
            },
        );
        let handle = row_focus(&list, &self.item_key, self.is_tab_stop, cx);
        follow_focus(&self, &handle, spot, window, cx);

        let is_dragging = drag.is_dragging();
        let is_away = is_away(drag.offset());
        let is_held = is_dragging || grabbed_at.get().is_some();
        let is_first = index == 0;
        let is_last = index + 1 == count;

        let on_press = list.on_press.clone();
        let grip = div()
            .id("handle")
            .on_mouse_down(MouseButton::Left, move |event, _window, _cx| {
                on_press.call(());
                drag.start(event);
            })
            .look(handle_look())
            .child(GripVerticalIcon::new().size(px(16.0)));
        let content = Look::new().min_w_0().flex_1().px(px(4.0));
        let content = div().look(content).child(self.content);

        let label = self.label;
        let up_list = list.clone();
        let up = move_button(format!("Move {label} up"), is_first)
            .on_click(move |_| {
                let above = index.saturating_sub(1);
                up_list.on_move.call((index, above));
            })
            .child(ChevronUpIcon::new());
        let down_list = list.clone();
        let down = move_button(format!("Move {label} down"), is_last)
            .on_click(move |_| down_list.on_move.call((index, index + 1)))
            .child(ChevronDownIcon::new());

        let key_list = list.clone();
        let row_handle = handle.clone();
        let slide = list.slide.item(&self.item_key).held(is_dragging);
        div()
            .id("row")
            .role(Role::ListItem)
            .track_focus(&handle)
            .aria_description(HINT)
            .on_key_down(move |event, window, cx| {
                if row_handle.is_focused(window) {
                    press_key(&key_list, spot, event, window, cx);
                }
            })
            .look(cn([
                row_look(),
                lift_look(is_held, is_away, reduces_motion),
            ]))
            .child(grip)
            .child(content)
            .child(up)
            .child(down)
            .carried(drag)
            .carried(slide)
    }
}

pub struct ReorderList<T: Clone + PartialEq + 'static> {
    key: Key,
    items: Vec<T>,
    on_reorder: Option<Callback<Vec<T>>>,
    get_key: Option<Callback<T, String>>,
    get_label: Option<Callback<T, String>>,
    render_item: Option<Callback<T, AnyElement>>,
    look: Look,
    aria_label: Option<SharedString>,
}

component!([T: Clone + PartialEq + 'static] ReorderList<T>);
ndekoui_gpui::default_new!([T: Clone + PartialEq + 'static] ReorderList<T>);

impl<T: Clone + PartialEq + 'static> ReorderList<T> {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            on_reorder: None,
            get_key: None,
            get_label: None,
            render_item: None,
            look: Look::new(),
            aria_label: None,
        }
    }

    pub fn items(mut self, items: Vec<T>) -> Self {
        self.items = items;
        self
    }

    pub fn on_reorder(mut self, on_reorder: impl Into<Callback<Vec<T>>>) -> Self {
        self.on_reorder = Some(on_reorder.into());
        self
    }

    pub fn get_key(mut self, get_key: impl Into<Callback<T, String>>) -> Self {
        self.get_key = Some(get_key.into());
        self
    }

    pub fn get_label(mut self, get_label: impl Into<Callback<T, String>>) -> Self {
        self.get_label = Some(get_label.into());
        self
    }

    pub fn render_item(mut self, render_item: impl Into<Callback<T, AnyElement>>) -> Self {
        self.render_item = Some(render_item.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

fn text_of<T: 'static>(reader: Option<&Callback<T, String>>, item: T) -> String {
    let text = reader.map(|reader| reader.call(item));
    text.unwrap_or_default()
}

fn announce_move(label: &str, index: usize, count: usize) {
    let position = index + 1;
    let message = format!("{label} moved to position {position} of {count}");
    announce(&message, Politeness::Polite, DEFAULT_TIMEOUT_MS);
}

impl<T: Clone + PartialEq + 'static> RenderOnce for ReorderList<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduces_motion = prefers_reduced_motion(cx);
        let active = use_signal(window, cx, || None::<String>);
        let slide = use_layout_slide(window, cx);
        let area = use_drag_area(window, cx);
        let handles = use_hook(window, cx, || CopyValue::new(Handles::new()));
        let latest_keys = use_hook(window, cx, || CopyValue::new(Vec::<String>::new()));
        let is_pointer_dragging = use_hook(window, cx, || CopyValue::new(false));
        let dragged_key = use_hook(window, cx, || CopyValue::new(None::<String>));
        let labels = use_hook(window, cx, || CopyValue::new(Vec::<String>::new()));
        let latest_items = use_hook(window, cx, || CopyValue::new(Vec::<T>::new()));

        let get_key = self.get_key.as_ref();
        let get_label = self.get_label.as_ref();
        let items = self.items;
        let keys = items.iter().map(|item| text_of(get_key, item.clone()));
        let keys: Vec<String> = keys.collect();
        let names = items.iter().map(|item| text_of(get_label, item.clone()));
        let names: Vec<String> = names.collect();
        labels.set(names.clone());
        latest_items.set(items.clone());
        latest_keys.set(keys.clone());
        handles.with_mut(|handles| handles.retain(|key, _| keys.contains(key)));
        slide.follow(&keys.join(" "), &SETTLE, reduces_motion);

        let on_reorder = self.on_reorder;
        let send_order = Callback::new(move |(from, to): (usize, usize)| {
            let current = latest_items.get();
            if let Some(on_reorder) = &on_reorder {
                on_reorder.call(move_item(&current, from, to));
            }
        });
        let send_move = send_order.clone();
        let on_move = Callback::new(move |(from, to): (usize, usize)| {
            let label = labels.peek()[from].clone();
            let count = labels.peek().len();
            send_move.call((from, to));
            announce_move(&label, to, count);
        });
        let on_list_reorder = Callback::new(move |(from, to): (usize, usize)| {
            let label = labels.peek()[from].clone();
            let key = latest_keys.peek()[from].clone();
            let count = labels.peek().len();
            send_order.call((from, to));
            dragged_key.set(Some(key));
            let is_dragging = *is_pointer_dragging.peek();
            if !is_dragging {
                announce_move(&label, to, count);
            }
        });
        let on_press = Callback::new(move |()| {
            is_pointer_dragging.set(true);
            dragged_key.set(None);
        });
        let on_drag_end = Callback::new(move |_: PanInfo| {
            is_pointer_dragging.set(false);
            let Some(moved) = dragged_key.get() else {
                return;
            };
            let index = latest_keys.peek().iter().position(|key| *key == moved);
            let Some(index) = index else {
                return;
            };
            let label = labels.peek()[index].clone();
            let count = labels.peek().len();
            announce_move(&label, index, count);
        });
        let list = List {
            keys: latest_keys,
            handles,
            active,
            area,
            slide,
            on_move,
            on_reorder: on_list_reorder,
            on_press,
            on_drag_end,
        };

        let count = items.len();
        let tab_stop = tab_stop_of(&keys, active.get());
        let render_item = self.render_item;
        let mut drawn = Vec::with_capacity(count);
        for (index, item) in items.into_iter().enumerate() {
            let item_key = keys[index].clone();
            let is_tab_stop = tab_stop.as_ref() == Some(&item_key);
            let content = render_item.as_ref().map(|render| render.call(item));
            let content = content.unwrap_or_else(|| div().into_any_element());
            let row = ReorderRow {
                key: Key::here().named(item_key.clone()),
                list: list.clone(),
                item_key,
                label: names[index].clone(),
                index,
                count,
                is_tab_stop,
                content,
            };
            drawn.push(row);
        }
        let mut root = div().id("list").role(Role::List);
        if let Some(label) = self.aria_label {
            root = root.aria_label(label);
        }
        root.look(cn([list_look(), self.look]))
            .child(area.probe())
            .children(drawn)
    }
}
