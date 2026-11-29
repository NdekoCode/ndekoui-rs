//! The headless collapsible: Base UI's `Collapsible`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::collapsible::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
//!
//! view! {
//!     <Collapsible>
//!         <CollapsibleTrigger>"Show the files"</CollapsibleTrigger>
//!         <CollapsiblePanel>"pricing-copy.docx"</CollapsiblePanel>
//!     </Collapsible>
//! }
//! ```
//!
//! The trigger opens and closes the panel. The panel measures itself as it
//! opens and closes and writes `--collapsible-panel-height` and
//! `--collapsible-panel-width`, so a CSS transition or animation can move
//! its size from `data-starting-style` and to `data-ending-style`; it leaves
//! the page once its exit animations have finished, unless `keep_mounted`.
//! With `hidden_until_found`, the closed panel stays in the page as
//! `hidden="until-found"`, and the browser's find-in-page opens it at once.
//! Base UI's React-only `Activity` handling has no Leptos form.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::collapsible::{
    PANEL_TRANSITION, PANEL_VARIABLES, PanelMotion, PanelMotionStyle, PanelPass, PanelPassInput,
    PanelSize, PartIdState, SizeVariables, drawn_size, hidden_value, is_panel_hidden,
    keeps_hidden_starting_style, panel_motion_of, panel_pass, panel_status, registered_id,
    renders_panel, size_variable, stops_forcing_idle,
};
use ndekoui_core::transition_status::TransitionStatus;
use web_sys::{Element, Event, HtmlElement};

use crate::button::{Button as ButtonPrimitive, bool_text, presence};
use crate::id::use_id;
use crate::motion::{
    TransitionPresence, TransitionPresenceNode, use_open_change_complete,
    use_transition_status_with,
};

const STARTING_STYLE: &str = "data-starting-style";
const HIDDEN: &str = "hidden";
const UNTIL_FOUND: &str = "until-found";
const BEFORE_MATCH: &str = "beforematch";
const ANIMATION_NAME: &str = "animation-name";
const ANIMATION_DURATION: &str = "animation-duration";
const TRANSITION_DURATION: &str = "transition-duration";
const NO_ANIMATION: &str = "none";
const NO_DURATION: &str = "0s";
const IMPORTANT: &str = "important";
const INITIAL: &str = "initial";
/// The alignments that skew a measure of the scroll size, which an opening
/// panel resets until the next frame.
const LAYOUT_PROPERTIES: [&str; 4] = [
    "justify-content",
    "align-items",
    "align-content",
    "justify-items",
];

/// What undoes a change made to the panel's inline style.
type Restore = Box<dyn FnOnce()>;

/// What a root shares with its trigger and panel: a collapsible's root, or
/// an accordion's item.
#[derive(Clone, Copy)]
pub(crate) struct CollapsibleContext {
    /// Whether the panel is open.
    pub(crate) is_open: Signal<bool>,
    /// Opens or closes the panel, as the root decides.
    change_open: Callback<bool>,
    /// Whether the trigger ignores the user.
    pub(crate) disabled: Signal<bool>,
    /// The panel's transition status.
    pub(crate) transition: TransitionPresence,
    generated_id: StoredValue<String>,
    panel_ids: RwSignal<PartIdState>,
}

impl CollapsibleContext {
    /// Starts the state of a root whose panel is open with `is_open`, which
    /// `change_open` opens and closes. The root shares it with the parts
    /// below through `Provider`.
    pub(crate) fn new(
        is_open: Signal<bool>,
        change_open: Callback<bool>,
        disabled: Signal<bool>,
    ) -> Self {
        let transition = use_transition_status_with(is_open, PANEL_TRANSITION);
        let generated_id = StoredValue::new(use_id());
        let panel_ids = RwSignal::new(PartIdState::Initial);
        Self {
            is_open,
            change_open,
            disabled,
            transition,
            generated_id,
            panel_ids,
        }
    }

    /// Opens or closes the panel, as the root decides.
    pub(crate) fn change_open(self, next: bool) {
        self.change_open.run(next);
    }

    /// Opens a closed panel and closes an open one.
    pub(crate) fn toggle(self) {
        let current = self.is_open.get_untracked();
        self.change_open(!current);
    }

