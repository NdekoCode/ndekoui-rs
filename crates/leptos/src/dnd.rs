use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, Event, EventTarget, HtmlElement, KeyboardEvent, MouseEvent, TouchEvent};

pub use ndekoui_core::dnd::*;
pub use ndekoui_core::motion::{PageBox, Point};

use crate::effect::{Timer, start_timeout};
use crate::listener::{BUBBLE, CAPTURE, Listener, Phase};

const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

const SECONDARY_BUTTON: i16 = 2;

const CLICK_GUARD_MS: u64 = 50;

const WAS_DRAGGING_MS: u64 = 50;

const FOCUSABLE: &str = "a,frame,iframe,input:not([type=hidden]):not(:disabled),select:not(:disabled),textarea:not(:disabled),button:not(:disabled),*[tabindex]";

const PASSIVE: Phase = Phase {
    capture: false,
    passive: true,
};

const PRESSED: &str = "true";

const OPACITY: &str = "opacity";

static NEXT_CONTEXT: AtomicU64 = AtomicU64::new(0);

static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub struct Announcements {
    pub on_drag_start: Callback<DragEvent, String>,
    pub on_drag_over: Callback<DragEvent, String>,
    pub on_drag_end: Callback<DragEvent, String>,
    pub on_drag_cancel: Callback<DragEvent, String>,
}

#[derive(Clone, Copy)]
struct Settings {
    sensors: Sensors,
    collision: Callback<CollisionArgs, Vec<Collision>>,
    modifier: Option<Modifier>,
    announcements: Option<Announcements>,
    on_drag_start: Option<Callback<DragEvent>>,
    on_drag_move: Option<Callback<DragEvent>>,
    on_drag_over: Option<Callback<DragEvent>>,
    on_drag_end: Option<Callback<DragEvent>>,
    on_drag_cancel: Option<Callback<DragEvent>>,
}

#[derive(Clone, Copy)]
enum Step {
    Start,
    Over,
    End,
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ending {
    Drop,
    Cancel,
}

#[derive(Clone, Debug)]
struct Press {
    id: String,
    initial: Point,
    activation: Activation,
    is_active: bool,
}

#[derive(Clone, Copy)]
struct Place {
    instance: u64,
    container: u64,
    items: Signal<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Dropping {
    id: String,
    rect: PageBox,
    translate: Point,
    target: Option<Point>,
    animation: DropAnimation,
}

#[derive(Clone, Copy)]
struct Dnd {
    number: u64,
    context_id: StoredValue<String>,
    settings: StoredValue<Settings>,
    is_mounted: RwSignal<bool>,
    active: RwSignal<Option<String>>,
    over: RwSignal<Option<Over>>,
    translate: RwSignal<Point>,
    is_keyboard: RwSignal<bool>,
    initial_rect: RwSignal<Option<PageBox>>,
    rects: RwSignal<HashMap<String, PageBox>>,
    mark_rects: StoredValue<HashMap<String, PageBox>>,
    session: StoredValue<Option<DragSession>>,
    press: StoredValue<Option<Press>>,
    places: StoredValue<HashMap<String, Place>>,
    overlay: RwSignal<Option<Signal<Option<DropAnimation>>>>,
    dropping: RwSignal<Option<Dropping>>,
    announcement: RwSignal<String>,
    sensor: StoredValue<Vec<Listener>, LocalStorage>,
    delay: StoredValue<Option<Timer>>,
    click_guard: StoredValue<Option<Listener>, LocalStorage>,
    pressed: StoredValue<Option<Element>, LocalStorage>,
}

#[derive(Clone, Copy)]
struct SortableList {
    container: u64,
    items: Signal<Vec<String>>,
    strategy: SortingStrategy,
}

#[derive(Clone)]
struct Previous {
    items: Vec<String>,
    new_index: usize,
    active: Option<String>,
}

#[component]
pub fn DndContext(
    #[prop(into)] id: String,
    sensors: Sensors,
    collision: Callback<CollisionArgs, Vec<Collision>>,
    #[prop(optional)] modifier: Option<Modifier>,
    #[prop(optional)] announcements: Option<Announcements>,
    #[prop(optional)] instructions: Option<&'static str>,
    #[prop(optional, into)] on_drag_start: Option<Callback<DragEvent>>,
    #[prop(optional, into)] on_drag_move: Option<Callback<DragEvent>>,
    #[prop(optional, into)] on_drag_over: Option<Callback<DragEvent>>,
    #[prop(optional, into)] on_drag_end: Option<Callback<DragEvent>>,
    #[prop(optional, into)] on_drag_cancel: Option<Callback<DragEvent>>,
    children: Children,
) -> impl IntoView {
    let number = NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed);
    let settings = Settings {
        sensors,
        collision,
        modifier,
        announcements,
        on_drag_start,
        on_drag_move,
        on_drag_over,
        on_drag_end,
        on_drag_cancel,
    };
    let dnd = Dnd {
        number,
        context_id: StoredValue::new(id.clone()),
        settings: StoredValue::new(settings),
        is_mounted: RwSignal::new(false),
        active: RwSignal::new(None),
        over: RwSignal::new(None),
        translate: RwSignal::new(ORIGIN),
        is_keyboard: RwSignal::new(false),
        initial_rect: RwSignal::new(None),
        rects: RwSignal::new(HashMap::new()),
        mark_rects: StoredValue::new(HashMap::new()),
        session: StoredValue::new(None),
        press: StoredValue::new(None),
        places: StoredValue::new(HashMap::new()),
        overlay: RwSignal::new(None),
        dropping: RwSignal::new(None),
        announcement: RwSignal::new(String::new()),
        sensor: StoredValue::new_local(Vec::new()),
        delay: StoredValue::new(None),
        click_guard: StoredValue::new_local(None),
        pressed: StoredValue::new_local(None),
    };
    provide_context(dnd);
    let presses = StoredValue::new_local(Vec::<Listener>::new());
    Effect::new(move |_| {
        dnd.is_mounted.set(true);
        let listeners = listen_to_presses(dnd);
        presses.set_value(listeners);
    });
    on_cleanup(move || {
        let listeners = presses.try_update_value(std::mem::take);
        let listeners = listeners.unwrap_or_default();
        let held = dnd.sensor.try_update_value(std::mem::take);
        let held = held.unwrap_or_default();
        let is_idle = listeners.is_empty() && held.is_empty();
        if is_idle {
            return;
        }
        queue_microtask(move || {
            drop(listeners);
            drop(held);
        });
    });
    let described_by = id;
    let instructions = instructions.unwrap_or(DEFAULT_INSTRUCTIONS);
    let live_region_id = live_region_id_of(number);
    let announcement = move || dnd.announcement.get();
    let accessibility = move || {
        let is_mounted = dnd.is_mounted.get();
        if !is_mounted {
            return None;
        }
        let markup = view! {
            <div id=described_by.clone() style=HIDDEN_TEXT_STYLE>
                {instructions}
            </div>
            <div
                id=live_region_id.clone()
                style=LIVE_REGION_STYLE
                role="status"
                aria-live="assertive"
                aria-atomic="true"
            >
                {announcement}
            </div>
        };
        Some(markup)
    };
    view! {
        {children()}
        {accessibility}
    }
}

#[component]
pub fn SortableContext(
    #[prop(into)] items: Signal<Vec<String>>,
    strategy: SortingStrategy,
    children: Children,
) -> impl IntoView {
    let container = NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed);
    let list = SortableList {
        container,
        items,
        strategy,
    };
    provide_context(list);
    children()
}

