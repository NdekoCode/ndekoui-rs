use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

use leptos::prelude::{document, request_animation_frame, window};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Reflect};
use leptos::web_sys::{
    HtmlCanvasElement, HtmlElement, MutationObserver, MutationObserverInit, ResizeObserver,
};
use ndekoui_leptos::time::now_ms;

use super::data::{GRAPH_LINKS, GRAPH_NODES, GraphLink, NodeKind};
use super::graph_layouts::{Arrangement, Guide, LAYOUT_IDS, LayoutId, StageBox, arrangement_of};

const GLIDE_MS: f64 = 900.0;

const ACCOUNT_STAGGER_MS: f64 = 18.0;

/// Contacts follow their accounts a little later, so a layout change reads as a hand pulling the
/// graph along.
const CONTACT_LAG_MS: f64 = 90.0;

const CONTACT_STAGGER_MS: f64 = 14.0;

const GUIDE_FADE_MS: f64 = 450.0;

const MAX_PIXEL_RATIO: f64 = 2.0;

const GUIDE_REST: f64 = 0.01;

const LINK_ALPHA: f64 = 0.22;

const GUIDE_ALPHA: f64 = 0.1;

const PREVIEW_ALPHA: f64 = 0.5;

const SELECTED_ALPHA: f64 = 0.9;

const LINK_WIDTH: f64 = 1.1;

const PREVIEW_WIDTH: f64 = 1.5;

const SELECTED_WIDTH: f64 = 1.8;

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Calls `function` on `object` with numbers.
fn call_with(function: &Function, object: &JsValue, values: &[f64]) {
    let arguments = Array::new();
    for value in values {
        let argument = JsValue::from_f64(*value);
        arguments.push(&argument);
    }
    let _ = function.apply(object, &arguments);
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// The canvas's 2D context, reached through its methods by name, as the crates bind no canvas
/// drawing.
struct Pen {
    context: JsValue,
    set_transform: Function,
    clear_rect: Function,
    begin_path: Function,
    move_to: Function,
    line_to: Function,
    ellipse: Function,
    stroke: Function,
}

impl Pen {
    fn of(canvas: &HtmlCanvasElement) -> Option<Self> {
        let context = canvas.get_context("2d").ok().flatten()?;
        let context = JsValue::from(context);
        Some(Self {
            set_transform: method_of(&context, "setTransform")?,
            clear_rect: method_of(&context, "clearRect")?,
            begin_path: method_of(&context, "beginPath")?,
            move_to: method_of(&context, "moveTo")?,
            line_to: method_of(&context, "lineTo")?,
            ellipse: method_of(&context, "ellipse")?,
            stroke: method_of(&context, "stroke")?,
            context,
        })
    }

    fn scale(&self, ratio: f64) {
        let values = [ratio, 0.0, 0.0, ratio, 0.0, 0.0];
        call_with(&self.set_transform, &self.context, &values);
    }

    fn clear(&self, stage: StageBox) {
        let values = [0.0, 0.0, stage.width, stage.height];
        call_with(&self.clear_rect, &self.context, &values);
    }

    fn begin_path(&self) {
        call_with(&self.begin_path, &self.context, &[]);
    }

    fn move_to(&self, x: f64, y: f64) {
        call_with(&self.move_to, &self.context, &[x, y]);
    }

    fn line_to(&self, x: f64, y: f64) {
        call_with(&self.line_to, &self.context, &[x, y]);
    }

    fn ellipse(&self, x: f64, y: f64, rx: f64, ry: f64) {
        let full_turn = PI * 2.0;
        let values = [x, y, rx, ry, 0.0, 0.0, full_turn];
        call_with(&self.ellipse, &self.context, &values);
    }

    fn stroke(&self) {
        call_with(&self.stroke, &self.context, &[]);
    }

    fn set_number(&self, name: &str, value: f64) {
        let value = JsValue::from_f64(value);
        set_property(&self.context, name, &value);
    }

    fn set_text(&self, name: &str, value: &str) {
        let value = JsValue::from_str(value);
        set_property(&self.context, name, &value);
    }
}

struct MovingNode {
    id: &'static str,
    element: HtmlElement,
    half_width: f64,
    half_height: f64,
    x: f64,
    y: f64,
    from_x: f64,
    from_y: f64,
    to_x: f64,
    to_y: f64,
    delay: f64,
}

/// How strongly the guides of each layout show, in the order of `LAYOUT_IDS`.
type GuideLevels = [f64; 5];

struct EngineState {
    canvas: HtmlCanvasElement,
    pen: Pen,
    nodes: Vec<MovingNode>,
    stage: StageBox,
    layout: LayoutId,
    arrangements: HashMap<LayoutId, Arrangement>,
    guide_level: GuideLevels,
    guide_goal: GuideLevels,
    selected_id: Option<&'static str>,
    preview_id: Option<&'static str>,
    ink: String,
    accent: String,
    is_live: bool,
    is_revealed: bool,
    /// True while frames are asked for, React's `frame !== 0`.
    is_running: bool,
    /// Counts the frame loops started, so a cancelled loop stops at its next frame.
    generation: u64,
    started_at: f64,
    last_tick: f64,
}

type SharedState = Rc<RefCell<EngineState>>;

fn clamp01(value: f64) -> f64 {
    let at_least_zero = value.max(0.0);
    at_least_zero.min(1.0)
}

fn ease_in_out(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress * progress * progress;
    }
    let mirrored = -2.0 * progress + 2.0;
    let cubed = mirrored * mirrored * mirrored;
    1.0 - cubed / 2.0
}