    /// The id of the panel, for the trigger's `aria-controls`.
    pub(crate) fn panel_id(self) -> Option<String> {
        let generated = self.generated_id.get_value();
        self.panel_ids.with(|ids| ids.id_of(&generated))
    }

    pub(crate) fn open_mark(self) -> Option<&'static str> {
        let is_open = self.is_open.get();
        presence(is_open)
    }

    fn closed_mark(self) -> Option<&'static str> {
        let is_open = self.is_open.get();
        presence(!is_open)
    }

    fn disabled_mark(self) -> Option<&'static str> {
        let is_disabled = self.disabled.get();
        presence(is_disabled)
    }

    fn starting_mark(self) -> Option<&'static str> {
        self.transition.starting_style()
    }

    fn ending_mark(self) -> Option<&'static str> {
        self.transition.ending_style()
    }
}

/// Base UI's `Collapsible.Root`: a `<div>` that holds whether its panel is
/// open. `open` holds the state for the caller, and `default_open` gives
/// the first one. Other attributes reach the `<div>` through `attr:`.
#[component]
pub fn Collapsible(
    /// Whether the panel is open, when the caller holds the state.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the panel is open at first, when the caller does not hold
    /// the state.
    #[prop(optional)]
    default_open: bool,
    /// Runs with the new state each time the panel opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// Whether the trigger ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let held_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| held_open.get())
    });
    // Tells the caller, then opens or closes the panel, unless the caller
    // holds the state.
    let change_open = Callback::new(move |next: bool| {
        if let Some(callback) = on_open_change {
            callback.run(next);
        }
        held_open.set(next);
    });
    let context = CollapsibleContext::new(is_open, change_open, disabled);

    view! {
        <div
            data-open=move || context.open_mark()
            data-closed=move || context.closed_mark()
            data-disabled=move || context.disabled_mark()
            data-starting-style=move || context.starting_mark()
            data-ending-style=move || context.ending_mark()
            // A plain attribute, not `class=`: without a class, React's root
            // has no class attribute, while `class=` writes an empty one.
            {..custom_attribute("class", move || class.get())}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// Base UI's `Collapsible.Trigger`: a `<button>` that opens and closes the
/// panel, with `aria-expanded` and, while open, `aria-controls`. Other
/// attributes reach the `<button>` through `attr:`.
#[component]
pub fn CollapsibleTrigger(
    /// Whether the trigger ignores the user, in place of the root's
    /// `disabled`.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let collapsible = expect_context::<CollapsibleContext>();
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        own.unwrap_or_else(|| collapsible.disabled.get())
    });
    let expanded = move || {
        let is_open = collapsible.is_open.get();
        bool_text(is_open)
    };
    let controls = move || {
        let is_open = collapsible.is_open.get();
        if !is_open {
            return None;
        }
        collapsible.panel_id()
    };
    let panel_open = move || collapsible.open_mark();
    let toggle = move |_: ev::MouseEvent| collapsible.toggle();

    view! {
        <ButtonPrimitive
            disabled=is_disabled
            class=class
            on_click=toggle
            attr:aria-expanded=expanded
            attr:aria-controls=controls
            attr:data-panel-open=panel_open
            attr:data-starting-style=move || collapsible.starting_mark()
            attr:data-ending-style=move || collapsible.ending_mark()
        >
            {children()}
        </ButtonPrimitive>
    }
}

/// The panel's element, for the panel's own measures and for the
/// transition status that follows it.
#[derive(Clone, Copy)]
struct PanelNode {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
    transition: TransitionPresenceNode,
}

impl<E: ElementType> NodeRefContainer<E> for PanelNode {
    fn load(self, element: &Element) {
        NodeRefContainer::<E>::load(self.transition, element);
        let html = element.clone().dyn_into::<HtmlElement>().ok();
        self.element.set(html);
    }
}

impl PanelNode {
    /// The panel, while it is in the page.
    fn panel(self) -> Option<HtmlElement> {
        let element = self.element.get_untracked()?;
        let is_in_page = element.is_connected();
        if !is_in_page {
            return None;
        }
        Some(element)
    }
}