#[component]
pub fn DragOverlay<CF, V>(
    #[prop(into)] drop_animation: Signal<Option<DropAnimation>>,
    children: CF,
) -> impl IntoView
where
    CF: Fn(String) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let dnd = expect_context::<Dnd>();
    dnd.overlay.set(Some(drop_animation));
    on_cleanup(move || dnd.overlay.set(None));
    let shown = Memo::new(move |_| shown_id_of(dnd));
    let style = move || overlay_style_of(dnd);
    move || {
        let id = shown.get()?;
        let content = children(id);
        let overlay = view! { <div style=style>{content}</div> };
        Some(overlay)
    }
}

#[derive(Clone, Copy)]
struct Part {
    dnd: Dnd,
    instance: u64,
    id: StoredValue<String>,
    mark: StoredValue<String>,
}

impl Part {
    fn new(dnd: Dnd, id: &str, kind: MarkKind) -> Self {
        let instance = NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed);
        let mark = Mark {
            context: dnd.number,
            instance,
            kind,
            id: id.to_string(),
        };
        let value = mark.value();
        Self {
            dnd,
            instance,
            id: StoredValue::new(id.to_string()),
            mark: StoredValue::new(value),
        }
    }

    fn mark(self) -> Option<String> {
        let is_mounted = self.dnd.is_mounted.get();
        if !is_mounted {
            return None;
        }
        let mark = self.mark.get_value();
        Some(mark)
    }

    fn handle_mark(self) -> Option<String> {
        let is_mounted = self.dnd.is_mounted.get();
        if !is_mounted {
            return None;
        }
        let id = self.id.get_value();
        let mark = handle_mark(self.dnd.number, &id);
        Some(mark)
    }

    fn is_dragging(self) -> bool {
        let active = self.dnd.active.get();
        let id = self.id.get_value();
        active == Some(id)
    }

    fn is_over(self) -> bool {
        let over_id = self
            .dnd
            .over
            .with(|over| over.as_ref().map(|over| over.id.clone()));
        let id = self.id.get_value();
        over_id == Some(id)
    }

    fn aria_pressed(self) -> Option<&'static str> {
        let is_dragging = self.is_dragging();
        if is_dragging {
            return Some(PRESSED);
        }
        None
    }

    fn described_by(self) -> String {
        self.dnd.context_id.get_value()
    }
}

