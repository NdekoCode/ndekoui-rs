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

const SCRIPT: &str = include_str!("hover.js");

#[derive(Clone, Copy, PartialEq)]
pub struct HoverOptions {
    pub enabled: bool,
    pub settings: HoverSettings,
    pub open: Signal<bool>,
    pub trigger: Signal<Option<TriggerId>>,
    pub on_open: Callback<TriggerId>,
    pub on_close: Callback<()>,
    pub is_closing: Option<Callback<(), bool>>,
    pub should_open: Option<Callback<(), bool>>,
    pub scope: Option<&'static str>,
    pub parent: Option<Hover>,
    pub parent_popup: Option<AnchorPosition>,
    pub has_open_child: Option<Callback<(), bool>>,
    pub keeps_on_leave: Option<Callback<PopupLeave, bool>>,
    pub move_opens: bool,
    pub guard_stale_open: bool,
    pub settings_of: Option<Callback<Option<TriggerId>, HoverSettings>>,
}

impl HoverOptions {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PopupMark(u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupLeave {
    onto: Vec<u64>,
}

impl PopupLeave {
    pub fn is_onto(&self, popup: PopupMark) -> bool {
        self.onto.contains(&popup.0)
    }
}

struct HoverState {
    intent: HoverIntent,
    triggers: Vec<(TriggerId, u64)>,
    script: Option<Eval>,
    generations: [u64; 3],
    running: [bool; 3],
    was_enabled: bool,
    followed_popup: Option<u64>,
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

#[derive(Clone, Copy, PartialEq)]
pub struct Hover {
    options: CopyValue<HoverOptions>,
    state: CopyValue<HoverState>,
    popup: Signal<Option<u64>>,
}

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
    use_effect(move || hover.start());
    let enabled = options.enabled;
    let follow = use_reactive((&enabled,), move |(enabled,)| hover.follow_popup(enabled));
    use_effect(follow);
    use_drop(move || hover.close());
    hover
}

impl Hover {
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

    pub fn remove_trigger(&self, id: TriggerId) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        state.triggers.retain(|(kept, _)| *kept != id);
        drop(state);
        self.send_triggers();
    }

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

    pub fn popup_mark(&self) -> Option<PopupMark> {
        let popup = self.popup.try_peek().ok()?;
        let mark = (*popup)?;
        Some(PopupMark(mark))
    }

    pub fn opened(&self, with: OpenedWith) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.intent.opened(with);
        }
    }

    pub fn forget_press(&self) {
        if let Ok(mut state) = self.state.try_write_unchecked() {
            state.intent.forget_press();
        }
    }

    pub fn closed(&self, by_hover: bool) {
        let Ok(mut state) = self.state.try_write_unchecked() else {
            return;
        };
        let actions = state.intent.closed(by_hover);
        drop(state);
        self.run(actions);
    }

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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Selectors {
    interactive: &'static str,
    has_popup: &'static str,
    trigger_disabled: &'static str,
    root_owner: &'static str,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    Setup {
        selectors: Selectors,
    },
    Triggers {
        triggers: Vec<(TriggerId, u64)>,
    },
    Popup {
        mark: Option<u64>,
    },
    Arm,
    Timer {
        timer: TimerName,
        ms: u32,
        generation: u64,
    },
    Clear {
        timer: TimerName,
    },
    Follow {
        trigger: Option<TriggerId>,
    },
    Unfollow,
    Block {
        trigger: TriggerId,
        tree: bool,
        scope: Option<&'static str>,
        parent: Option<u64>,
    },
    Unblock,
    Close,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum ScriptEvent {
    Pointer {
        pointer_type: String,
    },
    Enter {
        trigger: TriggerId,
    },
    Move {
        trigger: TriggerId,
        movement_x: f64,
        movement_y: f64,
        first: bool,
    },
    Leave {
        trigger: TriggerId,
        pointer: PointerMessage,
    },
    Out,
    PopupEnter,
    PopupLeave {
        pointer: PointerMessage,
        onto_popups: Vec<u64>,
    },
    Press {
        opens_another_popup: bool,
    },
    Follow {
        pointer: PointerMessage,
    },
    Timer {
        timer: TimerName,
        generation: u64,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PointerMessage {
    x: f64,
    y: f64,
    now: f64,
    over_popup: bool,
    onto_popup: bool,
    over_triggers: Vec<TriggerId>,
    onto_enabled_trigger: bool,
    popup: Option<RectMessage>,
    side: Option<SideMessage>,
    triggers: Vec<(TriggerId, RectMessage)>,
}

impl PointerMessage {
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

#[derive(Deserialize)]
struct SideMessage {
    name: String,
    rtl: bool,
}

impl SideMessage {
    fn physical(&self) -> Option<PhysicalSide> {
        let side = Side::of_name(&self.name)?;
        Some(side.physical(self.rtl))
    }
}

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
