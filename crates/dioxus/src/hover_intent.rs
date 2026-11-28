//! Hover intent for Dioxus: a popup opens when the pointer enters or rests
//! on one of its triggers and closes when the pointer leaves, with the safe
//! polygon between trigger and popup, as Base UI 1.9.0's hover hooks run
//! it. `ndekoui_core::hover_intent` decides in Rust. A page script hands it
//! the pointer events of the triggers and of the popup, runs its timers
//! and changes the page, since Dioxus desktop and mobile run Rust outside
//! the webview.
//!
//! ```ignore
//! let open = use_signal(|| false);
//! let active_trigger = use_signal(|| None);
//! let hover = use_hover_intent(HoverOptions {
//!     settings: HoverSettings {
//!         mouse_only: true,
//!         rest_ms: 600,
//!         safe_polygon: true,
//!         ..HoverSettings::default()
//!     },
//!     ..HoverOptions::new(open, active_trigger, on_open, on_close)
//! });
//! // Each trigger, once mounted, and when it leaves:
//! hover.add_trigger(id, anchor);
//! hover.remove_trigger(id);
//! // The part that draws the positioner, once mounted, and when it leaves:
//! hover.set_popup(Some(&anchored));
//! hover.set_popup(None);
//! // The root, each time the popup opens or closes, whatever the reason:
//! hover.opened(OpenedWith::Hover);
//! hover.closed(true);
//! ```
//!
//! `on_open` and `on_close` change `open` and `trigger` and call
//! [`Hover::opened`] or [`Hover::closed`] before they return, as Base UI's
//! store tells its hover hooks while it changes. The triggers are the
//! anchors of the popup's positioner, found by their marks.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::dismiss::PointerKind;
use ndekoui_core::hover_intent::{
    BlockScope, HAS_POPUP_SELECTOR, HoverAction, HoverIntent, HoverTimer, INTERACTIVE_SELECTOR,
    PolygonMove, PopupState, ROOT_OWNER_SELECTOR, TRIGGER_DISABLED_ATTRIBUTE, TriggerLeave,
};
pub use ndekoui_core::hover_intent::{HoverSettings, OpenedWith, TriggerId};
use ndekoui_core::position::{PhysicalSide, Rect, Side};
use serde::{Deserialize, Serialize};

use crate::position::{Anchor, AnchorPosition, RectMessage};

/// The page side of one popup's hover.
const SCRIPT: &str = include_str!("hover.js");

/// What the hover of one popup reads and calls. The settings and the
/// switches are read from the latest render, the signals and callbacks
/// when an event arrives.
#[derive(Clone, Copy, PartialEq)]
pub struct HoverOptions {
    /// Whether hover opens and closes the popup.
    pub enabled: bool,
    /// How hover opens and closes it.
    pub settings: HoverSettings,
    /// The popup is open, as the root holds it.
    pub open: Signal<bool>,
    /// The trigger the popup belongs to: set when it opens, kept until its
    /// exit animation ends.
    pub trigger: Signal<Option<TriggerId>>,
    /// Opens the popup on a trigger, for a hover (`trigger-hover`).
    pub on_open: Callback<TriggerId>,
    /// Closes the popup, for a hover (`trigger-hover`). A tree tells its
    /// popups here that one closed.
    pub on_close: Callback<()>,
    /// Whether the popup plays its exit animation (`isClosing`).
    pub is_closing: Option<Callback<(), bool>>,
    /// Whether a hover may open the popup now (`shouldOpen`).
    pub should_open: Option<Callback<(), bool>>,
    /// The element a pointer block covers (the safe polygon's `getScope`):
    /// the trigger's closest ancestor this selector matches, when there is
    /// one. The page's body otherwise.
    pub scope: Option<&'static str>,
    /// The hover of the popup this one is nested in: the popup's own block
    /// takes the pointer back from that popup and covers it.
    pub parent: Option<Hover>,
    /// The positioner of the popup this one is nested in, for a parent
    /// without a hover of its own, such as a root menu opened by a press:
    /// the popup's own block covers it too. `parent` wins when it has a
    /// popup.
    pub parent_popup: Option<AnchorPosition>,
    /// Whether a popup nested in this one is open (Base UI's floating
    /// tree).
    pub has_open_child: Option<Callback<(), bool>>,
    /// Whether the popup's tree keeps it open as the pointer leaves it,
    /// asked first: while its parent has an open child (the tree then
    /// closes it once that ends), or when the pointer goes into a popup
    /// nested in it.
    pub keeps_on_leave: Option<Callback<PopupLeave, bool>>,
    /// The first pointer move over a trigger counts as entering it (Base
    /// UI's `move`), once each time hover is enabled.
    pub move_opens: bool,
    /// A `mouseout` from a trigger cancels a pending open (Base UI's
    /// `guardStaleOpen`).
    pub guard_stale_open: bool,
    /// The settings when an event arrives, for the trigger the pointer
    /// entered last (else the popup's trigger), in place of `settings`: a
    /// tooltip reads the delays of the trigger under the pointer.
    pub settings_of: Option<Callback<Option<TriggerId>, HoverSettings>>,
}