/// What the panel keeps between the passes of its layout effect, as Base
/// UI's refs.
#[derive(Clone, Copy)]
struct PanelMemory {
    /// The size drawn, `None` drawing `auto`.
    measured: RwSignal<Option<PanelSize>>,
    /// The last size measured, which a keyframe panel that closes after its
    /// measure was cleared starts from.
    last_measured: StoredValue<Option<PanelSize>>,
    /// How the panel moved on the last pass.
    motion: StoredValue<PanelMotion>,
    /// Whether the panel was open from the start and has not closed since.
    prevents_mount_animation: StoredValue<bool>,
    /// Whether find-in-page opened the panel, so its next opening skips its
    /// motion.
    skips_next_open: StoredValue<bool>,
    /// Whether the panel draws its rest look while the collapsible still
    /// enters, after an opening without motion.
    forces_idle: RwSignal<bool>,
    /// What undoes a zero duration set for a find-in-page opening, until
    /// the panel next closes.
    pending_restore: StoredValue<Option<Restore>, LocalStorage>,
    /// What the last pass of the layout effect leaves to undo before the
    /// next one.
    pass_cleanup: StoredValue<Option<Restore>, LocalStorage>,
}

impl PanelMemory {
    fn new(starts_open: bool) -> Self {
        Self {
            measured: RwSignal::new(None),
            last_measured: StoredValue::new(None),
            motion: StoredValue::new(PanelMotion::None),
            prevents_mount_animation: StoredValue::new(starts_open),
            skips_next_open: StoredValue::new(false),
            forces_idle: RwSignal::new(false),
            pending_restore: StoredValue::new_local(None),
            pass_cleanup: StoredValue::new_local(None),
        }
    }

    /// Draws `size`, and keeps it as the last measure when `keeps` is set.
    fn set_measured(self, size: Option<PanelSize>, keeps: bool) {
        if keeps {
            self.last_measured.set_value(size);
        }
        self.measured.set(size);
    }

    fn clear_measured(self) {
        self.set_measured(None, false);
    }

    /// Undoes the zero duration of a find-in-page opening.
    fn restore_pending(self) {
        let restore = self.pending_restore.try_update_value(Option::take);
        if let Some(Some(undo)) = restore {
            undo();
        }
    }

    /// Keeps `restore` until the panel next closes, undoing any earlier one.
    fn keep_pending(self, restore: Restore) {
        self.restore_pending();
        self.pending_restore.set_value(Some(restore));
    }

    fn run_pass_cleanup(self) {
        let cleanup = self.pass_cleanup.try_update_value(Option::take);
        if let Some(Some(undo)) = cleanup {
            undo();
        }
    }
}

/// Base UI's `Collapsible.Panel`: a `<div>` with the collapsible's content,
/// in the page while open and while it closes, or always with
/// `keep_mounted` or `hidden_until_found`. Other attributes reach the
/// `<div>` through `attr:`.
#[component]
pub fn CollapsiblePanel(
    /// Whether the closed panel stays in the page as
    /// `hidden="until-found"`, so find-in-page reaches its text and opens
    /// it.
    #[prop(optional)]
    hidden_until_found: bool,
    /// Whether the closed panel stays in the page, hidden.
    #[prop(optional)]
    keep_mounted: bool,
    /// The panel's `id`, in place of the generated one.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <PanelElement
            variables=PANEL_VARIABLES
            hidden_until_found=hidden_until_found
            keep_mounted=keep_mounted
            id=id
            class=class
        >
            {children()}
        </PanelElement>
    }
}