fn levels_of(layout: LayoutId) -> GuideLevels {
    let mut levels = [0.0; 5];
    for (slot, id) in LAYOUT_IDS.iter().enumerate() {
        if *id == layout {
            levels[slot] = 1.0;
        }
    }
    levels
}

fn delay_of(kind: NodeKind, index: usize) -> f64 {
    let position = index as f64;
    if kind == NodeKind::Account {
        return position * ACCOUNT_STAGGER_MS;
    }
    CONTACT_LAG_MS + position * CONTACT_STAGGER_MS
}

fn element_of(plane: &HtmlElement, id: &str) -> Option<HtmlElement> {
    let selector = format!("[data-node=\"{id}\"]");
    let found = plane.query_selector(&selector).ok().flatten()?;
    found.dyn_into::<HtmlElement>().ok()
}

fn nodes_of(plane: &HtmlElement) -> Vec<MovingNode> {
    let mut nodes = Vec::new();
    let mut account_count = 0;
    let mut contact_count = 0;
    for seed in GRAPH_NODES.iter() {
        let Some(element) = element_of(plane, seed.id) else {
            continue;
        };
        let is_account = seed.kind == NodeKind::Account;
        let index = kind_index_of(is_account, account_count, contact_count);
        if is_account {
            account_count += 1;
        } else {
            contact_count += 1;
        }
        nodes.push(MovingNode {
            id: seed.id,
            element,
            half_width: 0.0,
            half_height: 0.0,
            x: 0.0,
            y: 0.0,
            from_x: 0.0,
            from_y: 0.0,
            to_x: 0.0,
            to_y: 0.0,
            delay: delay_of(seed.kind, index),
        });
    }
    nodes
}

/// The count of nodes of the same kind before this one.
fn kind_index_of(is_account: bool, account_count: usize, contact_count: usize) -> usize {
    if is_account {
        return account_count;
    }
    contact_count
}

fn accent_or_ink(accent: &str, ink: &str) -> String {
    if accent.is_empty() {
        return ink.to_string();
    }
    accent.to_string()
}

fn read_colors(state: &mut EngineState) {
    let computed = window().get_computed_style(&state.canvas);
    let Ok(Some(style)) = computed else {
        return;
    };
    let primary = style.get_property_value("--primary").unwrap_or_default();
    let accent = primary.trim();
    let ink = style.get_property_value("color").unwrap_or_default();
    state.accent = accent_or_ink(accent, &ink);
    state.ink = ink;
}

fn place(node: &MovingNode) {
    let x = node.x - node.half_width;
    let y = node.y - node.half_height;
    let transform = format!("translate({x:.1}px, {y:.1}px)");
    let style = node.element.style();
    let _ = style.set_property("transform", &transform);
}