#[derive(Clone, Copy)]
pub struct Draggable {
    part: Part,
}

impl Draggable {
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    pub fn handle_mark(&self) -> Option<String> {
        self.part.handle_mark()
    }

    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    pub fn aria_pressed(&self) -> Option<&'static str> {
        self.part.aria_pressed()
    }

    pub fn described_by(&self) -> String {
        self.part.described_by()
    }
}

#[derive(Clone, Copy)]
pub struct DroppableHandle {
    part: Part,
}

impl DroppableHandle {
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }
}

#[derive(Clone, Copy)]
pub struct Sortable {
    part: Part,
    look: Memo<SortableLook>,
    derived: RwSignal<Option<Point>>,
}

impl Sortable {
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    pub fn handle_mark(&self) -> Option<String> {
        self.part.handle_mark()
    }

    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }

    pub fn transform(&self) -> Option<String> {
        let derived = self.derived.get();
        let sorted = self.look.with(|look| look.transform);
        let translate = derived.or(sorted)?;
        let css = css_translate(translate);
        Some(css)
    }

    pub fn transition(&self) -> Option<String> {
        let is_derived = self.derived.with(Option::is_some);
        if is_derived {
            return Some(DISABLED_TRANSITION.to_string());
        }
        self.look.with(|look| look.transition.clone())
    }

    pub fn aria_pressed(&self) -> Option<&'static str> {
        self.part.aria_pressed()
    }

    pub fn described_by(&self) -> String {
        self.part.described_by()
    }
}

pub fn use_draggable(id: String) -> Draggable {
    let dnd = expect_context::<Dnd>();
    let part = Part::new(dnd, &id, MarkKind::Drag);
    Draggable { part }
}

pub fn use_droppable(id: String) -> DroppableHandle {
    let dnd = expect_context::<Dnd>();
    let part = Part::new(dnd, &id, MarkKind::Drop);
    DroppableHandle { part }
}

pub fn use_sortable(id: String, transition: impl Into<Signal<Option<SortTransition>>>) -> Sortable {
    let dnd = expect_context::<Dnd>();
    let list = expect_context::<SortableList>();
    let transition = transition.into();
    let part = Part::new(dnd, &id, MarkKind::Sort);
    register_place(dnd, list, &id, part.instance);
    let index = list.items.with_untracked(|items| position_in(items, &id));
    let previous = StoredValue::new(Previous {
        items: list.items.get_untracked(),
        new_index: index.unwrap_or(0),
        active: dnd.active.get_untracked(),
    });
    let look = Memo::new(move |_| look_of(dnd, list, part, previous, transition));
    let derived = RwSignal::new(None);
    follow_layout(dnd, list, part, previous, look, derived);
    follow_active(dnd, previous);
    Sortable {
        part,
        look,
        derived,
    }
}

fn position_in(items: &[String], id: &str) -> Option<usize> {
    items.iter().position(|item| item == id)
}

fn register_place(dnd: Dnd, list: SortableList, id: &str, instance: u64) {
    let place = Place {
        instance,
        container: list.container,
        items: list.items,
    };
    let key = id.to_string();
    dnd.places.update_value(|places| {
        places.insert(key, place);
    });
    let id = id.to_string();
    on_cleanup(move || {
        let _ = dnd
            .places
            .try_update_value(|places| forget_place(places, &id, instance));
    });
}

fn forget_place(places: &mut HashMap<String, Place>, id: &str, instance: u64) {
    let is_own = places
        .get(id)
        .is_some_and(|place| place.instance == instance);
    if is_own {
        places.remove(id);
    }
}

fn sorted_rects(items: &[String], rects: &HashMap<String, PageBox>) -> Vec<Option<PageBox>> {
    let mut sorted = Vec::with_capacity(items.len());
    for item in items {
        let rect = rects.get(item).copied();
        sorted.push(rect);
    }
    sorted
}

fn look_of(
    dnd: Dnd,
    list: SortableList,
    part: Part,
    previous: StoredValue<Previous>,
    transition: Signal<Option<SortTransition>>,
) -> SortableLook {
    let items = list.items.get();
    let active = dnd.active.get();
    let over = dnd
        .over
        .with(|over| over.as_ref().map(|over| over.id.clone()));
    let rects = dnd.rects.with(|rects| sorted_rects(&items, rects));
    let active_rect = dnd.initial_rect.get();
    let uses_overlay = dnd.overlay.with(Option::is_some);
    let is_keyboard = dnd.is_keyboard.get();
    let translate = dnd.translate.get();
    let transition = transition.get();
    let id = part.id.get_value();
    previous.with_value(|previous| {
        let args = SortableArgs {
            id: &id,
            items: &items,
            previous_items: &previous.items,
            previous_new_index: previous.new_index,
            was_dragging: previous.active.is_some(),
            active: active.as_deref(),
            over: over.as_deref(),
            rects: &rects,
            active_rect,
            strategy: list.strategy,
            uses_overlay,
            is_keyboard,
            translate,
            transition,
        };
        sortable_look(&args)
    })
}