/// The panel of the root around it, which writes its size into
/// `variables`: a collapsible's panel, or an accordion's.
#[component]
pub(crate) fn PanelElement(
    variables: SizeVariables,
    hidden_until_found: bool,
    keep_mounted: bool,
    id: MaybeProp<String>,
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let collapsible = expect_context::<CollapsibleContext>();
    let transition = collapsible.transition;
    let is_open = collapsible.is_open;
    let starts_open = is_open.get_untracked();
    let memory = PanelMemory::new(starts_open);
    let node = PanelNode {
        element: RwSignal::new_local(None),
        transition: transition.node(),
    };
    let status = Signal::derive(move || {
        let forces_idle = memory.forces_idle.get();
        let root_status = transition.status();
        panel_status(forces_idle, root_status)
    });
    let is_hidden = Signal::derive(move || {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        is_panel_hidden(open, mounted)
    });
    let prevents_open_animation = move || {
        let open = is_open.get();
        let prevents = memory.prevents_mount_animation.get_value();
        open && prevents
    };

    register_panel_id(collapsible, id);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let forces_idle = memory.forces_idle.get();
        let root_status = transition.status();
        let stops = stops_forcing_idle(forces_idle, root_status);
        if stops {
            memory.forces_idle.set(false);
        }
    });
    Effect::new(move |_| {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        let root_status = transition.status();
        let prevents = prevents_open_animation();
        let _ = node.element.get();
        memory.run_pass_cleanup();
        run_layout_pass(
            node,
            memory,
            transition,
            open,
            mounted,
            root_status,
            prevents,
        );
    });
    on_cleanup(move || memory.run_pass_cleanup());
    use_open_change_complete(
        transition,
        Signal::stored(true),
        Signal::derive(move || {
            let open = is_open.get();
            let mounted = transition.is_mounted();
            let is_idle = status.get() == Some(TransitionStatus::Idle);
            let is_shown = open && mounted;
            is_shown && is_idle
        }),
        move || {
            let open = is_open.get_untracked();
            if open {
                memory.clear_measured();
            }
        },
    );
    watch_close(node, memory, transition, is_open, status);
    listen_for_match(node, memory, collapsible);

    let renders = move || {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        renders_panel(keep_mounted, hidden_until_found, mounted, open)
    };
    let panel_id = move || {
        let own = registered_id(id.get());
        own.unwrap_or_else(|| collapsible.generated_id.get_value())
    };
    let hidden_mark = move || {
        let hidden = is_hidden.get();
        hidden_value(hidden_until_found, hidden)
    };
    let starting_mark = move || {
        let is_starting = status.get() == Some(TransitionStatus::Starting);
        let hidden = is_hidden.get();
        let motion = memory.motion.get_value();
        let keeps = keeps_hidden_starting_style(hidden_until_found, hidden, motion);
        let has_mark = is_starting || keeps;
        presence(has_mark)
    };
    let ending_mark = move || {
        let is_ending = status.get() == Some(TransitionStatus::Ending);
        presence(is_ending)
    };
    let drawn = Memo::new(move |_| {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        let measured = memory.measured.get();
        let motion = memory.motion.get_value();
        let last = memory.last_measured.get_value();
        drawn_size(open, mounted, motion, measured, last)
    });
    let height = move || {
        let size = drawn.get();
        let side = size.map(|drawn| drawn.height);
        size_variable(side)
    };
    let width = move || {
        let size = drawn.get();
        let side = size.map(|drawn| drawn.width);
        size_variable(side)
    };
    let held_back_animation = move || {
        let prevents = prevents_open_animation();
        prevents.then_some(NO_ANIMATION)
    };

    view! {
        <Show when=renders>
            <div
                node_ref=node
                id=panel_id
                hidden=hidden_mark
                data-open=move || collapsible.open_mark()
                data-closed=move || collapsible.closed_mark()
                data-disabled=move || collapsible.disabled_mark()
                data-starting-style=starting_mark
                data-ending-style=ending_mark
                style=(variables.height, height)
                style=(variables.width, width)
                style=(ANIMATION_NAME, held_back_animation)
                class=move || class.get()
            >
                {children()}
            </div>
        </Show>
    }
}

/// Registers the panel's `id` with the root while the panel part lives,
/// again each time the `id` changes, as Base UI's panel does in a layout
/// effect.
fn register_panel_id(collapsible: CollapsibleContext, id: MaybeProp<String>) {
    let registered = StoredValue::new(None::<String>);
    // Effects run after mount, and never on the server.
    Effect::new(move |previous: Option<()>| {
        let own_id = registered_id(id.get());
        let has_run = previous.is_some();
        if has_run {
            let earlier = registered.get_value();
            collapsible
                .panel_ids
                .update(|ids| *ids = ids.left(earlier.as_deref()));
        }
        collapsible
            .panel_ids
            .update(|ids| *ids = ids.entered(own_id.as_deref()));
        registered.set_value(own_id);
    });
    on_cleanup(move || {
        let Some(earlier) = registered.try_get_value() else {
            return;
        };
        let _ = collapsible
            .panel_ids
            .try_update(|ids| *ids = ids.left(earlier.as_deref()));
    });
}