fn stroke_guide(pen: &Pen, guide: &Guide) {
    pen.begin_path();
    match *guide {
        Guide::Ellipse { x, y, rx, ry } => pen.ellipse(x, y, rx, ry),
        Guide::Line { x1, y1, x2, y2 } => {
            pen.move_to(x1, y1);
            pen.line_to(x2, y2);
        }
    }
    pen.stroke();
}

fn draw_guides(state: &EngineState) {
    let pen = &state.pen;
    pen.set_text("strokeStyle", &state.ink);
    pen.set_number("lineWidth", 1.0);
    for (slot, id) in LAYOUT_IDS.iter().enumerate() {
        let level = state.guide_level[slot];
        if level < GUIDE_REST {
            continue;
        }
        pen.set_number("globalAlpha", level * GUIDE_ALPHA);
        let Some(arrangement) = state.arrangements.get(id) else {
            continue;
        };
        for guide in &arrangement.guides {
            stroke_guide(pen, guide);
        }
    }
}

fn is_link_of(link: &GraphLink, id: Option<&str>) -> bool {
    let Some(id) = id else {
        return false;
    };
    let is_account = link.account_id == id;
    let is_contact = link.contact_id == id;
    is_account || is_contact
}

fn node_by_id<'a>(state: &'a EngineState, id: &str) -> Option<&'a MovingNode> {
    state.nodes.iter().find(|node| node.id == id)
}

fn stroke_links(state: &EngineState, links: &[&GraphLink], color: &str, alpha: f64, width: f64) {
    let pen = &state.pen;
    pen.set_text("strokeStyle", color);
    pen.set_number("globalAlpha", alpha);
    pen.set_number("lineWidth", width);
    pen.begin_path();
    for link in links {
        let account = node_by_id(state, link.account_id);
        let contact = node_by_id(state, link.contact_id);
        let (Some(account), Some(contact)) = (account, contact) else {
            continue;
        };
        pen.move_to(account.x, account.y);
        pen.line_to(contact.x, contact.y);
    }
    pen.stroke();
}

fn draw(state: &EngineState) {
    let pen = &state.pen;
    pen.set_number("globalAlpha", 1.0);
    pen.set_text("lineCap", "round");
    pen.clear(state.stage);
    draw_guides(state);
    let selected: Vec<&GraphLink> = GRAPH_LINKS
        .iter()
        .filter(|link| is_link_of(link, state.selected_id))
        .collect();
    let previewed: Vec<&GraphLink> = GRAPH_LINKS
        .iter()
        .filter(|link| is_link_of(link, state.preview_id))
        .collect();
    let quiet: Vec<&GraphLink> = GRAPH_LINKS
        .iter()
        .filter(|link| !selected.contains(link))
        .collect();
    stroke_links(state, &quiet, &state.ink, LINK_ALPHA, LINK_WIDTH);
    stroke_links(
        state,
        &previewed,
        &state.accent,
        PREVIEW_ALPHA,
        PREVIEW_WIDTH,
    );
    stroke_links(
        state,
        &selected,
        &state.accent,
        SELECTED_ALPHA,
        SELECTED_WIDTH,
    );
    pen.set_number("globalAlpha", 1.0);
}

fn reveal(state: &mut EngineState) {
    if state.is_revealed {
        return;
    }
    state.is_revealed = true;
    for node in &state.nodes {
        let style = node.element.style();
        let _ = style.set_property("visibility", "visible");
    }
}

fn settle(state: &mut EngineState) {
    let arrangement = state.arrangements.get(&state.layout);
    for node in state.nodes.iter_mut() {
        let spot = arrangement.and_then(|arrangement| arrangement.places.get(node.id));
        if let Some(spot) = spot {
            node.x = spot.x;
            node.y = spot.y;
        }
        node.from_x = node.x;
        node.from_y = node.y;
        node.to_x = node.x;
        node.to_y = node.y;
        place(node);
    }
    state.guide_level = state.guide_goal;
    draw(state);
    reveal(state);
}

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