impl HoverOptions {
    /// Options for a popup open while `open` holds, on the trigger
    /// `trigger` names, that open and close through these callbacks.
    pub fn new(
        open: Signal<bool>,
        trigger: Signal<Option<TriggerId>>,
        on_open: Callback<TriggerId>,
        on_close: Callback<()>,
    ) -> Self {
        Self {
            enabled: true,
            settings: HoverSettings::default(),
            open,
            trigger,
            on_open,
            on_close,
            is_closing: None,
            should_open: None,
            scope: None,
            parent: None,
            parent_popup: None,
            has_open_child: None,
            keeps_on_leave: None,
            move_opens: false,
            guard_stale_open: false,
            settings_of: None,
        }
    }
}

/// The mark of a popup's positioner, as a tree keeps it to tell where the
/// pointer went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PopupMark(u64);

/// Where the pointer went as it left the popup, for a tree that may keep
/// the popup open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupLeave {
    onto: Vec<u64>,
}

impl PopupLeave {
    /// Whether the pointer went into the popup with this mark, such as a
    /// popup nested in this one.
    pub fn is_onto(&self, popup: PopupMark) -> bool {
        self.onto.contains(&popup.0)
    }
}

/// The hover state of one popup, and the page script that runs it.
struct HoverState {
    intent: HoverIntent,
    /// Each trigger and the number of its anchor's mark.
    triggers: Vec<(TriggerId, u64)>,
    script: Option<Eval>,
    /// Counts each start and stop of a timer, so the end of one Rust
    /// stopped is dropped.
    generations: [u64; 3],
    running: [bool; 3],
    was_enabled: bool,
    /// The popup the hover last followed.
    followed_popup: Option<u64>,
    /// The trigger the pointer entered last.
    entered: Option<TriggerId>,
}

impl HoverState {
    fn new(is_enabled: bool) -> Self {
        Self {
            intent: HoverIntent::new(),
            triggers: Vec::new(),
            script: None,
            generations: [0; 3],
            running: [false; 3],
            was_enabled: is_enabled,
            followed_popup: None,
            entered: None,
        }
    }
}

/// The hover of one popup: hand it the triggers and the positioner as they
/// mount, and tell it when the popup opens or closes.
#[derive(Clone, Copy, PartialEq)]
pub struct Hover {
    options: CopyValue<HoverOptions>,
    state: CopyValue<HoverState>,
    /// The number of the positioner's mark, while it is mounted.
    popup: Signal<Option<u64>>,
}

/// Starts the hover of one popup. Call it in the part that holds the
/// popup's state, such as its root.
pub fn use_hover_intent(options: HoverOptions) -> Hover {
    let mut latest = use_hook(|| CopyValue::new(options));
    latest.set(options);
    let state = use_hook(|| CopyValue::new(HoverState::new(options.enabled)));
    let popup = use_signal(|| None);
    let hover = Hover {
        options: latest,
        state,
        popup,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || hover.start());
    let enabled = options.enabled;
    let follow = use_reactive((&enabled,), move |(enabled,)| hover.follow_popup(enabled));
    use_effect(follow);
    use_drop(move || hover.close());
    hover
}

impl Hover {
    /// A trigger mounted: the element `anchor` marks.
    pub fn add_trigger(&self, id: TriggerId, anchor: Anchor) {
        let entry = (id, anchor.number());
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        state.triggers.push(entry);
        drop(state);
        self.send_triggers();
    }