/// One pass of the panel's layout effect: reads the panel's motion, then
/// measures, holds back motion or takes the panel out, as the pass says.
fn run_layout_pass(
    node: PanelNode,
    memory: PanelMemory,
    transition: TransitionPresence,
    is_open: bool,
    is_mounted: bool,
    status: Option<TransitionStatus>,
    prevents_open_animation: bool,
) {
    if !is_open {
        memory.prevents_mount_animation.set_value(false);
    }
    let Some(panel) = node.panel() else {
        return;
    };
    if !is_open {
        memory.restore_pending();
    }
    let motion = motion_of(&panel, prevents_open_animation);
    memory.motion.set_value(motion);
    let skips_next_open = memory.skips_next_open.get_value();
    let input = PanelPassInput {
        is_open,
        is_mounted,
        status,
        motion,
        prevents_mount_animation: memory.prevents_mount_animation.get_value(),
        skips_next_open,
    };
    let pass = panel_pass(input);
    if pass.is_opening() {
        memory.skips_next_open.set_value(false);
    }
    match pass {
        PanelPass::Stays => {}
        PanelPass::KeepsMeasure => {
            let size = size_of(&panel);
            memory.last_measured.set_value(Some(size));
        }
        PanelPass::OpensAtOnce => {
            let size = size_of(&panel);
            memory.set_measured(Some(size), true);
            memory.forces_idle.set(true);
        }
        PanelPass::OpensWithTransition { skips_motion } => {
            let restore_layout = reset_layout_styles(&panel);
            let size = size_of(&panel);
            memory.set_measured(Some(size), true);
            memory.pass_cleanup.set_value(Some(restore_layout));
            if skips_motion {
                let restore_duration =
                    set_temporary_style(&panel, TRANSITION_DURATION, NO_DURATION);
                memory.keep_pending(restore_duration);
                memory.forces_idle.set(true);
            }
        }
        PanelPass::OpensWithAnimation { skips_motion } => {
            let size = size_of(&panel);
            memory.set_measured(Some(size), true);
            let restore_name = set_temporary_style(&panel, ANIMATION_NAME, NO_ANIMATION);
            if !skips_motion {
                restore_name();
                return;
            }
            let restore_duration = set_temporary_style(&panel, ANIMATION_DURATION, NO_DURATION);
            restore_name();
            memory.keep_pending(restore_duration);
            memory.forces_idle.set(true);
        }
        PanelPass::ClosesAtOnce => {
            memory.clear_measured();
            transition.set_mounted(false);
        }
        PanelPass::MeasuresForClose => {
            let size = size_of(&panel);
            memory.set_measured(Some(size), true);
        }
        PanelPass::LeavesAtOnce => {
            transition.set_mounted(false);
        }
        PanelPass::MeasuresEnding => {
            let size = size_of(&panel);
            let has_room = size.has_room();
            if !has_room {
                transition.set_mounted(false);
                return;
            }
            memory.set_measured(Some(size), true);
            let is_animated = motion == PanelMotion::Animation;
            if is_animated {
                let restore_name = set_temporary_style(&panel, ANIMATION_NAME, NO_ANIMATION);
                restore_name();
            }
        }
    }
}

