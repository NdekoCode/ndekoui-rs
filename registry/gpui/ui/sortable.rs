#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::collections::HashMap;

use gpui::accesskit::Toggled;
use gpui::{
    Bounds, Hitbox, KeyDownEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Role,
    deferred, point,
};
use ndekoui_gpui::dnd::{
    Activation, DragSession, Droppable, KeyAction, Over, Pending, SortablePlace, SortingArgs,
    SortingStrategy, array_move, closest_center, is_arrow, is_same_over, key_action, over_of,
    pending_verdict, sortable_keyboard_coordinates, starts_drag,
};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::icons::GripVerticalIcon;
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, LayoutSlide, Mover, PageBox, Point, Transition, use_layout_slide,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const SETTLE: Transition = Transition::spring(0.3, 0.0);

const SORT_MS: u64 = 220;

const KEYBOARD_MS: f64 = 250.0;

const LEAST_TRAVEL: f64 = 0.5;

const DRAGGED_OPACITY: f32 = 0.4;

const ACTIVATION: Activation = Activation::Distance(4.0);

const CONTAINER: &str = "sortable";

const INSTRUCTIONS: &str = "Press Space or Enter to pick up an item, the arrow keys to move it, Space or Enter to drop it, Escape to cancel.";

fn list_look() -> Look {
    Look::new().flex().flex_col().gap_2()
}

fn grid_look() -> Look {
    Look::new().grid().gap_3()
}

fn item_look() -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .relative()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[shade])
}

fn halo(look: Look) -> Look {
    look.ring(px(3.0), theme().ring.opacity(0.25))
}

fn grab_look() -> Look {
    Look::new()
        .cursor_grab()
        .focus_visible(halo)
        .active(|look| look.cursor_grabbing())
}

fn handle_look() -> Look {
    let wash = theme().foreground.opacity(0.05);
    let ink = theme().foreground;
    let look = Look::new()
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash).text_color(ink));
    cn([look, grab_look()])
}

fn lifted_look() -> Look {
    Look::new()
        .surface_raised()
        .rounded(theme().radius_xl)
        .cursor_grabbing()
}

fn marker_look() -> Look {
    Look::new()
        .absolute()
        .top_1()
        .bottom_1()
        .w(px(2.0))
        .rounded_full()
        .bg(theme().primary)
}