    /// A trigger left the page.
    pub fn remove_trigger(&self, id: TriggerId) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        drop(state);
        self.send_triggers();
    }

    /// The popup's positioner mounted, or left the page with `None`.
    pub fn set_popup(&self, positioner: Option<&AnchorPosition>) {
        let mark = positioner.map(AnchorPosition::number);
        let mut popup = self.popup;
        let Ok(current) = popup.try_peek() else {
            return;
        };
        let is_same = *current == mark;
        drop(current);
        if is_same {
            return;
        }
        if let Ok(mut held) = popup.try_write() {
            *held = mark;
        }
    }

    /// The mark of the popup's positioner, while it is mounted.
    pub fn popup_mark(&self) -> Option<PopupMark> {
        let popup = self.popup.try_peek().ok()?;
        let mark = (*popup)?;
        Some(PopupMark(mark))
    }

    /// The popup opened, or opened again while open, whatever the reason.
    pub fn opened(&self, with: OpenedWith) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.intent.opened(with);
        }
    }

    /// The popup closed: `by_hover` when a hover closed it.
    pub fn closed(&self, by_hover: bool) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = state.intent.closed(by_hover);
        drop(state);
        self.run(actions);
    }

    /// Starts the page script, once, with what the hover holds so far.
    fn start(self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let has_script = state.script.is_some();
        drop(state);
        if has_script {
            return;
        }
        let script = document::eval(SCRIPT);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.script = Some(script);
        }
        spawn(listen(self, script));
        let selectors = Selectors {
            interactive: INTERACTIVE_SELECTOR,
            has_popup: HAS_POPUP_SELECTOR,
            trigger_disabled: TRIGGER_DISABLED_ATTRIBUTE,
            root_owner: ROOT_OWNER_SELECTOR,
        };
        self.send(&PageMessage::Setup { selectors });
        self.send_triggers();
        let popup = self.popup.try_peek().ok().and_then(|popup| *popup);
        self.send(&PageMessage::Popup { mark: popup });
    }

    fn close(self) {
        self.send(&PageMessage::Close);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.script = None;
        }
    }

    fn send(self, message: &PageMessage) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let Some(script) = state.script else {
            return;
        };
        drop(state);
        let _ = script.send(message);
    }

    fn send_triggers(self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let triggers = state.triggers.clone();
        drop(state);
        self.send(&PageMessage::Triggers { triggers });
    }

    fn latest_options(self) -> Option<HoverOptions> {
        let options = self.options.try_peek().ok()?;
        Some(*options)
    }

    /// Follows what Base UI's floating hover effects follow: the open
    /// state, the trigger and the popup, read here so the effect runs
    /// again when they change.
    fn follow_popup(self, enabled: bool) {
        let Some(options) = self.latest_options() else {
            return;
        };
        let _ = options.open.read();
        let _ = options.trigger.read();
        let popup = *self.popup.read();
        self.follow_enabled(enabled);
        self.follow_positioner(popup);
        self.decide(|intent, settings, popup| {
            let blocks = settings.block_pointer_events && enabled;
            let settings = HoverSettings {
                block_pointer_events: blocks,
                ..settings
            };
            intent.popup_shown(settings, popup)
        });
    }

    /// Arms the triggers again when hover is enabled again, for
    /// `move_opens`.
    fn follow_enabled(self, enabled: bool) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let was_enabled = std::mem::replace(&mut state.was_enabled, enabled);
        drop(state);
        let is_enabled_again = !was_enabled && enabled;
        if is_enabled_again {
            self.send(&PageMessage::Arm);
        }
    }

    fn follow_positioner(self, popup: Option<u64>) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let previous = std::mem::replace(&mut state.followed_popup, popup);
        drop(state);
        if previous == popup {
            return;
        }
        self.send(&PageMessage::Popup { mark: popup });
        if popup.is_some() {
            return;
        }
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = state.intent.popup_removed();
        drop(state);
        self.run(actions);
    }

    fn popup_state(self, options: &HoverOptions) -> Option<PopupState> {
        let is_open = *options.open.try_peek().ok()?;
        let trigger = *options.trigger.try_peek().ok()?;
        let is_mounted = self.popup.try_peek().ok()?.is_some();
        let is_closing = options.is_closing.is_some_and(|closing| closing.call(()));
        let has_open_child = options
            .has_open_child
            .is_some_and(|has_open_child| has_open_child.call(()));
        Some(PopupState {
            is_open,
            trigger,
            is_closing,
            is_mounted,
            has_open_child,
        })
    }

    /// Hands an event to the intent, then takes the steps it answers with.
    fn decide(
        self,
        decide: impl FnOnce(&mut HoverIntent, HoverSettings, PopupState) -> Vec<HoverAction>,
    ) {
        let Some(options) = self.latest_options() else {
            return;
        };
        let Some(popup) = self.popup_state(&options) else {
            return;
        };
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let entered = state.entered;
        drop(state);
        let settings = settings_now(&options, entered, popup.trigger);
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = decide(&mut state.intent, settings, popup);
        drop(state);
        self.run(actions);
    }

    /// Takes the steps one at a time, holding nothing while the popup
    /// opens or closes, since that calls back into the hover.
    fn run(self, actions: Vec<HoverAction>) {
        for action in actions {
            match action {
                HoverAction::Open(trigger) => self.open(trigger),
                HoverAction::Close => self.close_popup(),
                HoverAction::StartTimer(timer, delay) => self.start_timer(timer, delay),
                HoverAction::ClearTimer(timer) => self.clear_timer(timer),
                HoverAction::FollowPointer => self.follow_pointer(),
                HoverAction::StopFollowingPointer => self.send(&PageMessage::Unfollow),
                HoverAction::BlockPointerEvents(trigger, scope) => {
                    self.block_pointer(trigger, scope);
                }
                HoverAction::UnblockPointerEvents => self.send(&PageMessage::Unblock),
            }
        }
    }

    fn open(self, trigger: TriggerId) {
        let Some(options) = self.latest_options() else {
            return;
        };
        let should_open = options.should_open;
        let may_open = should_open.is_none_or(|should_open| should_open.call(()));
        if may_open {
            options.on_open.call(trigger);
        }
    }

    fn close_popup(self) {
        let Some(options) = self.latest_options() else {
            return;
        };
        options.on_close.call(());
    }

    fn start_timer(self, timer: HoverTimer, delay: u32) {
        let slot = slot_of(timer);
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.generations[slot] += 1;
        state.running[slot] = true;
        let generation = state.generations[slot];
        drop(state);
        let timer = TimerName::from(timer);
        self.send(&PageMessage::Timer {
            timer,
            ms: delay,
            generation,
        });
    }

    fn clear_timer(self, timer: HoverTimer) {
        let slot = slot_of(timer);
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.generations[slot] += 1;
        let was_running = std::mem::replace(&mut state.running[slot], false);
        drop(state);
        if was_running {
            let timer = TimerName::from(timer);
            self.send(&PageMessage::Clear { timer });
        }
    }

    fn timer_ended(self, timer: HoverTimer, generation: u64) {
        let slot = slot_of(timer);
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let is_current = state.generations[slot] == generation;
        if !is_current {
            return;
        }
        state.running[slot] = false;
        drop(state);
        self.decide(|intent, settings, popup| intent.timer_ended(timer, settings, popup));
    }

    fn follow_pointer(self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let trigger = state.intent.polygon_trigger();
        drop(state);
        self.send(&PageMessage::Follow { trigger });
    }

    fn block_pointer(self, trigger: TriggerId, scope: BlockScope) {
        let Some(options) = self.latest_options() else {
            return;
        };
        let tree = scope == BlockScope::Tree;
        let parent = parent_popup_of(&options, scope);
        self.send(&PageMessage::Block {
            trigger,
            tree,
            scope: options.scope,
            parent,
        });
    }

    fn polygon_trigger(self) -> Option<TriggerId> {
        let state = self.state.try_peek().ok()?;
        state.intent.polygon_trigger()
    }

    /// An event of the page script.
    fn handle(self, event: ScriptEvent) {
        if let ScriptEvent::Timer { timer, generation } = event {
            let timer = HoverTimer::from(timer);
            self.timer_ended(timer, generation);
            return;
        }
        let Some(options) = self.latest_options() else {
            return;
        };
        if !options.enabled {
            return;
        }
        match event {
            ScriptEvent::Pointer { pointer_type } => self.pointer_seen(&pointer_type),
            ScriptEvent::Enter { trigger } => self.trigger_entered(trigger),
            ScriptEvent::Move {
                trigger,
                movement_x,
                movement_y,
                first,
            } => {
                let moves_in = options.move_opens && first;
                if moves_in {
                    self.trigger_entered(trigger);
                }
                self.decide(|intent, settings, popup| {
                    intent.trigger_moved(trigger, movement_x, movement_y, settings, popup)
                });
            }
            ScriptEvent::Leave { trigger, pointer } => {
                self.trigger_left(trigger, &options, &pointer)
            }
            ScriptEvent::Out => {
                if options.guard_stale_open {
                    self.trigger_mouse_out();
                }
            }
            ScriptEvent::PopupEnter => self.popup_entered(),
            ScriptEvent::PopupLeave {
                pointer,
                onto_popups,
            } => self.popup_left(&options, &pointer, onto_popups),
            ScriptEvent::Press {
                opens_another_popup,
            } => self.popup_pressed(opens_another_popup),
            ScriptEvent::Follow { pointer } => self.pointer_moved(&pointer),
            ScriptEvent::Timer { .. } => {}
        }
    }

    fn pointer_seen(self, pointer_type: &str) {
        let pointer = PointerKind::of_pointer_type(pointer_type);
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.intent.pointer_seen(pointer);
        }
    }

    fn trigger_entered(self, trigger: TriggerId) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.entered = Some(trigger);
        }
        self.decide(|intent, settings, popup| intent.trigger_entered(trigger, settings, popup));
    }

    fn trigger_left(self, trigger: TriggerId, options: &HoverOptions, pointer: &PointerMessage) {
        let Ok(measured) = options.trigger.try_peek() else {
            return;
        };
        let measured = *measured;
        let side = pointer.side.as_ref().and_then(SideMessage::physical);
        let leave = TriggerLeave {
            onto_trigger: pointer.onto_enabled_trigger,
            onto_popup: pointer.onto_popup,
            side,
            moved: pointer.polygon_move(measured, true),
        };
        self.decide(|intent, settings, popup| intent.trigger_left(trigger, leave, settings, popup));
    }

    fn trigger_mouse_out(self) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = state.intent.trigger_mouse_out();
        drop(state);
        self.run(actions);
    }

    fn popup_entered(self) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = state.intent.popup_entered();
        drop(state);
        self.run(actions);
    }

    fn popup_left(self, options: &HoverOptions, pointer: &PointerMessage, onto: Vec<u64>) {
        let leave = PopupLeave { onto };
        let keeps_on_leave = options.keeps_on_leave;
        let is_kept = keeps_on_leave.is_some_and(|keeps| keeps.call(leave));
        if is_kept {
            return;
        }
        let measured = self.polygon_trigger();
        let moved = pointer.polygon_move(measured, true);
        let onto_trigger = pointer.onto_enabled_trigger;
        self.decide(|intent, settings, popup| {
            intent.popup_left(onto_trigger, moved, settings, popup)
        });
    }

    fn popup_pressed(self, opens_another_popup: bool) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.intent.popup_pressed(opens_another_popup);
        }
    }

    fn pointer_moved(self, pointer: &PointerMessage) {
        let measured = self.polygon_trigger();
        let Some(moved) = pointer.polygon_move(measured, false) else {
            return;
        };
        self.decide(|intent, settings, popup| intent.pointer_moved(moved, settings, popup));
    }
}