fn follow_layout(
    dnd: Dnd,
    list: SortableList,
    part: Part,
    previous: StoredValue<Previous>,
    look: Memo<SortableLook>,
    derived: RwSignal<Option<Point>>,
) {
    Effect::new(move |last_index: Option<Option<usize>>| {
        let look = look.get();
        let items = list.items.get();
        let id = part.id.get_value();
        let index = position_in(&items, &id);
        let is_sorting = dnd.active.with(Option::is_some);
        let has_moved = last_index.is_some_and(|last| last != index);
        let glides = has_moved && look.animates_layout;
        if glides {
            derive_transform(dnd, part, derived);
        }
        previous
            .update_value(|previous| keep_previous(previous, items, look.new_index, is_sorting));
        index
    });
}

fn keep_previous(previous: &mut Previous, items: Vec<String>, new_index: usize, is_sorting: bool) {
    let has_new_place = is_sorting && previous.new_index != new_index;
    if has_new_place {
        previous.new_index = new_index;
    }
    if previous.items != items {
        previous.items = items;
    }
}

fn derive_transform(dnd: Dnd, part: Part, derived: RwSignal<Option<Point>>) {
    let mark = part.mark.get_value();
    let before = dnd.mark_rects.with_value(|rects| rects.get(&mark).copied());
    let Some(before) = before else {
        return;
    };
    let Some(node) = node_of_mark(&mark) else {
        return;
    };
    let now = untransformed_box(&node);
    let Some(delta) = derived_translate(before, now) else {
        return;
    };
    derived.set(Some(delta));
    request_animation_frame(move || {
        request_animation_frame(move || derived.set(None));
    });
}

fn follow_active(dnd: Dnd, previous: StoredValue<Previous>) {
    Effect::new(move |_| {
        let active = dnd.active.get();
        let known = previous.with_value(|previous| previous.active.clone());
        if active == known {
            return;
        }
        let is_new_drag = active.is_some() && known.is_none();
        if is_new_drag {
            previous.update_value(|previous| previous.active = active);
            return;
        }
        let keep = move || previous.update_value(|previous| previous.active = active);
        let timer = start_timeout(keep, WAS_DRAGGING_MS);
        on_cleanup(move || timer.clear());
    });
}

fn shown_id_of(dnd: Dnd) -> Option<String> {
    let active = dnd.active.get();
    if active.is_some() {
        return active;
    }
    dnd.dropping
        .with(|dropping| dropping.as_ref().map(|dropping| dropping.id.clone()))
}

fn overlay_style_of(dnd: Dnd) -> Option<String> {
    let is_active = dnd.active.with(Option::is_some);
    if !is_active {
        return dnd
            .dropping
            .with(|dropping| dropping.as_ref().map(dropping_style));
    }
    let rect = dnd.initial_rect.get()?;
    let translate = dnd.translate.get();
    let is_keyboard = dnd.is_keyboard.get();
    let style = overlay_style(rect, translate, is_keyboard);
    Some(style)
}

fn dropping_style(dropping: &Dropping) -> String {
    let Some(target) = dropping.target else {
        return overlay_style(dropping.rect, dropping.translate, false);
    };
    settling_overlay_style(dropping.rect, target, dropping.animation)
}

fn marked_elements(number: u64) -> Vec<(Mark, Element)> {
    let selector = format!("[{MARK_ATTRIBUTE}^=\"{number}:\"]");
    let found = document().query_selector_all(&selector);
    let Ok(found) = found else {
        return Vec::new();
    };
    let mut marked = Vec::new();
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        let value = element.get_attribute(MARK_ATTRIBUTE);
        let mark = value.as_deref().and_then(Mark::parse);
        let Some(mark) = mark else {
            continue;
        };
        marked.push((mark, element));
    }
    marked
}

fn drag_node(number: u64, id: &str) -> Option<Element> {
    let mut found = None;
    for (mark, element) in marked_elements(number) {
        let is_draggable = mark.kind.drags();
        let is_same = mark.id == id;
        let is_node = is_draggable && is_same;
        if is_node {
            found = Some(element);
        }
    }
    found
}

fn node_of_mark(mark: &str) -> Option<Element> {
    let selector = format!("[{MARK_ATTRIBUTE}=\"{mark}\"]");
    let found = document().query_selector(&selector);
    found.ok().flatten()
}