fn with_handle_look() -> Look {
    Look::new().flex().items_center().gap_1().p(px(6.0))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortableLayout {
    #[default]
    List,
    Grid,
}

impl SortableLayout {
    fn look(self) -> Look {
        match self {
            Self::List => list_look(),
            Self::Grid => grid_look(),
        }
    }
}

#[derive(Clone)]
struct Press {
    key: String,
    at: Point,
}

#[derive(Clone)]
struct Sorting {
    session: DragSession,
    over: Option<Over>,
}

/// A way from one place to another, both in the window.
#[derive(Clone, Copy)]
struct Flight {
    from: Point,
    to: Point,
    started_at: f64,
    ms: f64,
    easing: CubicBezier,
}

impl Flight {
    fn still(at: Point) -> Self {
        Self {
            from: at,
            to: at,
            started_at: 0.0,
            ms: 0.0,
            easing: KEYBOARD_EASING,
        }
    }

    fn progress(&self) -> f64 {
        let is_instant = self.ms <= 0.0;
        if is_instant {
            return 1.0;
        }
        let elapsed = now_ms() - self.started_at;
        let progress = elapsed / self.ms;
        progress.clamp(0.0, 1.0)
    }

    fn place(&self) -> Point {
        let share = self.easing.ease(self.progress());
        let x = self.from.x + (self.to.x - self.from.x) * share;
        let y = self.from.y + (self.to.y - self.from.y) * share;
        Point { x, y }
    }
}

const KEYBOARD_EASING: CubicBezier = CubicBezier::new(0.25, 0.1, 0.25, 1.0);

const DROP_EASING: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

/// What every row of one list shares.
#[derive(Clone, Copy, PartialEq)]
struct Board {
    sorting: Signal<Option<Sorting>>,
    landing: Signal<Option<String>>,
    press: CopyValue<Option<Press>>,
    flight: CopyValue<Flight>,
    boxes: CopyValue<HashMap<String, PageBox>>,
    keys: CopyValue<Vec<String>>,
    labels: CopyValue<Vec<String>>,
    has_reordered: CopyValue<bool>,
    reduces_motion: CopyValue<bool>,
    on_move: CopyValue<Option<Callback<(usize, usize)>>>,
}

#[track_caller]
fn use_board(window: &mut Window, cx: &mut App) -> Board {
    let origin = Point { x: 0.0, y: 0.0 };
    Board {
        sorting: use_signal(window, cx, || None),
        landing: use_signal(window, cx, || None),
        press: use_hook(window, cx, || CopyValue::new(None)),
        flight: use_hook(window, cx, || CopyValue::new(Flight::still(origin))),
        boxes: use_hook(window, cx, || CopyValue::new(HashMap::new())),
        keys: use_hook(window, cx, || CopyValue::new(Vec::new())),
        labels: use_hook(window, cx, || CopyValue::new(Vec::new())),
        has_reordered: use_hook(window, cx, || CopyValue::new(false)),
        reduces_motion: use_hook(window, cx, || CopyValue::new(false)),
        on_move: use_hook(window, cx, || CopyValue::new(None)),
    }
}

fn page_box_of(bounds: Bounds<Pixels>) -> PageBox {
    PageBox {
        left: f64::from(bounds.origin.x),
        top: f64::from(bounds.origin.y),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

fn page_point_of(position: gpui::Point<Pixels>) -> Point {
    Point {
        x: f64::from(position.x),
        y: f64::from(position.y),
    }
}

fn corner_of(rect: PageBox) -> Point {
    Point {
        x: rect.left,
        y: rect.top,
    }
}

/// The name a web page gives to the key, which the rules of a drag are written with.
fn code_of(key: &str) -> &str {
    match key {
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "space" => "Space",
        "enter" => "Enter",
        "tab" => "Tab",
        "escape" => "Escape",
        _ => key,
    }
}

fn position_of(keys: &[String], key: &str) -> Option<usize> {
    keys.iter().position(|listed| listed == key)
}

fn moved_text_of(label: &str, position: Option<usize>, count: usize) -> String {
    let Some(position) = position else {
        return format!("{label} is not over a place");
    };
    let place = position + 1;
    format!("{label} is at place {place} of {count}")
}

fn say(message: &str) {
    announce(message, Politeness::Assertive, DEFAULT_TIMEOUT_MS);
}

impl Board {
    fn active_key(&self) -> Option<String> {
        let sorting = self.sorting.read();
        let sorting = sorting.as_ref()?;
        Some(sorting.session.active.clone())
    }

    fn over_key(&self) -> Option<String> {
        let sorting = self.sorting.read();
        let over = sorting.as_ref()?.over.as_ref()?;
        Some(over.id.clone())
    }

    /// The row drawn above the list: the one held, or the one going back to its place.
    fn shown_key(&self) -> Option<String> {
        let active = self.active_key();
        active.or_else(|| self.landing.get())
    }

    fn index_of(&self, key: &str) -> Option<usize> {
        position_of(&self.keys.peek(), key)
    }

    fn label_of(&self, key: &str) -> String {
        let index = self.index_of(key);
        let labels = self.labels.peek();
        let label = index.and_then(|index| labels.get(index));
        label.cloned().unwrap_or_default()
    }

    fn droppables(&self) -> Vec<Droppable> {
        let keys = self.keys.peek();
        let boxes = self.boxes.peek();
        let listed = keys.iter().enumerate();
        let measured = listed.filter_map(|(index, key)| {
            let rect = boxes.get(key)?;
            let container = CONTAINER.to_string();
            Some(Droppable {
                id: key.clone(),
                rect: *rect,
                sortable: Some(SortablePlace { container, index }),
            })
        });
        measured.collect()
    }

    fn say_place(&self, sorting: &Sorting) {
        let label = self.label_of(&sorting.session.active);
        let over = sorting.over.as_ref();
        let position = over.and_then(|over| self.index_of(&over.id));
        let count = self.keys.peek().len();
        say(&moved_text_of(&label, position, count));
    }

    fn start(&self, key: String, at: Option<Point>) {
        let rect = self.boxes.peek().get(&key).copied();
        let Some(rect) = rect else {
            return;
        };
        let label = self.label_of(&key);
        say(&format!("Picked up {label}"));
        self.landing.set(None);
        self.has_reordered.set(false);
        self.flight.set(Flight::still(corner_of(rect)));
        let session = DragSession::new(key, rect, at, None);
        self.detect(Sorting {
            session,
            over: None,
        });
    }

    fn detect(&self, mut sorting: Sorting) {
        let droppables = self.droppables();
        let args = sorting.session.collision_args(&droppables);
        let collisions = closest_center(&args);
        let over = over_of(&collisions, &droppables);
        let is_same = is_same_over(over.as_ref(), sorting.over.as_ref());
        sorting.over = over;
        if !is_same {
            self.say_place(&sorting);
        }
        self.sorting.set(Some(sorting));
    }

    fn move_pointer(&self, at: Point) {
        let press = self.press.get();
        if let Some(press) = press {
            let verdict = pending_verdict(ACTIVATION, press.at, at);
            if verdict != Pending::Start {
                return;
            }
            self.press.set(None);
            self.start(press.key, Some(press.at));
        }
        let sorting = self.sorting.peek().clone();
        let Some(mut sorting) = sorting else {
            return;
        };
        let Some(from) = sorting.session.activation else {
            return;
        };
        sorting.session.translate = Point {
            x: at.x - from.x,
            y: at.y - from.y,
        };
        let held_at = corner_of(sorting.session.collision_rect());
        self.flight.set(Flight::still(held_at));
        self.detect(sorting);
    }

    fn move_by_key(&self, code: &str) {
        let sorting = self.sorting.peek().clone();
        let Some(mut sorting) = sorting else {
            return;
        };
        let droppables = self.droppables();
        let over = sorting.over.clone();
        let args = sorting.session.keyboard_args(code, &droppables, over);
        let Some(target) = sortable_keyboard_coordinates(&args) else {
            return;
        };
        sorting.session.translate = sorting.session.keyboard_translate(target);
        self.fly_to(target, KEYBOARD_MS, KEYBOARD_EASING);
        self.detect(sorting);
    }

    fn fly_to(&self, to: Point, ms: f64, easing: CubicBezier) {
        let from = self.flight.peek().place();
        let is_still = *self.reduces_motion.peek();
        if is_still {
            self.flight.set(Flight::still(to));
            return;
        }
        self.flight.set(Flight {
            from,
            to,
            started_at: now_ms(),
            ms,
            easing,
        });
    }

    fn finish(&self) {
        self.press.set(None);
        let sorting = self.sorting.peek().clone();
        let Some(sorting) = sorting else {
            return;
        };
        self.sorting.set(None);
        self.say_place(&sorting);
        self.land(&sorting);
        let from = self.index_of(&sorting.session.active);
        let to = sorting.over.and_then(|over| self.index_of(&over.id));
        let (Some(from), Some(to)) = (from, to) else {
            return;
        };
        if from == to {
            return;
        }
        self.has_reordered.set(true);
        let on_move = self.on_move.get();
        if let Some(on_move) = on_move {
            on_move.call((from, to));
        }
    }

    fn cancel(&self) {
        self.press.set(None);
        let sorting = self.sorting.peek().clone();
        let Some(sorting) = sorting else {
            return;
        };
        self.sorting.set(None);
        let label = self.label_of(&sorting.session.active);
        say(&format!("{label} went back to its place"));
        self.land(&sorting);
    }

    /// The row drawn above the list joins the place its own row has in the list.
    fn land(&self, sorting: &Sorting) {
        let is_still = *self.reduces_motion.peek();
        if is_still {
            return;
        }
        let from = self.flight.peek().place();
        self.fly_to(from, SORT_MS as f64, DROP_EASING);
        let board = *self;
        let key = sorting.session.active.clone();
        self.landing.set(Some(key.clone()));
        let started_at = self.flight.peek().started_at;
        let clear = move || {
            let is_same = board.flight.peek().started_at == started_at;
            if is_same {
                board.landing.set(None);
            }
        };
        start_timeout(clear, SORT_MS);
    }

    fn on_key_down(&self, key: &str, event: &KeyDownEvent, cx: &mut App) {
        let code = code_of(&event.keystroke.key);
        let sorting = self.sorting.peek().clone();
        let Some(sorting) = sorting else {
            if starts_drag(code) {
                cx.stop_propagation();
                self.start(key.to_string(), None);
            }
            return;
        };
        let action = key_action(code);
        let is_by_keyboard = sorting.session.is_keyboard();
        let cancels = action == KeyAction::Cancel;
        let is_other_key = !is_by_keyboard && !cancels;
        if is_other_key {
            return;
        }
        cx.stop_propagation();
        match action {
            KeyAction::Cancel => self.cancel(),
            KeyAction::End => self.finish(),
            KeyAction::Move => {
                if is_arrow(code) {
                    self.move_by_key(code);
                }
            }
        }
    }

    /// How far the row stands from its own place while another one is held.
    fn shift_of(&self, key: &str) -> f64 {
        let sorting = self.sorting.read();
        let Some(sorting) = sorting.as_ref() else {
            return 0.0;
        };
        let active_index = self.index_of(&sorting.session.active);
        let over = sorting.over.as_ref();
        let over_index = over.and_then(|over| self.index_of(&over.id));
        let index = self.index_of(key);
        let (Some(active_index), Some(over_index), Some(index)) = (active_index, over_index, index)
        else {
            return 0.0;
        };
        let boxes = self.boxes.peek();
        let keys = self.keys.peek();
        let rects: Vec<Option<PageBox>> = keys
            .iter()
            .map(|listed| boxes.get(listed).copied())
            .collect();
        let shift = SortingStrategy::VerticalList.translate(SortingArgs {
            rects: &rects,
            active_rect: Some(sorting.session.initial_rect),
            active_index,
            over_index,
            index,
        });
        shift.map(|shift| shift.y).unwrap_or_default()
    }

    /// Whether the held row would come before or after this one, when it is over it.
    fn marker_of(&self, key: &str) -> Option<Look> {
        let over = self.over_key()?;
        let active = self.active_key()?;
        let is_over = over == key;
        let is_own = active == key;
        let is_marked = is_over && !is_own;
        if !is_marked {
            return None;
        }
        let moves_later = self.index_of(&active) < self.index_of(key);
        if moves_later {
            return Some(marker_look().right(px(-8.0)));
        }
        Some(marker_look().left(px(-8.0)))
    }
}

/// Reads the place of a row in the window.
struct RowBox {
    board: Board,
    key: String,
}

impl Mover for RowBox {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        let rect = page_box_of(bounds);
        self.board.boxes.write().insert(self.key.clone(), rect);
        gpui::Point::default()
    }
}

/// Follows the pointer over the whole window while a row is pressed.
struct PointerWatch(Board);

impl Mover for PointerWatch {
    fn placed(&self, _: Bounds<Pixels>, _: &mut Window, _: &mut App) -> gpui::Point<Pixels> {
        gpui::Point::default()
    }

    fn listens(&self) -> bool {
        true
    }

    fn listen(&self, _: Hitbox, window: &mut Window, _: &mut App) {
        let board = self.0;
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            if phase.capture() {
                board.move_pointer(page_point_of(event.position));
            }
        });
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
            if phase.capture() {
                board.finish();
            }
        });
    }
}