/// The popup a tree block covers: the parent's, for the popup's own block.
fn parent_popup_of(options: &HoverOptions, scope: BlockScope) -> Option<u64> {
    if scope == BlockScope::Page {
        return None;
    }
    let hover_popup = options.parent.and_then(|parent| parent.popup_mark());
    if let Some(mark) = hover_popup {
        return Some(mark.0);
    }
    let positioner = options.parent_popup?;
    Some(positioner.number())
}

fn slot_of(timer: HoverTimer) -> usize {
    match timer {
        HoverTimer::Change => 0,
        HoverTimer::Rest => 1,
        HoverTimer::Polygon => 2,
    }
}

/// Hands the hover each event of its page script, for as long as the
/// popup's root lives.
async fn listen(hover: Hover, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptEvent>().await;
        let event = match received {
            Ok(event) => event,
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        };
        hover.handle(event);
    }
}

/// A timer, as the script names it.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum TimerName {
    Change,
    Rest,
    Polygon,
}

impl From<HoverTimer> for TimerName {
    fn from(timer: HoverTimer) -> Self {
        match timer {
            HoverTimer::Change => Self::Change,
            HoverTimer::Rest => Self::Rest,
            HoverTimer::Polygon => Self::Polygon,
        }
    }
}

impl From<TimerName> for HoverTimer {
    fn from(timer: TimerName) -> Self {
        match timer {
            TimerName::Change => Self::Change,
            TimerName::Rest => Self::Rest,
            TimerName::Polygon => Self::Polygon,
        }
    }
}