fn measure(state: &mut EngineState) {
    let rect = state.canvas.get_bounding_client_rect();
    let has_width = rect.width() > 0.0;
    let has_height = rect.height() > 0.0;
    let has_room = has_width && has_height;
    if !has_room {
        return;
    }
    let screen_ratio = window().device_pixel_ratio();
    let device_pixel_ratio = known_ratio_of(screen_ratio);
    let pixel_ratio = device_pixel_ratio.min(MAX_PIXEL_RATIO);
    state.stage = StageBox {
        width: rect.width(),
        height: rect.height(),
    };
    let pixel_width = rect.width() * pixel_ratio;
    let pixel_height = rect.height() * pixel_ratio;
    state.canvas.set_width(pixel_width.round() as u32);
    state.canvas.set_height(pixel_height.round() as u32);
    state.pen.scale(pixel_ratio);
    for id in LAYOUT_IDS {
        let arrangement = arrangement_of(id, state.stage);
        state.arrangements.insert(id, arrangement);
    }
    for node in state.nodes.iter_mut() {
        let width = f64::from(node.element.offset_width());
        let height = f64::from(node.element.offset_height());
        node.half_width = width / 2.0;
        node.half_height = height / 2.0;
    }
    settle(state);
}

/// Moves every node one frame along its glide and fades the guides; true while anything moves.
fn advance(state: &mut EngineState, now: f64) -> bool {
    let elapsed = now - state.started_at;
    let gap_since_last = now - state.last_tick;
    let since_last = gap_since_last.max(0.0);
    state.last_tick = now;
    let mut is_moving = false;
    for node in state.nodes.iter_mut() {
        let raw = (elapsed - node.delay) / GLIDE_MS;
        let progress = clamp01(raw);
        let eased = ease_in_out(progress);
        node.x = node.from_x + (node.to_x - node.from_x) * eased;
        node.y = node.from_y + (node.to_y - node.from_y) * eased;
        place(node);
        if progress < 1.0 {
            is_moving = true;
        }
    }
    let fade_step = since_last / GUIDE_FADE_MS;
    let mut is_fading = false;
    for slot in 0..LAYOUT_IDS.len() {
        let goal = state.guide_goal[slot];
        let level = state.guide_level[slot];
        let gap = goal - level;
        let distance = gap.abs();
        let size = distance.min(fade_step);
        let direction = sign_of(gap);
        let next = level + direction * size;
        let left = goal - next;
        let remaining = left.abs();
        let is_arrived = remaining <= GUIDE_REST;
        if is_arrived {
            state.guide_level[slot] = goal;
            continue;
        }
        state.guide_level[slot] = next;
        is_fading = true;
    }
    draw(state);
    is_moving || is_fading
}

/// `Math.sign`: zero stays zero.
fn sign_of(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value.signum()
}

fn ask_frame(shared: SharedState, generation: u64) {
    request_animation_frame(move || tick(shared, generation));
}

fn tick(shared: SharedState, generation: u64) {
    let wants_more = {
        let mut state = shared.borrow_mut();
        let is_current = state.generation == generation;
        let is_current_run = is_current && state.is_running;
        if !is_current_run {
            return;
        }
        let now = now_ms();
        let wants_more = advance(&mut state, now);
        state.is_running = wants_more;
        wants_more
    };
    if wants_more {
        ask_frame(shared, generation);
    }
}

fn stop(state: &mut EngineState) {
    state.generation += 1;
    state.is_running = false;
}

fn wake(shared: &SharedState) {
    let generation = {
        let mut state = shared.borrow_mut();
        let is_asleep = !state.is_running;
        let can_wake = state.is_live && is_asleep;
        if !can_wake {
            return;
        }
        state.last_tick = now_ms();
        state.generation += 1;
        state.is_running = true;
        state.generation
    };
    ask_frame(shared.clone(), generation);
}

/// Watches the size of the canvas until it is dropped.
struct SizeWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
}

impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn watch_size(canvas: &HtmlCanvasElement, shared: SharedState) -> Option<SizeWatch> {
    let on_resize = Closure::<dyn FnMut(Array)>::new(move |_: Array| {
        let mut state = shared.borrow_mut();
        measure(&mut state);
    });
    let callback = on_resize.as_ref().unchecked_ref();
    let observer = ResizeObserver::new(callback).ok()?;
    observer.observe(canvas);
    Some(SizeWatch {
        observer,
        _on_resize: on_resize,
    })
}