/// Draws the held row where the pointer, the keys or the drop put it.
struct HeldRow {
    board: Board,
    key: String,
    is_landing: bool,
}

impl HeldRow {
    /// The place in the list can still move while the row lands.
    fn aim(&self) {
        let rect = self.board.boxes.peek().get(&self.key).copied();
        if let Some(rect) = rect {
            self.board.flight.write().to = corner_of(rect);
        }
    }
}

impl Mover for HeldRow {
    fn placed(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut App,
    ) -> gpui::Point<Pixels> {
        if self.is_landing {
            self.aim();
        }
        let flight = *self.board.flight.peek();
        let is_flying = flight.progress() < 1.0;
        if is_flying {
            window.request_animation_frame();
        }
        let at = flight.place();
        let place = point(px(at.x as f32), px(at.y as f32));
        place - bounds.origin
    }
}

fn dimmed(look: Look, is_dimmed: bool) -> Look {
    if is_dimmed {
        return look.opacity(DRAGGED_OPACITY);
    }
    look
}

struct SortableRow {
    key: Key,
    board: Option<Board>,
    slide: Option<LayoutSlide>,
    item_key: String,
    label: SharedString,
    layout: SortableLayout,
    has_handle: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SortableRow);

impl SortableRow {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            board: None,
            slide: None,
            item_key: String::new(),
            label: SharedString::default(),
            layout: SortableLayout::List,
            has_handle: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    fn board(mut self, board: Board) -> Self {
        self.board = Some(board);
        self
    }