/// Takes the closing panel out of the page once its exit animations have
/// finished: a frame after its ending look shows, as Chrome may start the
/// exit transition a frame late, then once its animations are over.
fn watch_close(
    node: PanelNode,
    memory: PanelMemory,
    transition: TransitionPresence,
    is_open: Signal<bool>,
    status: Signal<Option<TransitionStatus>>,
) {
    let frame_passed = RwSignal::new(false);
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let cancel_frame = move || {
        let pending = frame.try_update_value(Option::take).flatten();
        if let Some(handle) = pending {
            handle.cancel();
        }
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let open = is_open.get();
        let mounted = transition.is_mounted();
        let is_ending = status.get() == Some(TransitionStatus::Ending);
        cancel_frame();
        let has_passed = frame_passed.get_untracked();
        if has_passed {
            frame_passed.set(false);
        }
        let is_closing = !open && mounted;
        let waits = is_closing && is_ending;
        if !waits {
            return;
        }
        let has_panel = node.panel().is_some();
        if !has_panel {
            transition.set_mounted(false);
            memory.clear_measured();
            return;
        }
        let requested = request_animation_frame_with_handle(move || {
            let _ = frame.try_set_value(None);
            let _ = frame_passed.try_set(true);
        });
        if let Ok(handle) = requested {
            frame.set_value(Some(handle));
        }
    });
    on_cleanup(cancel_frame);
    use_open_change_complete(transition, Signal::stored(false), frame_passed, move || {
        let open = is_open.get_untracked();
        if open {
            return;
        }
        transition.set_mounted(false);
        memory.clear_measured();
    });
}

/// Opens the panel when find-in-page reveals text in it, without its
/// motion, and hides it again if the opening did not happen.
fn listen_for_match(node: PanelNode, memory: PanelMemory, collapsible: CollapsibleContext) {
    let listener = StoredValue::new_local(None::<BeforeMatchListener>);
    let timers = RevealTimers::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let element = node.element.get();
        listener.set_value(None);
        let Some(panel) = element else {
            return;
        };
        let target = panel.clone();
        let on_match = move |_: Event| reveal(target.clone(), memory, collapsible, timers);
        let callback = Closure::<dyn Fn(Event)>::new(on_match);
        let function = callback.as_ref().unchecked_ref();
        let added = panel.add_event_listener_with_callback(BEFORE_MATCH, function);
        if added.is_err() {
            return;
        }
        let kept = BeforeMatchListener { panel, callback };
        listener.set_value(Some(kept));
    });
    on_cleanup(move || {
        let _ = listener.try_update_value(Option::take);
        timers.clear();
    });
}

/// The panel's `beforematch` listener, removed when dropped.
struct BeforeMatchListener {
    panel: HtmlElement,
    callback: Closure<dyn Fn(Event)>,
}

impl Drop for BeforeMatchListener {
    fn drop(&mut self) {
        let function = self.callback.as_ref().unchecked_ref();
        let _ = self
            .panel
            .remove_event_listener_with_callback(BEFORE_MATCH, function);
    }
}

/// What decides, after a find-in-page reveal, whether the opening happened:
/// a task, then a frame that hides the panel again.
#[derive(Clone, Copy)]
struct RevealTimers {
    decision: StoredValue<Option<TimeoutHandle>>,
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
}

impl RevealTimers {
    fn new() -> Self {
        Self {
            decision: StoredValue::new(None),
            frame: StoredValue::new(None),
        }
    }

    /// Drops the decision under way, as a new reveal starts its own.
    fn clear_decision(self) {
        let pending = self.decision.try_update_value(Option::take).flatten();
        if let Some(handle) = pending {
            handle.clear();
        }
    }

    fn clear(self) {
        self.clear_decision();
        let pending = self.frame.try_update_value(Option::take).flatten();
        if let Some(handle) = pending {
            handle.cancel();
        }
    }
}

/// Opens the panel at once for find-in-page, which has already removed its
/// `hidden`, then hides it again unless the opening happened. Whether it
/// happened is read in a task, after the views have caught up, and the
/// panel is hidden again in a frame, all at once before the page draws.
fn reveal(
    panel: HtmlElement,
    memory: PanelMemory,
    collapsible: CollapsibleContext,
    timers: RevealTimers,
) {
    memory.skips_next_open.set_value(true);
    let had_starting_style = panel.has_attribute(STARTING_STYLE);
    let _ = panel.remove_attribute(STARTING_STYLE);
    collapsible.change_open(true);
    let is_open = collapsible.is_open;
    let hide_again = move || {
        let opened = is_open.try_get_untracked().unwrap_or(true);
        if opened {
            return;
        }
        let _ = memory.skips_next_open.try_set_value(false);
        if had_starting_style {
            let _ = panel.set_attribute(STARTING_STYLE, "");
        }
        let _ = panel.set_attribute(HIDDEN, UNTIL_FOUND);
    };
    let decide = move || {
        let _ = timers.decision.try_set_value(None);
        let opened = is_open.try_get_untracked().unwrap_or(true);
        if opened {
            return;
        }
        let requested = request_animation_frame_with_handle(hide_again);
        if let Ok(handle) = requested {
            let _ = timers.frame.try_set_value(Some(handle));
        }
    };
    timers.clear_decision();
    let started = set_timeout_with_handle(decide, Duration::ZERO);
    if let Ok(handle) = started {
        let _ = timers.decision.try_set_value(Some(handle));
    }
}

