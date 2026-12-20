//! Drag and drop for Leptos, as @dnd-kit moves a draggable over droppables.
//!
//! `DndContext` follows presses on the handles of its draggables: a mouse
//! press or a touch becomes a drag once its activation is met, and Space or
//! Enter on a focused handle starts a keyboard drag that the arrows move.
//! Each move measures the droppables, asks the context's collision
//! detection which ones the drag touches, and the first of them is the
//! droppable the drag is over. The items of a `SortableContext` move aside
//! as its strategy says and glide to their new place when their list
//! changes, `DragOverlay` draws the dragged item under the pointer and
//! glides it onto its place once dropped, and a live region says each step.
//!
//! The engine finds elements by their marks rather than by node refs, so a
//! mark can go on a component's root element with `attr:`. The marks show
//! once the page has mounted: the server render has none, as React's has
//! none.
//!
//! ```ignore
//! let card = use_sortable(task.id.clone(), Some(TRAVEL));
//! view! {
//!     <div
//!         data-ndekoui-dnd=move || card.mark()
//!         data-ndekoui-dnd-handle=move || card.handle_mark()
//!         style=move || card.transform().map(|transform| format!("transform:{transform}"))
//!     >
//!         {task.title}
//!     </div>
//! }
//! ```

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

/// The mouse button dnd-kit leaves alone: the secondary one.
const SECONDARY_BUTTON: i16 = 2;

/// How long the click that follows a drag stays swallowed, in
/// milliseconds, as dnd-kit removes its document listeners.
const CLICK_GUARD_MS: u64 = 50;

/// How long an item still counts as just dragged, in milliseconds.
const WAS_DRAGGING_MS: u64 = 50;

/// What a keyboard drag hands the focus back to, as dnd-kit's focusable
/// selector.
const FOCUSABLE: &str = "a,frame,iframe,input:not([type=hidden]):not(:disabled),select:not(:disabled),textarea:not(:disabled),button:not(:disabled),*[tabindex]";

/// A touch start is listened to without the right to cancel it.
const PASSIVE: Phase = Phase {
    capture: false,
    passive: true,
};

const PRESSED: &str = "true";

const OPACITY: &str = "opacity";

/// The number of the next context, for its marks.
static NEXT_CONTEXT: AtomicU64 = AtomicU64::new(0);

/// The number of the next hook or list, so two elements of one id stay
/// apart.
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(0);

/// What the live region says at each step of a drag, as
/// `accessibility.announcements`.
#[derive(Clone, Copy)]
pub struct Announcements {
    pub on_drag_start: Callback<DragEvent, String>,
    pub on_drag_over: Callback<DragEvent, String>,
    pub on_drag_end: Callback<DragEvent, String>,
    pub on_drag_cancel: Callback<DragEvent, String>,
}

/// The context's props.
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

/// A step of a drag the callbacks and the live region hear about.
#[derive(Clone, Copy)]
enum Step {
    Start,
    Over,
    End,
    Cancel,
}

/// How a drag ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ending {
    Drop,
    Cancel,
}

/// A pointer press the context follows: the id it drags, where it went
/// down, what turns it into a drag, and whether it has.
#[derive(Clone, Debug)]
struct Press {
    id: String,
    initial: Point,
    activation: Activation,
    is_active: bool,
}

/// Where a sortable item is listed, as the context measures it.
#[derive(Clone, Copy)]
struct Place {
    instance: u64,
    container: u64,
    items: Signal<Vec<String>>,
}

/// The overlay as it stays on after a drop and glides onto the dropped
/// item: `target` is set once that item is measured.
#[derive(Clone, Debug, PartialEq)]
struct Dropping {
    id: String,
    rect: PageBox,
    translate: Point,
    target: Option<Point>,
    animation: DropAnimation,
}

/// The state a context shares with its hooks.
#[derive(Clone, Copy)]
struct Dnd {
    number: u64,
    context_id: StoredValue<String>,
    settings: StoredValue<Settings>,
    is_mounted: RwSignal<bool>,
    active: RwSignal<Option<String>>,
    over: RwSignal<Option<Over>>,
    /// The drag's translation once modified, as the items draw it.
    translate: RwSignal<Point>,
    is_keyboard: RwSignal<bool>,
    /// The dragged item's box when the drag started.
    initial_rect: RwSignal<Option<PageBox>>,
    /// The droppables' boxes, by id.
    rects: RwSignal<HashMap<String, PageBox>>,
    /// The boxes of every marked element, by mark.
    mark_rects: StoredValue<HashMap<String, PageBox>>,
    session: StoredValue<Option<DragSession>>,
    press: StoredValue<Option<Press>>,
    places: StoredValue<HashMap<String, Place>>,
    /// The overlay's drop animation, while a `DragOverlay` is drawn.
    overlay: RwSignal<Option<Signal<Option<DropAnimation>>>>,
    dropping: RwSignal<Option<Dropping>>,
    announcement: RwSignal<String>,
    /// The page listeners of the press or drag under way.
    sensor: StoredValue<Vec<Listener>, LocalStorage>,
    /// The timer of a held press, or of a keyboard drag's first listener.
    delay: StoredValue<Option<Timer>>,
    click_guard: StoredValue<Option<Listener>, LocalStorage>,
    /// The element a keyboard drag started on.
    pressed: StoredValue<Option<Element>, LocalStorage>,
}