fn translation_of(element: &Element) -> Point {
    let style = window().get_computed_style(element);
    let Ok(Some(style)) = style else {
        return ORIGIN;
    };
    let transform = style.get_property_value("transform");
    let Ok(transform) = transform else {
        return ORIGIN;
    };
    parse_translation(&transform).unwrap_or(ORIGIN)
}

fn untransformed_box(element: &Element) -> PageBox {
    let rect = element.get_bounding_client_rect();
    let shift = translation_of(element);
    PageBox {
        left: rect.left() - shift.x,
        top: rect.top() - shift.y,
        width: rect.width(),
        height: rect.height(),
    }
}

fn place_sortables(droppables: &mut [Droppable], places: &HashMap<String, Place>) {
    for droppable in droppables.iter_mut() {
        let Some(place) = places.get(&droppable.id) else {
            continue;
        };
        let index = place
            .items
            .with_untracked(|items| position_in(items, &droppable.id));
        let Some(index) = index else {
            continue;
        };
        let container = place.container.to_string();
        droppable.sortable = Some(SortablePlace { container, index });
    }
}

fn rects_by_id(droppables: &[Droppable]) -> HashMap<String, PageBox> {
    let mut rects = HashMap::new();
    for droppable in droppables {
        rects.insert(droppable.id.clone(), droppable.rect);
    }
    rects
}

fn measure(dnd: Dnd) -> Vec<Droppable> {
    let mut boxes = Vec::new();
    let mut mark_rects = HashMap::new();
    for (mark, element) in marked_elements(dnd.number) {
        let rect = untransformed_box(&element);
        mark_rects.insert(mark.value(), rect);
        boxes.push((mark, rect));
    }
    dnd.mark_rects.set_value(mark_rects);
    let mut droppables = droppables_of(boxes);
    dnd.places
        .with_value(|places| place_sortables(&mut droppables, places));
    let rects = rects_by_id(&droppables);
    let is_same = dnd.rects.with_untracked(|known| *known == rects);
    if !is_same {
        dnd.rects.set(rects);
    }
    droppables
}

fn callback_of(settings: Settings, step: Step) -> Option<Callback<DragEvent>> {
    match step {
        Step::Start => settings.on_drag_start,
        Step::Over => settings.on_drag_over,
        Step::End => settings.on_drag_end,
        Step::Cancel => settings.on_drag_cancel,
    }
}

fn default_announcement(step: Step, event: &DragEvent) -> String {
    match step {
        Step::Start => default_start_announcement(event),
        Step::Over => default_over_announcement(event),
        Step::End => default_end_announcement(event),
        Step::Cancel => default_cancel_announcement(event),
    }
}

fn announcement_of(announcements: Option<Announcements>, step: Step, event: &DragEvent) -> String {
    let Some(announcements) = announcements else {
        return default_announcement(step, event);
    };
    let say = match step {
        Step::Start => announcements.on_drag_start,
        Step::Over => announcements.on_drag_over,
        Step::End => announcements.on_drag_end,
        Step::Cancel => announcements.on_drag_cancel,
    };
    say.run(event.clone())
}

fn tell(dnd: Dnd, step: Step, event: &DragEvent) {
    let settings = dnd.settings.get_value();
    if let Some(callback) = callback_of(settings, step) {
        callback.run(event.clone());
    }
    let said = announcement_of(settings.announcements, step, event);
    dnd.announcement.set(said);
}

fn detect(dnd: Dnd, has_moved: bool) {
    let Some(session) = dnd.session.get_value() else {
        return;
    };
    let droppables = measure(dnd);
    let args = session.collision_args(&droppables);
    let collision = dnd.settings.with_value(|settings| settings.collision);
    let collisions = collision.run(args);
    let over = over_of(&collisions, &droppables);
    let previous = dnd.over.get_untracked();
    let has_changed = !is_same_over(over.as_ref(), previous.as_ref());
    let is_new = previous != over;
    if is_new {
        dnd.over.set(over.clone());
    }
    let event = session.event(over);
    if has_moved {
        let on_drag_move = dnd.settings.with_value(|settings| settings.on_drag_move);
        if let Some(on_drag_move) = on_drag_move {
            on_drag_move.run(event.clone());
        }
    }
    if !has_changed {
        return;
    }
    tell(dnd, Step::Over, &event);
    request_animation_frame(move || detect(dnd, false));
}

fn is_busy(dnd: Dnd) -> bool {
    let is_pressed = dnd.press.with_value(Option::is_some);
    let is_dragging = dnd.session.with_value(Option::is_some);
    is_pressed || is_dragging
}

fn pressed_id(dnd: Dnd, event: &Event) -> Option<String> {
    let is_taken = event.default_prevented();
    if is_taken {
        return None;
    }
    if is_busy(dnd) {
        return None;
    }
    let target = event.target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let selector = format!("[{HANDLE_ATTRIBUTE}^=\"{}:\"]", dnd.number);
    let found = element.closest(&selector);
    let handle = found.ok().flatten()?;
    let value = handle.get_attribute(HANDLE_ATTRIBUTE)?;
    let (_, id) = parse_handle_mark(&value)?;
    Some(id)
}