/// How the panel moves, read from its computed style.
fn motion_of(panel: &HtmlElement, suppresses_animation: bool) -> PanelMotion {
    let Some(window) = web_sys::window() else {
        return PanelMotion::None;
    };
    let Ok(Some(computed)) = window.get_computed_style(panel) else {
        return PanelMotion::None;
    };
    let animation_name = computed
        .get_property_value(ANIMATION_NAME)
        .unwrap_or_default();
    let animation_duration = computed
        .get_property_value(ANIMATION_DURATION)
        .unwrap_or_default();
    let transition_duration = computed
        .get_property_value(TRANSITION_DURATION)
        .unwrap_or_default();
    let style = PanelMotionStyle {
        animation_name: &animation_name,
        animation_duration: &animation_duration,
        transition_duration: &transition_duration,
    };
    panel_motion_of(style, suppresses_animation)
}

/// The panel's scroll size, as `getDimensions` measures it.
fn size_of(panel: &HtmlElement) -> PanelSize {
    PanelSize {
        height: panel.scroll_height(),
        width: panel.scroll_width(),
    }
}

/// Sets an inline style property, and returns what puts back the earlier
/// value and priority.
fn set_temporary_style(panel: &HtmlElement, property: &'static str, value: &str) -> Restore {
    let style = panel.style();
    let previous_value = style.get_property_value(property).unwrap_or_default();
    let previous_priority = style.get_property_priority(property);
    let _ = style.set_property(property, value);
    Box::new(move || {
        let is_unset = previous_value.is_empty();
        if is_unset {
            let _ = style.remove_property(property);
            return;
        }
        let _ = style.set_property_with_priority(property, &previous_value, &previous_priority);
    })
}

/// Resets the alignments that skew a measure of the scroll size until the
/// next frame, and returns what puts them back at once.
fn reset_layout_styles(panel: &HtmlElement) -> Restore {
    let style = panel.style();
    let mut originals = Vec::new();
    for property in LAYOUT_PROPERTIES {
        let value = style.get_property_value(property).unwrap_or_default();
        originals.push((property, value));
        let _ = style.set_property_with_priority(property, INITIAL, IMPORTANT);
    }
    // A cell, not a stored value: the effect that made this change disposes
    // its stored values before it runs again, and this restore runs then.
    let restored = Rc::new(Cell::new(false));
    let restore = move || {
        let has_restored = restored.replace(true);
        if has_restored {
            return;
        }
        for (property, value) in &originals {
            let is_unset = value.is_empty();
            if is_unset {
                let _ = style.remove_property(property);
                continue;
            }
            let _ = style.set_property(property, value);
        }
    };
    let shared = Rc::new(restore);
    let on_frame = Rc::clone(&shared);
    let frame = request_animation_frame_with_handle(move || on_frame());
    Box::new(move || {
        if let Ok(handle) = frame {
            handle.cancel();
        }
        shared();
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// Whether the root `probe` sees is open.
    fn is_open_seen(probe: OwnerProbe) -> Option<bool> {
        let seen = probe.read::<CollapsibleContext>();
        seen.map(|collapsible| collapsible.is_open.get_untracked())
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <Collapsible default_open=true>{first.keep()}</Collapsible>
            <Collapsible>{second.keep()}</Collapsible>
            {after.keep()}
        };
        assert_eq!(is_open_seen(first), Some(true));
        assert_eq!(is_open_seen(second), Some(false));
        assert_eq!(is_open_seen(after), None);
    }
}
