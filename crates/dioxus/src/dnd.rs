//! Drag and drop for Dioxus, as @dnd-kit moves a draggable over droppables.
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
//! A script listens to the presses and measures the elements, since Dioxus
//! desktop and mobile run Rust outside the webview: `dnd.js` does what
//! needs the page, Rust keeps the drag and draws it with `ndekoui-core`.
//! The engine finds elements by their marks, so a mark can go on a
//! component that takes extra attributes. The marks show once the page has
//! mounted: the server render has none, as React's has none.
//!
//! ```ignore
//! let card = use_sortable(task.id.clone(), Some(TRAVEL));
//! rsx! {
//!     div {
//!         "data-ndekoui-dnd": card.mark(),
//!         "data-ndekoui-dnd-handle": card.handle_mark(),
//!         style: card.transform().map(|transform| format!("transform:{transform}")),
//!         {task.title}
//!     }
//! }
//! ```

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

pub use ndekoui_core::dnd::*;
// Named on its own so it wins over the prelude's `DragEvent` (dioxus drag data).
pub use ndekoui_core::dnd::DragEvent;
pub use ndekoui_core::motion::{PageBox, Point};

use crate::effect::{on_cleanup, start_timeout, use_cleanup_effect};

/// The script that listens to presses and measures the elements.
const SCRIPT: &str = include_str!("dnd.js");

/// Where the script takes the context's number.
const CONTEXT_SLOT: &str = "__CONTEXT__";

const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

/// How long an item still counts as just dragged, in milliseconds.
const WAS_DRAGGING_MS: u64 = 50;

const PRESSED: &str = "true";

/// The number of the next context, for its marks.
static NEXT_CONTEXT: AtomicU64 = AtomicU64::new(0);

/// The number of the next hook or list, so two elements of one id stay
/// apart.
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(0);

/// What the live region says at each step of a drag, as
/// `accessibility.announcements`.
#[derive(Clone, Copy, PartialEq)]
pub struct Announcements {
    pub on_drag_start: Callback<DragEvent, String>,
    pub on_drag_over: Callback<DragEvent, String>,
    pub on_drag_end: Callback<DragEvent, String>,
    pub on_drag_cancel: Callback<DragEvent, String>,
}

/// The context's props, as its last render had them.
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
    context_id: CopyValue<String>,
    settings: CopyValue<Settings>,
    is_mounted: Signal<bool>,
    active: Signal<Option<String>>,
    over: Signal<Option<Over>>,
    /// The drag's translation once modified, as the items draw it.
    translate: Signal<Point>,
    is_keyboard: Signal<bool>,
    /// The dragged item's box when the drag started.
    initial_rect: Signal<Option<PageBox>>,
    /// The droppables' boxes, by id.
    rects: Signal<HashMap<String, PageBox>>,
    /// The boxes of every marked element, by mark.
    mark_rects: CopyValue<HashMap<String, PageBox>>,
    session: CopyValue<Option<DragSession>>,
    places: CopyValue<HashMap<String, Place>>,
    /// The overlay's drop animation, while a `DragOverlay` is drawn.
    overlay: Signal<Option<Option<DropAnimation>>>,
    dropping: Signal<Option<Dropping>>,
    announcement: Signal<String>,
    script: CopyValue<Option<Eval>>,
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

/// An activation as the script reads it.
#[derive(Serialize, Clone, Copy, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ActivationMessage {
    Immediate,
    Distance { distance: f64 },
    Delay { delay: u64, tolerance: f64 },
}

impl From<Activation> for ActivationMessage {
    fn from(activation: Activation) -> Self {
        match activation {
            Activation::Immediate => Self::Immediate,
            Activation::Distance(distance) => Self::Distance { distance },
            Activation::Delay {
                delay_ms,
                tolerance,
            } => Self::Delay {
                delay: delay_ms,
                tolerance,
            },
        }
    }
}