fn listen_to_presses(dnd: Dnd) -> Vec<Listener> {
    let document: EventTarget = document().into();
    let mouse = Listener::new(&document, "mousedown", BUBBLE, move |event| {
        press_mouse(dnd, &event);
    });
    let touch = Listener::new(&document, "touchstart", PASSIVE, move |event| {
        press_touch(dnd, &event);
    });
    let key = Listener::new(&document, "keydown", BUBBLE, move |event| {
        press_key(dnd, &event);
    });
    vec![mouse, touch, key]
}

fn mouse_point(event: &Event) -> Option<Point> {
    let mouse = event.dyn_ref::<MouseEvent>()?;
    let x = f64::from(mouse.client_x());
    let y = f64::from(mouse.client_y());
    Some(Point { x, y })
}

fn touch_point(event: &Event) -> Option<Point> {
    let touch_event = event.dyn_ref::<TouchEvent>()?;
    let touches = touch_event.touches();
    let changed = touch_event.changed_touches();
    let touch = touches.get(0).or_else(|| changed.get(0))?;
    let x = f64::from(touch.client_x());
    let y = f64::from(touch.client_y());
    Some(Point { x, y })
}

fn press_mouse(dnd: Dnd, event: &Event) {
    let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
        return;
    };
    let is_secondary = mouse.button() == SECONDARY_BUTTON;
    if is_secondary {
        return;
    }
    let Some(id) = pressed_id(dnd, event) else {
        return;
    };
    let Some(initial) = mouse_point(event) else {
        return;
    };
    let activation = dnd.settings.with_value(|settings| settings.sensors.mouse);
    let document: EventTarget = document().into();
    let moved = Listener::new(&document, "mousemove", BUBBLE, move |event| {
        let Some(point) = mouse_point(&event) else {
            return;
        };
        pointer_moved(dnd, &event, point);
    });
    let up = Listener::new(&document, "mouseup", BUBBLE, move |_| {
        end_drag(dnd, Ending::Drop);
    });
    begin_press(dnd, id, initial, activation, vec![moved, up]);
}

fn press_touch(dnd: Dnd, event: &Event) {
    let Some(touch_event) = event.dyn_ref::<TouchEvent>() else {
        return;
    };
    let is_multi = touch_event.touches().length() > 1;
    if is_multi {
        return;
    }
    let Some(id) = pressed_id(dnd, event) else {
        return;
    };
    let Some(initial) = touch_point(event) else {
        return;
    };
    let activation = dnd.settings.with_value(|settings| settings.sensors.touch);
    let window: EventTarget = window().into();
    let moved = Listener::new(&window, "touchmove", BUBBLE, move |event| {
        let Some(point) = touch_point(&event) else {
            return;
        };
        pointer_moved(dnd, &event, point);
    });
    let end = Listener::new(&window, "touchend", BUBBLE, move |_| {
        end_drag(dnd, Ending::Drop);
    });
    let cancel = Listener::new(&window, "touchcancel", BUBBLE, move |_| {
        end_drag(dnd, Ending::Cancel);
    });
    begin_press(dnd, id, initial, activation, vec![moved, end, cancel]);
}

fn page_listeners(dnd: Dnd) -> Vec<Listener> {
    let window: EventTarget = window().into();
    let document: EventTarget = document().into();
    let resize = Listener::new(&window, "resize", BUBBLE, move |_| {
        end_drag(dnd, Ending::Cancel);
    });
    let native_drag = Listener::new(&window, "dragstart", BUBBLE, |event| {
        event.prevent_default();
    });
    let hidden = Listener::new(&document, "visibilitychange", BUBBLE, move |_| {
        end_drag(dnd, Ending::Cancel);
    });
    let menu = Listener::new(&window, "contextmenu", BUBBLE, |event| {
        event.prevent_default();
    });
    let escape = Listener::new(&document, "keydown", BUBBLE, move |event| {
        let code = event.dyn_ref::<KeyboardEvent>().map(KeyboardEvent::code);
        let cancels = code.is_some_and(|code| key_action(&code) == KeyAction::Cancel);
        if cancels {
            end_drag(dnd, Ending::Cancel);
        }
    });
    vec![resize, native_drag, hidden, menu, escape]
}

fn begin_press(
    dnd: Dnd,
    id: String,
    initial: Point,
    activation: Activation,
    mut listeners: Vec<Listener>,
) {
    let press = Press {
        id,
        initial,
        activation,
        is_active: false,
    };
    dnd.press.set_value(Some(press));
    let page = page_listeners(dnd);
    listeners.extend(page);
    dnd.sensor.set_value(listeners);
    match activation {
        Activation::Immediate => activate(dnd),
        Activation::Distance(_) => {}
        Activation::Delay { delay_ms, .. } => {
            let timer = start_timeout(move || activate(dnd), delay_ms);
            dnd.delay.set_value(Some(timer));
        }
    }
}