/// The selectors the script matches, as the core holds them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Selectors {
    interactive: &'static str,
    has_popup: &'static str,
    trigger_disabled: &'static str,
    root_owner: &'static str,
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    /// The selectors to match, before anything else.
    Setup { selectors: Selectors },
    /// Each trigger and the number of its anchor's mark.
    Triggers { triggers: Vec<(TriggerId, u64)> },
    /// The number of the positioner's mark, while it is mounted.
    Popup { mark: Option<u64> },
    /// The next pointer move over each trigger counts as entering it.
    Arm,
    /// Start the timer, replacing a running one.
    Timer {
        timer: TimerName,
        ms: u32,
        generation: u64,
    },
    /// Stop the timer.
    Clear { timer: TimerName },
    /// Hand over each pointer move over the page, measured against this
    /// trigger.
    Follow { trigger: Option<TriggerId> },
    /// Stop handing them over.
    Unfollow,
    /// Keep the pointer off the scope, except on the trigger and the popup.
    Block {
        trigger: TriggerId,
        tree: bool,
        scope: Option<&'static str>,
        parent: Option<u64>,
    },
    /// Give the pointer back.
    Unblock,
    /// The popup's root is gone.
    Close,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum ScriptEvent {
    /// A pointer entered a trigger or pressed it.
    Pointer { pointer_type: String },
    /// The pointer entered a trigger.
    Enter { trigger: TriggerId },
    /// The pointer moved over a trigger: `first` for the first move since
    /// the trigger was armed.
    Move {
        trigger: TriggerId,
        movement_x: f64,
        movement_y: f64,
        first: bool,
    },
    /// The pointer left a trigger.
    Leave {
        trigger: TriggerId,
        pointer: PointerMessage,
    },
    /// The pointer left a trigger's subtree.
    Out,
    /// The pointer entered the popup.
    PopupEnter,
    /// The pointer left the popup, into the positioners `onto_popups`
    /// marks.
    PopupLeave {
        pointer: PointerMessage,
        onto_popups: Vec<u64>,
    },
    /// A press started inside the popup.
    Press { opens_another_popup: bool },
    /// The pointer moved over the page while the hover follows it.
    Follow { pointer: PointerMessage },
    /// A timer ended.
    Timer { timer: TimerName, generation: u64 },
}