    fn slide(mut self, slide: LayoutSlide) -> Self {
        self.slide = Some(slide);
        self
    }

    fn item_key(mut self, item_key: String) -> Self {
        self.item_key = item_key;
        self
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    fn layout(mut self, layout: SortableLayout) -> Self {
        self.layout = layout;
        self
    }

    fn has_handle(mut self, has_handle: bool) -> Self {
        self.has_handle = has_handle;
        self
    }

    fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SortableRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SortableRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = self.board.expect("a row belongs to a list");
        let slide = self.slide.expect("a row belongs to a list");
        let key = self.item_key;
        let is_dragging = board.shown_key().as_deref() == Some(key.as_str());
        let is_held = board.active_key().as_deref() == Some(key.as_str());
        let is_grid = self.layout == SortableLayout::Grid;
        let marker = is_grid.then(|| board.marker_of(&key)).flatten();
        let marker = marker.map(|look| div().look(look));
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        let mut item = item_look();
        if !is_grid {
            let shift = board.shift_of(&key);
            item = item.translate_y(px(shift as f32));
            let stays_still = *board.has_reordered.peek() || *board.reduces_motion.peek();
            if !stays_still {
                item = item.transition(Moves::MOVE, SORT_MS, Curve::OutStrong);
            }
        }
        let pressed_key = key.clone();
        let typed_key = key.clone();
        let grip = div()
            .id("grip")
            .role(Role::Button)
            .aria_description(INSTRUCTIONS)
            .when(is_held, |grip| grip.aria_toggled(Toggled::True))
            .track_focus(&focus)
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, _| {
                    let is_for_child = window.default_prevented();
                    if is_for_child {
                        return;
                    }
                    let at = page_point_of(event.position);
                    let key = pressed_key.clone();
                    board.press.set(Some(Press { key, at }));
                },
            )
            .on_key_down(move |event, _, cx| board.on_key_down(&typed_key, event, cx));
        let measure = RowBox {
            board,
            key: key.clone(),
        };
        let row = div().id("row").role(Role::ListItem);
        if self.has_handle {
            let look = cn([item, with_handle_look(), self.look]);
            let grip = grip
                .aria_label(format!("Move {}", self.label))
                .look(handle_look())
                .child(GripVerticalIcon::new().look(Look::new().size_4()));
            let content = div().min_w_0().flex_1().children(self.children);
            return row
                .look(dimmed(look, is_dragging))
                .child(grip)
                .child(content)
                .children(marker)
                .carried(slide.item(&key))
                .carried(measure);
        }
        let look = cn([item, grab_look(), self.look]);
        let card = grip
            .aria_label(self.label)
            .look(dimmed(look, is_dragging))
            .children(self.children);
        row.relative()
            .min_w_0()
            .child(card)
            .children(marker)
            .carried(slide.item(&key))
            .carried(measure)
    }
}