fn pointer_moved(dnd: Dnd, event: &Event, point: Point) {
    let Some(press) = dnd.press.get_value() else {
        return;
    };
    if !press.is_active {
        let verdict = pending_verdict(press.activation, press.initial, point);
        match verdict {
            Pending::Wait => {}
            Pending::Start => activate(dnd),
            Pending::Cancel => end_drag(dnd, Ending::Cancel),
        }
        return;
    }
    if event.cancelable() {
        event.prevent_default();
    }
    move_pointer(dnd, press.initial, point);
}

fn clear_selection() {
    let selection = window().get_selection();
    let Ok(Some(selection)) = selection else {
        return;
    };
    let _ = selection.remove_all_ranges();
}

fn activate(dnd: Dnd) {
    let Some(mut press) = dnd.press.get_value() else {
        return;
    };
    if press.is_active {
        return;
    }
    press.is_active = true;
    let id = press.id.clone();
    let initial = press.initial;
    dnd.press.set_value(Some(press));
    let document: EventTarget = document().into();
    let guard = Listener::new(&document, "click", CAPTURE, |event| {
        event.stop_propagation();
    });
    dnd.click_guard.set_value(Some(guard));
    clear_selection();
    let selection = Listener::new(&document, "selectionchange", BUBBLE, |_| clear_selection());
    dnd.sensor
        .update_value(|listeners| listeners.push(selection));
    start_drag(dnd, id, Some(initial));
}

fn start_drag(dnd: Dnd, id: String, activation: Option<Point>) {
    let Some(node) = drag_node(dnd.number, &id) else {
        end_drag(dnd, Ending::Cancel);
        return;
    };
    let rect = untransformed_box(&node);
    let modifier = dnd.settings.with_value(|settings| settings.modifier);
    let session = DragSession::new(id.clone(), rect, activation, modifier);
    let event = session.event(None);
    dnd.session.set_value(Some(session));
    tell(dnd, Step::Start, &event);
    dnd.initial_rect.set(Some(rect));
    dnd.translate.set(ORIGIN);
    dnd.is_keyboard.set(activation.is_none());
    dnd.active.set(Some(id));
    detect(dnd, false);
}

fn move_pointer(dnd: Dnd, initial: Point, point: Point) {
    let Some(mut session) = dnd.session.get_value() else {
        return;
    };
    let x = point.x - initial.x;
    let y = point.y - initial.y;
    session.translate = Point { x, y };
    let modified = session.modified_translate();
    dnd.session.set_value(Some(session));
    dnd.translate.set(modified);
    detect(dnd, true);
}

fn press_key(dnd: Dnd, event: &Event) {
    let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
        return;
    };
    let has_keyboard = dnd
        .settings
        .with_value(|settings| settings.sensors.keyboard.is_some());
    if !has_keyboard {
        return;
    }
    let code = key.code();
    let is_start = starts_drag(&code);
    if !is_start {
        return;
    }
    let Some(id) = pressed_id(dnd, event) else {
        return;
    };
    event.prevent_default();
    let target = event.target();
    let target = target.and_then(|target| target.dyn_into::<Element>().ok());
    dnd.pressed.set_value(target);
    start_drag(dnd, id, None);
    let timer = start_timeout(move || listen_to_keys(dnd), 0);
    dnd.delay.set_value(Some(timer));
}

fn listen_to_keys(dnd: Dnd) {
    let is_dragging = dnd.session.with_value(Option::is_some);
    if !is_dragging {
        return;
    }
    let document: EventTarget = document().into();
    let window: EventTarget = window().into();
    let keys = Listener::new(&document, "keydown", BUBBLE, move |event| {
        key_moved(dnd, &event);
    });
    let resize = Listener::new(&window, "resize", BUBBLE, move |_| {
        end_drag(dnd, Ending::Cancel);
    });
    let hidden = Listener::new(&document, "visibilitychange", BUBBLE, move |_| {
        end_drag(dnd, Ending::Cancel);
    });
    dnd.sensor.set_value(vec![keys, resize, hidden]);
}