/// The sensors as the script reads them.
#[derive(Serialize, Clone, Copy, PartialEq)]
struct PageOptions {
    mouse: ActivationMessage,
    touch: ActivationMessage,
    keyboard: bool,
}

fn page_options_of(sensors: &Sensors) -> PageOptions {
    PageOptions {
        mouse: sensors.mouse.into(),
        touch: sensors.touch.into(),
        keyboard: sensors.keyboard.is_some(),
    }
}

/// A box as the script measures it.
#[derive(Serialize, Deserialize, Clone, Copy)]
struct BoxMessage {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl From<BoxMessage> for PageBox {
    fn from(rect: BoxMessage) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            width: rect.width,
            height: rect.height,
        }
    }
}

impl From<PageBox> for BoxMessage {
    fn from(rect: PageBox) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            width: rect.width,
            height: rect.height,
        }
    }
}

#[derive(Deserialize, Clone, Copy)]
struct PointMessage {
    x: f64,
    y: f64,
}

impl From<PointMessage> for Point {
    fn from(point: PointMessage) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

/// A marked element and its box.
#[derive(Deserialize)]
struct MeasuredMessage {
    mark: String,
    rect: BoxMessage,
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Options {
        options: PageOptions,
    },
    /// Asks for the boxes once the page has drawn the last changes.
    Measure,
    /// Asks where the dropped item landed.
    Settle {
        id: String,
    },
    Dim {
        id: String,
        opacity: String,
    },
    Undim,
    /// Gives the focus back after a keyboard drag.
    Focus {
        id: String,
    },
    /// Glides an item its list moved from where it was drawn.
    Flip {
        mark: String,
        before: BoxMessage,
        duration: u32,
        easing: String,
    },
    Close,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ScriptMessage {
    Start {
        id: String,
        rect: BoxMessage,
        pointer: Option<PointMessage>,
        measured: Vec<MeasuredMessage>,
    },
    Move {
        x: f64,
        y: f64,
        measured: Vec<MeasuredMessage>,
    },
    Key {
        code: String,
        measured: Vec<MeasuredMessage>,
    },
    End,
    Cancel,
    Measured {
        measured: Vec<MeasuredMessage>,
    },
    Landed {
        id: String,
        rect: Option<BoxMessage>,
    },
}

/// A context drags and drops among its children: they mark their
/// elements with `use_draggable`, `use_droppable` and `use_sortable`.
/// `collision` finds the droppables a drag touches, first the one it is
/// over. The callbacks hear each step, and the live region says it.
#[component]
pub fn DndContext(
    /// React's `id`, which the hidden instructions take as theirs: it
    /// describes the draggables, as dnd-kit's `useUniqueId` keeps it.
    id: String,
    sensors: Sensors,
    collision: Callback<CollisionArgs, Vec<Collision>>,
    #[props(default)] modifier: Option<Modifier>,
    #[props(default)] announcements: Option<Announcements>,
    /// What a screen reader hears about a draggable, as
    /// `screenReaderInstructions.draggable`.
    #[props(default)]
    instructions: Option<&'static str>,
    #[props(default)] on_drag_start: Option<Callback<DragEvent>>,
    #[props(default)] on_drag_move: Option<Callback<DragEvent>>,
    #[props(default)] on_drag_over: Option<Callback<DragEvent>>,
    #[props(default)] on_drag_end: Option<Callback<DragEvent>>,
    #[props(default)] on_drag_cancel: Option<Callback<DragEvent>>,
    children: Element,
) -> Element {
    let number = use_hook(next_context);
    let latest = Settings {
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
    let mut settings = use_hook(|| CopyValue::new(latest));
    settings.set(latest);
    let context_id = id.clone();
    let dnd = use_context_provider(|| Dnd {
        number,
        context_id: CopyValue::new(context_id),
        settings,
        is_mounted: Signal::new(false),
        active: Signal::new(None),
        over: Signal::new(None),
        translate: Signal::new(ORIGIN),
        is_keyboard: Signal::new(false),
        initial_rect: Signal::new(None),
        rects: Signal::new(HashMap::new()),
        mark_rects: CopyValue::new(HashMap::new()),
        session: CopyValue::new(None),
        places: CopyValue::new(HashMap::new()),
        overlay: Signal::new(None),
        dropping: Signal::new(None),
        announcement: Signal::new(String::new()),
        script: CopyValue::new(None),
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut is_mounted = dnd.is_mounted;
        is_mounted.set(true);
        dnd.open();
    });
    let page_options = page_options_of(&sensors);
    let follow = use_reactive((&page_options,), move |(options,)| {
        dnd.send(&PageMessage::Options { options });
    });
    use_effect(follow);
    use_drop(move || dnd.send(&PageMessage::Close));
    let instructions = instructions.unwrap_or(DEFAULT_INSTRUCTIONS);
    let live_region_id = live_region_id_of(number);
    let is_mounted = dnd.is_mounted;
    let announcement = dnd.announcement;
    rsx! {
        {children}
        if is_mounted() {
            div { id, style: HIDDEN_TEXT_STYLE, {instructions} }
            div {
                id: live_region_id,
                style: LIVE_REGION_STYLE,
                role: "status",
                "aria-live": "assertive",
                "aria-atomic": "true",
                {announcement()}
            }
        }
    }
}

/// A list of sortable items: `items` holds their ids in order, and
/// `strategy` says how they move aside for a dragged one.
#[component]
pub fn SortableContext(
    items: Vec<String>,
    strategy: SortingStrategy,
    children: Element,
) -> Element {
    let container = use_hook(next_instance);
    let listed = use_signal(|| items.clone());
    keep_current(listed, items);
    use_context_provider(|| SortableList {
        container,
        items: listed,
        strategy,
    });
    rsx! {
        {children}
    }
}

/// Draws the dragged item under the pointer: `render` gets the id of the
/// item it draws. Once dropped, it glides onto the dropped item with
/// `drop_animation`, or goes at once without one.
#[component]
pub fn DragOverlay(
    /// React's `dropAnimation`: `None` as `null`, so the caller passes
    /// `Some(DEFAULT_DROP_ANIMATION)` where React leaves it out.
    #[props(!optional)]
    drop_animation: Option<DropAnimation>,
    render: Callback<String, Element>,
) -> Element {
    let dnd = use_context::<Dnd>();
    let follow = use_reactive((&drop_animation,), move |(animation,)| {
        let mut overlay = dnd.overlay;
        overlay.set(Some(animation));
    });
    use_effect(follow);
    use_drop(move || {
        let mut overlay = dnd.overlay;
        let Ok(mut shown) = overlay.try_write() else {
            return;
        };
        *shown = None;
    });
    let shown = use_memo(move || shown_id_of(dnd));
    let style = overlay_style_of(dnd);
    let Some(id) = shown() else {
        return rsx! {};
    };
    let content = render.call(id);
    rsx! {
        div { style, {content} }
    }
}

/// The parts a draggable, a droppable and a sortable item share: the
/// context, the id and the element's mark.
#[derive(Clone, Copy)]
struct Part {
    dnd: Dnd,
    instance: u64,
    id: CopyValue<String>,
    mark: CopyValue<String>,
}

impl Part {
    fn new(dnd: Dnd, id: &str, kind: MarkKind) -> Self {
        let instance = next_instance();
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
            id: CopyValue::new(id.to_string()),
            mark: CopyValue::new(value),
        }
    }

    fn mark(self) -> Option<String> {
        let is_mounted = self.dnd.is_mounted;
        if !is_mounted() {
            return None;
        }
        let mark = self.mark.cloned();
        Some(mark)
    }

    fn handle_mark(self) -> Option<String> {
        let is_mounted = self.dnd.is_mounted;
        if !is_mounted() {
            return None;
        }
        let id = self.id.cloned();
        let mark = handle_mark(self.dnd.number, &id);
        Some(mark)
    }

    fn is_dragging(self) -> bool {
        let active = self.dnd.active.cloned();
        let id = self.id.cloned();
        active == Some(id)
    }

    fn is_over(self) -> bool {
        let over_id = self
            .dnd
            .over
            .with(|over| over.as_ref().map(|over| over.id.clone()));
        let id = self.id.cloned();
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
        self.dnd.context_id.cloned()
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
        let translate = self.look.with(|look| look.transform)?;
        let css = css_translate(translate);
        Some(css)
    }

    /// The item's `transition`, followed as it changes.
    pub fn transition(&self) -> Option<String> {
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
    let dnd = use_context::<Dnd>();
    let part = use_hook(|| Part::new(dnd, &id, MarkKind::Drag));
    Draggable { part }
}

/// Makes an element take drops, as `useDroppable({ id })`.
pub fn use_droppable(id: String) -> DroppableHandle {
    let dnd = use_context::<Dnd>();
    let part = use_hook(|| Part::new(dnd, &id, MarkKind::Drop));
    DroppableHandle { part }
}

/// Makes an element an item of the `SortableContext` around it, as
/// `useSortable({ id, transition })`.
pub fn use_sortable(id: String, transition: Option<SortTransition>) -> Sortable {
    let dnd = use_context::<Dnd>();
    let list = use_context::<SortableList>();
    let part = use_hook(|| Part::new(dnd, &id, MarkKind::Sort));
    use_hook(|| register_place(dnd, list, &id, part.instance));
    let place_id = id.clone();
    use_drop(move || forget_place(dnd, &place_id, part.instance));
    let latest_transition = use_signal(|| transition);
    keep_current(latest_transition, transition);
    let previous = use_hook(|| {
        let items = list.items.peek().clone();
        let index = position_in(&items, &id);
        let active = dnd.active.peek().clone();
        CopyValue::new(Previous {
            items,
            new_index: index.unwrap_or(0),
            active,
        })
    });
    let look = use_memo(move || look_of(dnd, list, part, previous, latest_transition));
    let last_index = use_hook(|| CopyValue::new(None::<Option<usize>>));
    use_effect(move || {
        follow_layout(
            dnd,
            list,
            part,
            previous,
            look,
            last_index,
            latest_transition,
        )
    });
    use_cleanup_effect(move || follow_active(dnd, previous));
    Sortable { part, look }
}

impl Dnd {
    /// Starts the script, once the elements carry their marks.
    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let number = self.number.to_string();
        let source = SCRIPT.replace(CONTEXT_SLOT, &number);
        let script = document::eval(&source);
        let sensors = self.settings.peek().sensors;
        let options = page_options_of(&sensors);
        let _ = script.send(PageMessage::Options { options });
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn send(self, message: &PageMessage) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn receive(self, message: ScriptMessage) {
        match message {
            ScriptMessage::Start {
                id,
                rect,
                pointer,
                measured,
            } => {
                let pointer = pointer.map(Point::from);
                self.start(id, rect.into(), pointer, measured);
            }
            ScriptMessage::Move { x, y, measured } => self.move_pointer(Point { x, y }, measured),
            ScriptMessage::Key { code, measured } => self.move_by_key(&code, measured),
            ScriptMessage::End => self.end(Step::End),
            ScriptMessage::Cancel => self.end(Step::Cancel),
            ScriptMessage::Measured { measured } => {
                let droppables = self.measure(measured);
                self.detect(droppables, false);
            }
            ScriptMessage::Landed { id, rect } => self.land(&id, rect),
        }
    }

    /// Reads the script's boxes, as `MeasuringStrategy.Always` measures.
    fn measure(self, measured: Vec<MeasuredMessage>) -> Vec<Droppable> {
        let mut boxes = Vec::new();
        let mut mark_rects = HashMap::new();
        for element in measured {
            let Some(mark) = Mark::parse(&element.mark) else {
                continue;
            };
            let rect = PageBox::from(element.rect);
            mark_rects.insert(element.mark, rect);
            boxes.push((mark, rect));
        }
        let mut stored = self.mark_rects;
        stored.set(mark_rects);
        let mut droppables = droppables_of(boxes);
        self.places
            .with(|places| place_sortables(&mut droppables, places));
        let rects = rects_by_id(&droppables);
        keep_current(self.rects, rects);
        droppables
    }

    fn start(
        self,
        id: String,
        rect: PageBox,
        pointer: Option<Point>,
        measured: Vec<MeasuredMessage>,
    ) {
        let modifier = self.settings.peek().modifier;
        let session = DragSession::new(id.clone(), rect, pointer, modifier);
        let event = session.event(None);
        let mut stored = self.session;
        stored.set(Some(session));
        self.tell(Step::Start, &event);
        let mut initial_rect = self.initial_rect;
        initial_rect.set(Some(rect));
        let mut translate = self.translate;
        translate.set(ORIGIN);
        let mut is_keyboard = self.is_keyboard;
        is_keyboard.set(pointer.is_none());
        let mut active = self.active;
        active.set(Some(id));
        let droppables = self.measure(measured);
        self.detect(droppables, false);
    }

    fn move_pointer(self, point: Point, measured: Vec<MeasuredMessage>) {
        let session = self.session.peek().clone();
        let Some(mut session) = session else {
            return;
        };
        let Some(start) = session.activation else {
            return;
        };
        let x = point.x - start.x;
        let y = point.y - start.y;
        session.translate = Point { x, y };
        self.moved(session, measured);
    }

    /// A key during a keyboard drag moves it where the coordinate getter
    /// says.
    fn move_by_key(self, code: &str, measured: Vec<MeasuredMessage>) {
        let getter = self.settings.peek().sensors.keyboard;
        let Some(getter) = getter else {
            return;
        };
        let session = self.session.peek().clone();
        let Some(mut session) = session else {
            return;
        };
        let droppables = self.measure(measured);
        let over = self.over.peek().clone();
        let args = session.keyboard_args(code, &droppables, over);
        let Some(coordinates) = getter(&args) else {
            return;
        };
        session.translate = session.keyboard_translate(coordinates);
        let modified = session.modified_translate();
        let mut stored = self.session;
        stored.set(Some(session));
        let mut translate = self.translate;
        translate.set(modified);
        self.detect(droppables, true);
    }

    fn moved(self, session: DragSession, measured: Vec<MeasuredMessage>) {
        let modified = session.modified_translate();
        let mut stored = self.session;
        stored.set(Some(session));
        let mut translate = self.translate;
        translate.set(modified);
        let droppables = self.measure(measured);
        self.detect(droppables, true);
    }

    /// Finds the droppable the drag is over, and tells the moves and the
    /// changes of droppable. A change may move the items, so the drag is
    /// checked again once the page has drawn them, as a render would.
    fn detect(self, droppables: Vec<Droppable>, has_moved: bool) {
        let session = self.session.peek().clone();
        let Some(session) = session else {
            return;
        };
        let args = session.collision_args(&droppables);
        let collision = self.settings.peek().collision;
        let collisions = collision.call(args);
        let over = over_of(&collisions, &droppables);
        let previous = self.over.peek().clone();
        let has_changed = !is_same_over(over.as_ref(), previous.as_ref());
        keep_current(self.over, over.clone());
        let event = session.event(over);
        if has_moved {
            let on_drag_move = self.settings.peek().on_drag_move;
            if let Some(on_drag_move) = on_drag_move {
                on_drag_move.call(event.clone());
            }
        }
        if !has_changed {
            return;
        }
        self.tell(Step::Over, &event);
        self.send(&PageMessage::Measure);
    }

    /// Hands a step to its callback, then says it in the live region.
    fn tell(self, step: Step, event: &DragEvent) {
        let settings = *self.settings.peek();
        if let Some(callback) = callback_of(settings, step) {
            callback.call(event.clone());
        }
        let said = announcement_of(settings.announcements, step, event);
        let mut announcement = self.announcement;
        announcement.set(said);
    }

    /// Ends the drag: tells its end, then the overlay glides onto the
    /// dropped item and a keyboard drag gives the focus back.
    fn end(self, step: Step) {
        let mut stored = self.session;
        let session = stored.peek().clone();
        stored.set(None);
        let Some(session) = session else {
            return;
        };
        let over = self.over.peek().clone();
        let event = session.event(over);
        let overlay = *self.overlay.peek();
        let animation = overlay.flatten();
        if let Some(animation) = animation {
            let dropping = Dropping {
                id: session.active.clone(),
                rect: session.initial_rect,
                translate: session.modified_translate(),
                target: None,
                animation,
            };
            let mut stored_dropping = self.dropping;
            stored_dropping.set(Some(dropping));
        }
        let mut active = self.active;
        active.set(None);
        let mut over = self.over;
        over.set(None);
        let mut is_keyboard = self.is_keyboard;
        is_keyboard.set(false);
        self.tell(step, &event);
        let id = session.active.clone();
        if animation.is_some() {
            let settle = PageMessage::Settle { id: id.clone() };
            self.send(&settle);
        }
        let was_keyboard = session.is_keyboard();
        if was_keyboard {
            self.send(&PageMessage::Focus { id });
        }
    }

    /// Glides the overlay onto the dropped item, now drawn in its place,
    /// as dnd-kit's default drop animation. A drop that lands where the
    /// overlay already is ends at once.
    fn land(self, id: &str, rect: Option<BoxMessage>) {
        let mut stored = self.dropping;
        let dropping = stored.peek().clone();
        let Some(dropping) = dropping else {
            return;
        };
        let is_same = dropping.id == id;
        if !is_same {
            return;
        }
        let Some(rect) = rect else {
            stored.set(None);
            return;
        };
        let target = drop_translate(dropping.rect, rect.into());
        let moves = needs_drop_animation(dropping.translate, target);
        if !moves {
            stored.set(None);
            return;
        }
        let animation = dropping.animation;
        let dim = PageMessage::Dim {
            id: id.to_string(),
            opacity: animation.active_opacity.to_string(),
        };
        self.send(&dim);
        let settling = Dropping {
            target: Some(target),
            ..dropping
        };
        stored.set(Some(settling));
        let finish = move || {
            self.send(&PageMessage::Undim);
            let mut stored = self.dropping;
            stored.set(None);
        };
        let duration = u64::from(animation.duration_ms);
        start_timeout(finish, duration);
    }

    /// Glides an item its list moved from where it was last measured.
    fn flip(self, part: Part, transition: Option<SortTransition>) {
        let Some(transition) = transition else {
            return;
        };
        let mark = part.mark.cloned();
        let before = self.mark_rects.with(|rects| rects.get(&mark).copied());
        let Some(before) = before else {
            return;
        };
        let flip = PageMessage::Flip {
            mark,
            before: before.into(),
            duration: transition.duration_ms,
            easing: transition.easing.to_string(),
        };
        self.send(&flip);
    }
}

/// Reads the script's messages for as long as the context lives.
async fn listen(dnd: Dnd, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(message) => dnd.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn next_context() -> u64 {
    NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed)
}

fn next_instance() -> u64 {
    NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed)
}

/// Writes `value` into `signal` when it differs, so a render that keeps the
/// value wakes nothing.
fn keep_current<T: PartialEq + 'static>(signal: Signal<T>, value: T) {
    let has_changed = *signal.peek() != value;
    if has_changed {
        let mut signal = signal;
        signal.set(value);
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
    let mut places = dnd.places;
    places.write().insert(id.to_string(), place);
}

/// Forgets a sortable's place, unless a later item of its id took it.
fn forget_place(dnd: Dnd, id: &str, instance: u64) {
    let mut places = dnd.places;
    let Ok(mut places) = places.try_write() else {
        return;
    };
    let is_own = places
        .get(id)
        .is_some_and(|place| place.instance == instance);
    if is_own {
        places.remove(id);
    }
}

fn place_sortables(droppables: &mut [Droppable], places: &HashMap<String, Place>) {
    for droppable in droppables.iter_mut() {
        let Some(place) = places.get(&droppable.id) else {
            continue;
        };
        let index = position_in(&place.items.peek(), &droppable.id);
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
    previous: CopyValue<Previous>,
    transition: Signal<Option<SortTransition>>,
) -> SortableLook {
    let items = list.items.cloned();
    let active = dnd.active.cloned();
    let over = dnd
        .over
        .with(|over| over.as_ref().map(|over| over.id.clone()));
    let rects = dnd.rects.with(|rects| sorted_rects(&items, rects));
    let active_rect = dnd.initial_rect.cloned();
    let uses_overlay = dnd.overlay.with(Option::is_some);
    let is_keyboard = dnd.is_keyboard.cloned();
    let translate = dnd.translate.cloned();
    let transition = transition.cloned();
    let id = part.id.cloned();
    let previous = previous.peek();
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
}

/// After each render, as `useSortable`'s effects: an item its list moved
/// glides from where it was drawn, then it keeps what this render knew.
fn follow_layout(
    dnd: Dnd,
    list: SortableList,
    part: Part,
    previous: CopyValue<Previous>,
    look: Memo<SortableLook>,
    last_index: CopyValue<Option<Option<usize>>>,
    transition: Signal<Option<SortTransition>>,
) {
    let look = look.cloned();
    let items = list.items.cloned();
    let id = part.id.cloned();
    let index = position_in(&items, &id);
    let is_sorting = dnd.active.with(Option::is_some);
    let known = *last_index.peek();
    let has_moved = known.is_some_and(|known| known != index);
    let glides = has_moved && look.animates_layout;
    if glides {
        let transition = *transition.peek();
        dnd.flip(part, transition);
    }
    let mut last_index = last_index;
    last_index.set(Some(index));
    let mut previous = previous;
    let mut kept = previous.write();
    let has_new_place = is_sorting && kept.new_index != look.new_index;
    if has_new_place {
        kept.new_index = look.new_index;
    }
    if kept.items != items {
        kept.items = items;
    }
}

/// Keeps the dragged id as `useSortable` does: at once when a drag
/// starts, a moment later when it ends.
fn follow_active(dnd: Dnd, previous: CopyValue<Previous>) {
    let active = dnd.active.cloned();
    let known = previous.peek().active.clone();
    if active == known {
        return;
    }
    let mut previous = previous;
    let is_new_drag = active.is_some() && known.is_none();
    if is_new_drag {
        previous.write().active = active;
        return;
    }
    let keep = move || previous.write().active = active;
    let timer = start_timeout(keep, WAS_DRAGGING_MS);
    on_cleanup(move || timer.clear());
}

/// The id the overlay draws: the dragged one, then the dropped one while
/// it glides.
fn shown_id_of(dnd: Dnd) -> Option<String> {
    let active = dnd.active.cloned();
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
    let rect = dnd.initial_rect.cloned()?;
    let translate = dnd.translate.cloned();
    let is_keyboard = dnd.is_keyboard.cloned();
    let style = overlay_style(rect, translate, is_keyboard);
    Some(style)
}

fn dropping_style(dropping: &Dropping) -> String {
    let Some(target) = dropping.target else {
        return overlay_style(dropping.rect, dropping.translate, false);
    };
    settling_overlay_style(dropping.rect, target, dropping.animation)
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
    say.call(event.clone())
}