/// A pointer event as the safe polygon reads it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PointerMessage {
    x: f64,
    y: f64,
    now: f64,
    over_popup: bool,
    onto_popup: bool,
    /// The triggers the event's target is in.
    over_triggers: Vec<TriggerId>,
    /// The pointer went onto a trigger of the popup that is not disabled.
    onto_enabled_trigger: bool,
    popup: Option<RectMessage>,
    side: Option<SideMessage>,
    triggers: Vec<(TriggerId, RectMessage)>,
}

impl PointerMessage {
    /// The event against the trigger `measured` and the popup, when both
    /// are in the page.
    fn polygon_move(&self, measured: Option<TriggerId>, is_leave: bool) -> Option<PolygonMove> {
        let measured = measured?;
        let popup = self.popup?;
        let found = self.triggers.iter().find(|(id, _)| *id == measured);
        let (_, trigger) = found?;
        Some(PolygonMove {
            x: self.x,
            y: self.y,
            is_leave,
            over_popup: self.over_popup,
            over_trigger: self.over_triggers.contains(&measured),
            onto_popup: self.onto_popup,
            trigger: Rect::from(*trigger),
            popup: Rect::from(popup),
            now: self.now,
        })
    }
}

/// The popup's `data-side` and whether its text runs right to left.
#[derive(Deserialize)]
struct SideMessage {
    name: String,
    rtl: bool,
}

impl SideMessage {
    /// The side of its anchor the popup was drawn on, on the screen, as
    /// floating-ui's `placement` names it.
    fn physical(&self) -> Option<PhysicalSide> {
        let side = Side::of_name(&self.name)?;
        Some(side.physical(self.rtl))
    }
}

/// The hover's settings when an event arrives: the popup's own reading
/// for the trigger the pointer entered last, else its trigger, when it
/// gives one.
fn settings_now(
    options: &HoverOptions,
    entered: Option<TriggerId>,
    active: Option<TriggerId>,
) -> HoverSettings {
    let Some(settings_of) = options.settings_of else {
        return options.settings;
    };
    let trigger = entered.or(active);
    settings_of.call(trigger)
}