/// A list of sortable items, as `SortableContext` gives it.
#[derive(Clone, Copy)]
struct SortableList {
    container: u64,
    items: Signal<Vec<String>>,
    strategy: SortingStrategy,
}

/// What a sortable item kept from its last render, as `useSortable`'s
/// `previous` ref.
#[derive(Clone)]
struct Previous {
    items: Vec<String>,
    new_index: usize,
    active: Option<String>,
}

/// A context drags and drops among its children: they mark their
/// elements with `use_draggable`, `use_droppable` and `use_sortable`.
/// `collision` finds the droppables a drag touches, first the one it is
/// over. The callbacks hear each step, and the live region says it.
#[component]
pub fn DndContext(
    /// React's `id`, which the hidden instructions take as theirs: it
    /// describes the draggables, as dnd-kit's `useUniqueId` keeps it.
    #[prop(into)]
    id: String,
    sensors: Sensors,
    collision: Callback<CollisionArgs, Vec<Collision>>,
    #[prop(optional)] modifier: Option<Modifier>,
    #[prop(optional)] announcements: Option<Announcements>,
    /// What a screen reader hears about a draggable, as
    /// `screenReaderInstructions.draggable`.
    #[prop(optional)]
    instructions: Option<&'static str>,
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
    // Effects run once mounted, and never on the server.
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
        // The server never listened, and has no page to queue on.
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

/// A list of sortable items: `items` holds their ids in order, and
/// `strategy` says how they move aside for a dragged one.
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

/// Draws the dragged item under the pointer: `children` gets the id of
/// the item it draws. Once dropped, it glides onto the dropped item with
/// `drop_animation`, or goes at once without one.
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

/// The parts a draggable, a droppable and a sortable item share: the
/// context, the id and the element's mark.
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

/// A draggable element, as `useDraggable` gives it.
#[derive(Clone, Copy)]
pub struct Draggable {
    part: Part,
}

impl Draggable {
    /// The dragged element's `data-ndekoui-dnd`, as `setNodeRef`.
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    /// The `data-ndekoui-dnd-handle` of the element a press on starts the
    /// drag, as the element `listeners` go on.
    pub fn handle_mark(&self) -> Option<String> {
        self.part.handle_mark()
    }

    /// Whether a drag holds it, followed as it changes.
    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    /// `aria-pressed`: true while dragged.
    pub fn aria_pressed(&self) -> Option<&'static str> {
        self.part.aria_pressed()
    }

    /// `aria-describedby`: the context's instructions.
    pub fn described_by(&self) -> String {
        self.part.described_by()
    }
}

/// A droppable element, as `useDroppable` gives it.
#[derive(Clone, Copy)]
pub struct DroppableHandle {
    part: Part,
}

impl DroppableHandle {
    /// The element's `data-ndekoui-dnd`, as `setNodeRef`.
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    /// Whether a drag is over it, followed as it changes.
    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }
}

/// A sortable item, as `useSortable` gives it: draggable and droppable at
/// once, moved aside during a drag.
#[derive(Clone, Copy)]
pub struct Sortable {
    part: Part,
    look: Memo<SortableLook>,
    /// Where the item was drawn before its list moved it, for one frame.
    derived: RwSignal<Option<Point>>,
}

impl Sortable {
    /// The element's `data-ndekoui-dnd`, as `setNodeRef`.
    pub fn mark(&self) -> Option<String> {
        self.part.mark()
    }

    /// The `data-ndekoui-dnd-handle` of the element a press on starts the
    /// drag, as the element `listeners` go on.
    pub fn handle_mark(&self) -> Option<String> {
        self.part.handle_mark()
    }

    /// Whether a drag holds it, followed as it changes.
    pub fn is_dragging(&self) -> bool {
        self.part.is_dragging()
    }

    /// Whether a drag is over it, followed as it changes.
    pub fn is_over(&self) -> bool {
        self.part.is_over()
    }

    /// `CSS.Translate.toString(transform)`, followed as it changes.
    pub fn transform(&self) -> Option<String> {
        let derived = self.derived.get();
        let sorted = self.look.with(|look| look.transform);
        let translate = derived.or(sorted)?;
        let css = css_translate(translate);
        Some(css)
    }