pub struct Sortable<T: Clone + PartialEq + 'static> {
    key: Key,
    items: Vec<T>,
    on_reorder: Option<Callback<Vec<T>>>,
    get_key: Option<Callback<T, String>>,
    get_label: Option<Callback<T, String>>,
    render_item: Option<Callback<T, AnyElement>>,
    layout: SortableLayout,
    has_handle: bool,
    aria_label: SharedString,
    look: Look,
    item_look: Look,
}

component!([T: Clone + PartialEq + 'static] Sortable<T>);
ndekoui_gpui::default_new!([T: Clone + PartialEq + 'static] Sortable<T>);

impl<T: Clone + PartialEq + 'static> Sortable<T> {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            on_reorder: None,
            get_key: None,
            get_label: None,
            render_item: None,
            layout: SortableLayout::default(),
            has_handle: false,
            aria_label: SharedString::default(),
            look: Look::new(),
            item_look: Look::new(),
        }
    }

    pub fn items(mut self, items: Vec<T>) -> Self {
        self.items = items;
        self
    }

    pub fn on_reorder(mut self, on_reorder: impl Fn(Vec<T>) + 'static) -> Self {
        self.on_reorder = Some(Callback::new(on_reorder));
        self
    }

    pub fn get_key(mut self, get_key: impl Fn(T) -> String + 'static) -> Self {
        self.get_key = Some(Callback::new(get_key));
        self
    }

    pub fn get_label(mut self, get_label: impl Fn(T) -> String + 'static) -> Self {
        self.get_label = Some(Callback::new(get_label));
        self
    }

    pub fn render_item(mut self, render_item: impl Fn(T) -> AnyElement + 'static) -> Self {
        self.render_item = Some(Callback::new(render_item));
        self
    }

    pub fn layout(mut self, layout: SortableLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn has_handle(mut self, has_handle: bool) -> Self {
        self.has_handle = has_handle;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = aria_label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn item_look(mut self, item_look: Look) -> Self {
        self.item_look = item_look;
        self
    }
}

fn read_text<T: 'static>(read: &Option<Callback<T, String>>, item: T) -> String {
    let text = read.as_ref().map(|read| read.call(item));
    text.unwrap_or_default()
}

fn held_row_look(width: f64) -> Look {
    Look::new().absolute().top_0().left_0().w(px(width as f32))
}

fn lifted_content(content: Option<AnyElement>, has_handle: bool) -> impl IntoElement {
    let lifted = div().look(lifted_look());
    if !has_handle {
        return lifted.children(content);
    }
    let grip = div()
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(theme().foreground)
        .child(GripVerticalIcon::new().look(Look::new().size_4()));
    let content = div().min_w_0().flex_1().children(content);
    let line = div().look(with_handle_look()).child(grip).child(content);
    lifted.child(line)
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Sortable<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = use_board(window, cx);
        let slide = use_layout_slide(window, cx);
        let reduces_motion = use_prefers_reduced_motion(cx);
        let items = self.items;
        let read_key = |item: &T| read_text(&self.get_key, item.clone());
        let keys: Vec<String> = items.iter().map(read_key).collect();
        let read_label = |item: &T| read_text(&self.get_label, item.clone());
        let labels: Vec<String> = items.iter().map(read_label).collect();
        let is_grid = self.layout == SortableLayout::Grid;
        let is_still = reduces_motion || !is_grid;
        slide.follow(&keys.join(" "), &SETTLE, is_still);
        board.keys.set(keys.clone());
        board.labels.set(labels.clone());
        board.reduces_motion.set(reduces_motion);
        board.boxes.write().retain(|key, _| keys.contains(key));
        let on_reorder = self.on_reorder;
        let current = items.clone();
        let on_move = Callback::new(move |(from, to): (usize, usize)| {
            let next = array_move(&current, from, to);
            if let Some(on_reorder) = &on_reorder {
                on_reorder.call(next);
            }
        });
        board.on_move.set(Some(on_move));
        let render_item = self.render_item;
        let draw = move |item: T| render_item.as_ref().map(|render| render.call(item));
        let shown_key = board.shown_key();
        let shown = shown_key.and_then(|key| {
            let index = position_of(&keys, &key)?;
            let rect = board.boxes.peek().get(&key).copied()?;
            Some((key, index, rect.width))
        });
        let has_handle = self.has_handle;
        let held_row = shown.map(|(key, index, width)| {
            let content = draw(items[index].clone());
            let is_landing = board.active_key().is_none();
            let row = div()
                .look(held_row_look(width))
                .child(lifted_content(content, has_handle))
                .carried(HeldRow {
                    board,
                    key,
                    is_landing,
                });
            deferred(row).with_priority(1)
        });
        let layout = self.layout;
        let item_look = self.item_look;
        let listed = items.into_iter().zip(keys).zip(labels);
        let rows: Vec<SortableRow> = listed
            .map(|((item, item_key), label)| {
                SortableRow::new()
                    .key(SharedString::from(item_key.clone()))
                    .board(board)
                    .slide(slide)
                    .item_key(item_key)
                    .label(label)
                    .layout(layout)
                    .has_handle(has_handle)
                    .look(item_look.clone())
                    .children(draw(item))
            })
            .collect();
        let list = div()
            .id("list")
            .role(Role::List)
            .aria_label(self.aria_label)
            .look(cn([layout.look(), self.look]))
            .children(rows);
        div()
            .child(list)
            .children(held_row)
            .carried(PointerWatch(board))
    }
}