fn key_moved(dnd: Dnd, event: &Event) {
    let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
        return;
    };
    let code = key.code();
    let action = key_action(&code);
    if action == KeyAction::End {
        event.prevent_default();
        end_drag(dnd, Ending::Drop);
        return;
    }
    if action == KeyAction::Cancel {
        event.prevent_default();
        end_drag(dnd, Ending::Cancel);
        return;
    }
    let getter = dnd
        .settings
        .with_value(|settings| settings.sensors.keyboard);
    let Some(getter) = getter else {
        return;
    };
    let Some(mut session) = dnd.session.get_value() else {
        return;
    };
    if is_arrow(&code) {
        event.prevent_default();
    }
    let droppables = measure(dnd);
    let over = dnd.over.get_untracked();
    let args = session.keyboard_args(&code, &droppables, over);
    let Some(coordinates) = getter(&args) else {
        return;
    };
    event.prevent_default();
    session.translate = session.keyboard_translate(coordinates);
    let modified = session.modified_translate();
    dnd.session.set_value(Some(session));
    dnd.translate.set(modified);
    detect(dnd, true);
}

fn release_sensor(dnd: Dnd) {
    let timer = dnd.delay.try_update_value(Option::take).flatten();
    if let Some(timer) = timer {
        timer.clear();
    }
    let listeners = dnd.sensor.try_update_value(std::mem::take);
    queue_microtask(move || drop(listeners));
}

fn release_click_guard_later(dnd: Dnd) {
    let release = move || {
        let guard = dnd.click_guard.try_update_value(Option::take);
        drop(guard);
    };
    start_timeout(release, CLICK_GUARD_MS);
}

fn step_of(ending: Ending) -> Step {
    match ending {
        Ending::Drop => Step::End,
        Ending::Cancel => Step::Cancel,
    }
}

fn end_drag(dnd: Dnd, ending: Ending) {
    release_sensor(dnd);
    let press = dnd.press.try_update_value(Option::take).flatten();
    let was_pointer_drag = press.is_some_and(|press| press.is_active);
    if was_pointer_drag {
        release_click_guard_later(dnd);
    }
    let session = dnd.session.try_update_value(Option::take).flatten();
    let Some(session) = session else {
        return;
    };
    let over = dnd.over.get_untracked();
    let event = session.event(over);
    let overlay = dnd.overlay.get_untracked();
    let animation = overlay.and_then(|animation| animation.get_untracked());
    if let Some(animation) = animation {
        let dropping = Dropping {
            id: session.active.clone(),
            rect: session.initial_rect,
            translate: session.modified_translate(),
            target: None,
            animation,
        };
        dnd.dropping.set(Some(dropping));
    }
    dnd.active.set(None);
    dnd.over.set(None);
    dnd.is_keyboard.set(false);
    let step = step_of(ending);
    tell(dnd, step, &event);
    if animation.is_some() {
        request_animation_frame(move || settle(dnd));
    }
    let is_keyboard = session.is_keyboard();
    if is_keyboard {
        let id = session.active;
        request_animation_frame(move || restore_focus(dnd, id));
    }
}

fn dim(node: &Element, opacity: &str) -> Option<(HtmlElement, String)> {
    let html = node.dyn_ref::<HtmlElement>()?;
    let html = html.clone();
    let style = html.style();
    let before = style.get_property_value(OPACITY).unwrap_or_default();
    let _ = style.set_property(OPACITY, opacity);
    Some((html, before))
}

fn undim(dimmed: Option<(HtmlElement, String)>) {
    let Some((html, before)) = dimmed else {
        return;
    };
    let style = html.style();
    let _ = style.set_property(OPACITY, &before);
}

fn settle(dnd: Dnd) {
    let Some(dropping) = dnd.dropping.get_untracked() else {
        return;
    };
    let Some(node) = drag_node(dnd.number, &dropping.id) else {
        dnd.dropping.set(None);
        return;
    };
    let rect = untransformed_box(&node);
    let target = drop_translate(dropping.rect, rect);
    let moves = needs_drop_animation(dropping.translate, target);
    if !moves {
        dnd.dropping.set(None);
        return;
    }
    let animation = dropping.animation;
    let dimmed = dim(&node, animation.active_opacity);
    let settling = Dropping {
        target: Some(target),
        ..dropping
    };
    dnd.dropping.set(Some(settling));
    let finish = move || {
        undim(dimmed);
        dnd.dropping.set(None);
    };
    let duration = u64::from(animation.duration_ms);
    start_timeout(finish, duration);
}

fn focusable_in(node: &Element) -> Option<HtmlElement> {
    let is_focusable = node.matches(FOCUSABLE).unwrap_or(false);
    if is_focusable {
        return node.dyn_ref::<HtmlElement>().cloned();
    }
    let found = node.query_selector(FOCUSABLE);
    let found = found.ok().flatten()?;
    found.dyn_into::<HtmlElement>().ok()
}

fn restore_focus(dnd: Dnd, id: String) {
    let pressed = dnd.pressed.try_update_value(Option::take).flatten();
    let focused = document().active_element();
    let keeps_focus = pressed.is_some() && pressed == focused;
    if keeps_focus {
        return;
    }
    let Some(node) = drag_node(dnd.number, &id) else {
        return;
    };
    let Some(focusable) = focusable_in(&node) else {
        return;
    };
    let _ = focusable.focus();
}