    /// The item's `transition`, followed as it changes.
    pub fn transition(&self) -> Option<String> {
        let is_derived = self.derived.with(Option::is_some);
        if is_derived {
            return Some(DISABLED_TRANSITION.to_string());
        }
        self.look.with(|look| look.transition.clone())
    }

    /// `aria-pressed`: true while dragged.
    pub fn aria_pressed(&self) -> Option<&'static str> {
        self.part.aria_pressed()
    }

    /// `aria-describedby`: the context's instructions.
    pub fn described_by(&self) -> String {
        self.part.described_by()
    }
}

/// Makes an element draggable, as `useDraggable({ id })`.
pub fn use_draggable(id: String) -> Draggable {
    let dnd = expect_context::<Dnd>();
    let part = Part::new(dnd, &id, MarkKind::Drag);
    Draggable { part }
}

/// Makes an element take drops, as `useDroppable({ id })`.
pub fn use_droppable(id: String) -> DroppableHandle {
    let dnd = expect_context::<Dnd>();
    let part = Part::new(dnd, &id, MarkKind::Drop);
    DroppableHandle { part }
}

/// Makes an element an item of the `SortableContext` around it, as
/// `useSortable({ id, transition })`.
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

/// Forgets a sortable's place, unless a later item of its id took it.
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

/// After each render, as `useSortable`'s effects: an item its list moved
/// starts from where it was drawn, then keeps what this render knew.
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

/// `useDerivedTransform`: the item is drawn where it was for one frame,
/// without a transition, then glides to its new place.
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
    // The item must be drawn where it was once before it glides.
    request_animation_frame(move || {
        request_animation_frame(move || derived.set(None));
    });
}

/// Keeps the dragged id as `useSortable` does: at once when a drag
/// starts, a moment later when it ends.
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

/// The id the overlay draws: the dragged one, then the dropped one while
/// it glides.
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

/// The context's marked elements with their marks, in the page's order.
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

/// The element dragged as `id`: the last of that id, as dnd-kit keeps the
/// last node a draggable registered.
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

/// The translation the element's own transform gives it.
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

/// The element's box on screen without its own translation, as dnd-kit's
/// `getTransformAgnosticClientRect`.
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

/// Measures the droppables, as `MeasuringStrategy.Always` does.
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

/// Hands a step to its callback, then says it in the live region.
fn tell(dnd: Dnd, step: Step, event: &DragEvent) {
    let settings = dnd.settings.get_value();
    if let Some(callback) = callback_of(settings, step) {
        callback.run(event.clone());
    }
    let said = announcement_of(settings.announcements, step, event);
    dnd.announcement.set(said);
}

/// Finds the droppable the drag is over, and tells the moves and the
/// changes of droppable. A change may move the items, so the drag is
/// checked again once the page has drawn them, as a render would.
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

/// The id whose handle the event's target is in, unless the context is
/// busy or another handler took the event.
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

/// The presses on the context's handles, listened to on the document as
/// React listens at its root.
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

/// Where a touch is, as dnd-kit's `getEventCoordinates`: the first touch,
/// or the first that changed once none is left.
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

/// The page listeners every pointer press adds, as dnd-kit's pointer
/// sensors: a resize, a hidden page or Escape cancels it, and the page
/// neither drags its own content nor opens a menu meanwhile.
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

/// Turns the press into a drag, as dnd-kit's `handleStart`: the click
/// that ends it will be swallowed, and the page selects no text meanwhile.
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

/// Starts the drag of `id` from where its element is, by a pointer that
/// went down at `activation` or by the keyboard.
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

/// Space or Enter on a handle starts a keyboard drag, when the context
/// has a keyboard sensor. Its keys are listened to from the next turn, so
/// this press does not drop it at once.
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

/// A key during a keyboard drag: drops, cancels or moves it where the
/// coordinate getter says.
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

/// Removes the page listeners of the press or drag. They go once the
/// listener that ends it has returned.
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

/// Ends the press or drag. A press that never became a drag ends without
/// a word; a drag tells its end, then the overlay glides onto the dropped
/// item and a keyboard drag gives the focus back.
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

/// Sets the dropped item's opacity for the glide, as
/// `defaultDropAnimationSideEffects`, and gives what it was.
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

/// Glides the overlay onto the dropped item once the page has drawn it
/// in its place, as dnd-kit's default drop animation. A drop that lands
/// where the overlay already is ends at once.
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

/// Gives the focus back after a keyboard drag, as dnd-kit's
/// `RestoreFocus`: to the dragged element in its new place, unless the
/// element the drag started on still has it.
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