/// Watches the theme of the page until it is dropped: the canvas holds the colours it was drawn
/// with.
struct ThemeWatch {
    observer: MutationObserver,
    _on_change: Closure<dyn FnMut()>,
}

impl Drop for ThemeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn watch_theme(shared: SharedState) -> Option<ThemeWatch> {
    let on_change = Closure::<dyn FnMut()>::new(move || {
        let mut state = shared.borrow_mut();
        read_colors(&mut state);
        draw(&state);
    });
    let callback = on_change.as_ref().unchecked_ref();
    let observer = MutationObserver::new(callback).ok()?;
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    let class = JsValue::from_str("class");
    let theme = JsValue::from_str("data-theme");
    let filter = Array::of2(&class, &theme);
    options.set_attribute_filter(&filter);
    let root = document().document_element()?;
    observer.observe_with_options(&root, &options).ok()?;
    Some(ThemeWatch {
        observer,
        _on_change: on_change,
    })
}

/// The links and the guides of the graph are drawn on one canvas, and every node is a real
/// button the engine moves with a transform. Frames are asked for only while a layout change is
/// gliding: at rest nothing runs, and a change while the graph is off screen or under reduced
/// motion lands at once. Dropping it stops everything.
pub struct GraphEngine {
    shared: SharedState,
    _size: Option<SizeWatch>,
    _theme: Option<ThemeWatch>,
}

impl GraphEngine {
    pub fn set_layout(&self, layout: LayoutId, should_glide: bool) {
        {
            let mut state = self.shared.borrow_mut();
            state.layout = layout;
            state.guide_goal = levels_of(layout);
            let wants_glide = should_glide && state.is_live;
            let has_arrangement = state.arrangements.contains_key(&layout);
            let can_glide = wants_glide && has_arrangement;
            if !can_glide {
                stop(&mut state);
                settle(&mut state);
                return;
            }
            let arrangement = state.arrangements.get(&layout).cloned();
            let Some(arrangement) = arrangement else {
                return;
            };
            for node in state.nodes.iter_mut() {
                let spot = arrangement.places.get(node.id);
                node.from_x = node.x;
                node.from_y = node.y;
                node.to_x = spot.map_or(node.x, |spot| spot.x);
                node.to_y = spot.map_or(node.y, |spot| spot.y);
            }
            state.started_at = now_ms();
        }
        wake(&self.shared);
    }

    pub fn set_highlight(
        &self,
        selected_id: Option<&'static str>,
        preview_id: Option<&'static str>,
    ) {
        let mut state = self.shared.borrow_mut();
        state.selected_id = selected_id;
        state.preview_id = preview_id;
        if !state.is_running {
            draw(&state);
        }
    }

    pub fn set_live(&self, is_live: bool) {
        let mut state = self.shared.borrow_mut();
        state.is_live = is_live;
        if is_live {
            return;
        }
        stop(&mut state);
        settle(&mut state);
    }
}

impl Drop for GraphEngine {
    fn drop(&mut self) {
        let mut state = self.shared.borrow_mut();
        stop(&mut state);
    }
}

pub fn create_graph_engine(
    canvas: &HtmlCanvasElement,
    plane: &HtmlElement,
    layout: LayoutId,
) -> Option<GraphEngine> {
    let pen = Pen::of(canvas)?;
    let nodes = nodes_of(plane);
    let state = EngineState {
        canvas: canvas.clone(),
        pen,
        nodes,
        stage: StageBox {
            width: 0.0,
            height: 0.0,
        },
        layout,
        arrangements: HashMap::new(),
        guide_level: levels_of(layout),
        guide_goal: levels_of(layout),
        selected_id: None,
        preview_id: None,
        ink: String::from("currentcolor"),
        accent: String::from("currentcolor"),
        is_live: false,
        is_revealed: false,
        is_running: false,
        generation: 0,
        started_at: 0.0,
        last_tick: 0.0,
    };
    let shared = Rc::new(RefCell::new(state));
    {
        let mut state = shared.borrow_mut();
        read_colors(&mut state);
        measure(&mut state);
    }
    let size = watch_size(canvas, shared.clone());
    let theme = watch_theme(shared.clone());
    Some(GraphEngine {
        shared,
        _size: size,
        _theme: theme,
    })
}
