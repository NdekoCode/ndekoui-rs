//! Escape and a press outside close a popup, for Dioxus, as Floating UI's
//! `useDismiss` decides inside Base UI 1.9.0. A script listens to the page
//! while the popup is open, since Dioxus desktop and mobile run Rust outside
//! the webview, and reports each event with what the page showed;
//! `ndekoui_core::dismiss` decides, in the order the events came.
//!
//! ```ignore
//! use_dismiss(DismissOptions {
//!     open: is_open(),
//!     popup_id: popup_in_page.then(|| popup_id.clone()),
//!     trigger_ids: vec![trigger_id.clone()],
//!     on_dismiss: Some(use_callback(move |dismissal: Dismissal| close(dismissal))),
//!     ..DismissOptions::new()
//! });
//! ```
//!
//! Escape closes the popup from wherever the focus is; pressed inside it,
//! the key goes no further, so a popup inside another closes alone. A press
//! outside closes it as it starts, in sloppy mode, or on the click that
//! ends it, in intentional mode. A press that starts inside and ends
//! outside, a press on a trigger or on a scrollbar, and a press on an
//! element added to the page by another script while a modal popup is open
//! close nothing.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::dismiss::{
    DismissTracker, OutsidePress, OutsidePressEvents, PointerKind, PressEnd, PressEnding,
    PressKind, PressMode, TOUCH_EXPIRY_MS, WEBKIT_COMPOSITION_END_MS,
};
use ndekoui_core::popup::{CloseEvent, OpenChangeReason, is_virtual_click};
use serde::{Deserialize, Serialize};

use crate::time::wait_ms;

/// The script that listens to the page for the popup.
const SCRIPT: &str = include_str!("dismiss.js");
/// Where the script takes the id of the popup's element.
const POPUP_SLOT: &str = "__POPUP__";
const POINTER_DOWN: &str = "pointerdown";
const MOUSE_DOWN: &str = "mousedown";
const ESCAPE: &str = "Escape";
const KEY: &str = "key";
const FOCUS: &str = "focus";
const POINTER: &str = "pointer";
const TOUCH: &str = "touch";
const MOUSE: &str = "mouse";

/// Which presses outside count, as a dialog's `outsidePress` filters them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutsidePressFilter {
    /// Only a press of the primary button or of a single finger counts.
    pub primary_only: bool,
    /// The ids of a modal popup's backdrops: when one is in the page, only a
    /// press on a backdrop, or on an element that holds the popup and is not
    /// a portal, counts.
    pub backdrop_ids: Option<Vec<String>>,
}

/// What a popup that closes on Escape and on a press outside says about
/// itself, each time its component renders.
#[derive(Clone, PartialEq)]
pub struct DismissOptions {
    /// Whether the popup is open: the part listens only while it is.
    pub open: bool,
    /// The id of the popup's element, once the element is in the page.
    pub popup_id: Option<String>,
    /// The ids of the popup's triggers: a press on one is not outside.
    pub trigger_ids: Vec<String>,
    /// The ids of the elements of the popup's tree, such as the popups
    /// opened from this one: a press in one is not outside, as Base UI's
    /// floating tree tells.
    pub tree_ids: Vec<String>,
    /// Whether Escape closes the popup, as Base UI's `escapeKey`: a dialog
    /// with another open above it leaves the key to that one.
    pub escape_key: bool,
    /// Whether a press outside may close the popup at all.
    pub outside_press: bool,
    /// The press mode for each pointer, as Base UI's `outsidePressEvent`.
    pub outside_press_events: OutsidePressEvents,
    /// The presses outside that count.
    pub filter: OutsidePressFilter,
    /// Runs when Escape or a press outside closes the popup.
    pub on_dismiss: Option<Callback<Dismissal>>,
}

impl DismissOptions {
    /// Base UI's defaults: closed, Escape and sloppy presses outside close.
    pub fn new() -> Self {
        Self {
            open: false,
            popup_id: None,
            trigger_ids: Vec::new(),
            tree_ids: Vec::new(),
            escape_key: true,
            outside_press: true,
            outside_press_events: OutsidePressEvents::all(PressMode::Sloppy),
            filter: OutsidePressFilter::default(),
            on_dismiss: None,
        }
    }
}

impl Default for DismissOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// What the event that closed a popup said about itself, as the page saw
/// it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseFacts {
    /// `key`, `focus`, `pointer`, `touch`, `mouse` or `other`.
    pub kind: String,
    /// Its click count, 0 for a click from a key or for another event.
    pub detail: i32,
    /// Its `pointerType`, empty when it has none.
    pub pointer_type: String,
}

impl CloseFacts {
    /// The event, as `ndekoui_core::popup::close_interaction` reads it.
    pub fn close_event(&self) -> CloseEvent<'_> {
        match self.kind.as_str() {
            KEY => CloseEvent::Key,
            FOCUS => CloseEvent::Focus,
            POINTER => {
                let is_virtual = is_virtual_click(self.detail, &self.pointer_type);
                CloseEvent::Pointer {
                    pointer_type: &self.pointer_type,
                    is_virtual,
                }
            }
            TOUCH => CloseEvent::Touch,
            MOUSE => CloseEvent::Mouse {
                detail: self.detail,
            },
            _ => CloseEvent::Other,
        }
    }
}

/// Why the popup closed, and the event that closed it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dismissal {
    /// Escape or a press outside.
    pub reason: OpenChangeReason,
    /// The event.
    pub event: CloseFacts,
}

/// What the script sends when the options change.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageOptions {
    trigger_ids: Vec<String>,
    tree_ids: Vec<String>,
    escape_key: bool,
    outside_press: bool,
    filter: OutsidePressFilter,
}

/// What the page saw of a press, once it reached its target.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PressFacts {
    is_inside: bool,
    is_on_trigger: bool,
    is_on_scrollbar: bool,
    detail: i32,
    pointer_type: String,
    is_allowed: bool,
}

/// What the script reports, in the order the page saw it.
#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum ScriptMessage {
    Escape {
        is_composing: bool,
        event: CloseFacts,
    },
    CompositionStart,
    CompositionEnd {
        is_web_kit: bool,
    },
    PointerCaptured {
        button: i16,
        pointer_type: String,
    },
    MouseCaptured,
    ClickCaptured,
    Check {
        kind: String,
        facts: PressFacts,
        event: CloseFacts,
    },
    StartedInside {
        button: i16,
    },
    InsidePrevented,
    PressEnded {
        is_cancel: bool,
        is_inside: bool,
        is_allowed: bool,
    },
    TouchCaptured,
    TouchStart {
        x: f64,
        y: f64,
        is_inside: bool,
    },
    TouchMove {
        x: f64,
        y: f64,
        is_inside: bool,
        facts: PressFacts,
        event: CloseFacts,
    },
    TouchEnd {
        is_inside: bool,
        facts: PressFacts,
        event: CloseFacts,
    },
}

/// The press state and the script of one popup, shared by its handlers.
#[derive(Clone, Copy)]
struct Dismiss {
    tracker: CopyValue<DismissTracker>,
    options: CopyValue<DismissOptions>,
    script: CopyValue<Option<Eval>>,
    /// The popup the script follows.
    followed: CopyValue<Option<String>>,
    /// Whether the mousedown under way is checked.
    mouse_checks: CopyValue<bool>,
}

/// Closes the popup that `options` describe on Escape and on a press
/// outside, while it is open and its element is in the page.
pub fn use_dismiss(options: DismissOptions) {
    let tracker = use_hook(|| CopyValue::new(DismissTracker::new()));
    let mut latest = use_hook(|| CopyValue::new(options.clone()));
    latest.set(options.clone());
    let script = use_hook(|| CopyValue::new(None));
    let followed = use_hook(|| CopyValue::new(None));
    let mouse_checks = use_hook(|| CopyValue::new(false));
    let dismiss = Dismiss {
        tracker,
        options: latest,
        script,
        followed,
        mouse_checks,
    };
    let session = session_of(&options);
    let page = page_options_of(&options);
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&session, &page), move |(session, page)| {
        dismiss.follow(session, page);
    });
    use_effect(follow);
    use_drop(move || dismiss.stop());
}

/// The popup to follow: its id while it is open and in the page.
fn session_of(options: &DismissOptions) -> Option<String> {
    if !options.open {
        return None;
    }
    options.popup_id.clone()
}

fn page_options_of(options: &DismissOptions) -> PageOptions {
    PageOptions {
        trigger_ids: options.trigger_ids.clone(),
        tree_ids: options.tree_ids.clone(),
        escape_key: options.escape_key,
        outside_press: options.outside_press,
        filter: options.filter.clone(),
    }
}

impl Dismiss {
    fn follow(self, session: Option<String>, page: PageOptions) {
        let current = self.followed.peek().clone();
        let is_same = current == session;
        if is_same {
            self.send(&page);
            return;
        }
        self.stop();
        let Some(popup_id) = session else {
            return;
        };
        self.start(&popup_id, &page);
    }

    fn start(self, popup_id: &str, page: &PageOptions) {
        let source = SCRIPT.replace(POPUP_SLOT, popup_id);
        let script = document::eval(&source);
        let _ = script.send(page);
        let mut stored = self.script;
        stored.set(Some(script));
        let mut followed = self.followed;
        followed.set(Some(popup_id.to_string()));
        spawn(listen(self, script));
    }

    fn send(self, page: &PageOptions) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(page);
    }

    /// Ends the script and forgets the press under way. The part may be
    /// gone already, as it is when its component is dropped.
    fn stop(self) {
        let script = take_value(self.script);
        if let Some(Some(script)) = script {
            // `null` tells the script to remove its listeners and end.
            let _ = script.send(());
        }
        let _ = take_value(self.followed);
        let _ = take_value(self.mouse_checks);
        let mut tracker = self.tracker;
        let Ok(mut tracker) = tracker.try_write() else {
            return;
        };
        tracker.close();
    }

    fn events(self) -> OutsidePressEvents {
        self.options.peek().outside_press_events
    }

    fn dismiss(self, reason: OpenChangeReason, event: CloseFacts) {
        let on_dismiss = self.options.peek().on_dismiss;
        let Some(on_dismiss) = on_dismiss else {
            return;
        };
        let dismissal = Dismissal { reason, event };
        on_dismiss.call(dismissal);
    }

    fn receive(self, message: ScriptMessage) {
        let mut tracker = self.tracker;
        let events = self.events();
        match message {
            ScriptMessage::Escape {
                is_composing,
                event,
            } => self.escape(is_composing, event),
            ScriptMessage::CompositionStart => tracker.write().composition_started(),
            ScriptMessage::CompositionEnd { is_web_kit } => self.composition_ended(is_web_kit),
            ScriptMessage::PointerCaptured {
                button,
                pointer_type,
            } => {
                let pointer = PointerKind::of_pointer_type(&pointer_type);
                tracker.write().pointer_captured(button, pointer);
            }
            ScriptMessage::MouseCaptured => {
                let checks = tracker.write().mouse_captured();
                let mut mouse_checks = self.mouse_checks;
                mouse_checks.set(checks);
            }
            ScriptMessage::ClickCaptured => tracker.write().click_captured(),
            ScriptMessage::Check { kind, facts, event } => self.check_press(&kind, facts, event),
            ScriptMessage::StartedInside { button } => {
                tracker.write().press_started_inside(button);
            }
            ScriptMessage::InsidePrevented => tracker.write().inside_press_prevented(),
            ScriptMessage::PressEnded {
                is_cancel,
                is_inside,
                is_allowed,
            } => {
                let ending = PressEnding {
                    is_cancel,
                    is_inside,
                    is_allowed,
                };
                let ended = tracker.write().press_ended(ending, events);
                self.after_press(ended);
            }
            ScriptMessage::TouchCaptured => tracker.write().touch_captured(),
            ScriptMessage::TouchStart { x, y, is_inside } => {
                let expiry = tracker.write().touch_started(x, y, is_inside, events);
                self.expire_touch(expiry);
            }
            ScriptMessage::TouchMove {
                x,
                y,
                is_inside,
                facts,
                event,
            } => {
                let checks = tracker.write().touch_moved(x, y, is_inside, events);
                if checks {
                    self.check(PressKind::TouchMove, facts, event);
                }
            }
            ScriptMessage::TouchEnd {
                is_inside,
                facts,
                event,
            } => {
                let checks = tracker.write().touch_ended(is_inside, events);
                if checks {
                    self.check(PressKind::TouchEnd, facts, event);
                }
            }
        }
    }

    fn escape(self, is_composing: bool, event: CloseFacts) {
        let listens = self.options.peek().escape_key;
        let closes = self
            .tracker
            .peek()
            .escape_closes(ESCAPE, is_composing, listens);
        if closes {
            self.dismiss(OpenChangeReason::EscapeKey, event);
        }
    }

    fn composition_ended(self, is_web_kit: bool) {
        let mut tracker = self.tracker;
        let composition = tracker.write().composition_ended();
        let wait = composition_wait(is_web_kit);
        spawn(async move {
            wait_ms(wait).await;
            update_tracker(tracker, |tracker| tracker.composition_settled(composition));
        });
    }

    /// A press checked once it reached its target: a mousedown counts only
    /// when the tracker asked for it as the page first saw it.
    fn check_press(self, kind: &str, facts: PressFacts, event: CloseFacts) {
        let press = match kind {
            POINTER_DOWN => PressKind::PointerDown,
            MOUSE_DOWN => {
                let checks = *self.mouse_checks.peek();
                if !checks {
                    return;
                }
                PressKind::MouseDown
            }
            _ => PressKind::Click,
        };
        self.check(press, facts, event);
    }

    fn check(self, kind: PressKind, facts: PressFacts, event: CloseFacts) {
        let is_virtual = is_virtual_click(facts.detail, &facts.pointer_type);
        let press = OutsidePress {
            kind,
            is_inside: facts.is_inside,
            is_on_trigger: facts.is_on_trigger,
            is_on_scrollbar: facts.is_on_scrollbar,
            detail: facts.detail,
            is_virtual,
            is_allowed: facts.is_allowed,
        };
        let events = self.events();
        let mut tracker = self.tracker;
        let closes = tracker.write().closes(press, events);
        if closes {
            self.dismiss(OpenChangeReason::OutsidePress, event);
        }
    }

    /// Lets a click through again a task after a press the popup cancelled.
    fn after_press(self, ended: PressEnd) {
        let PressEnd::SuppressBriefly(suppression) = ended else {
            return;
        };
        let tracker = self.tracker;
        spawn(async move {
            wait_ms(0).await;
            update_tracker(tracker, |tracker| {
                tracker.brief_suppression_over(suppression)
            });
        });
    }

    fn expire_touch(self, expiry: Option<u32>) {
        let Some(touch) = expiry else {
            return;
        };
        let tracker = self.tracker;
        let wait = TOUCH_EXPIRY_MS.unsigned_abs();
        spawn(async move {
            wait_ms(wait.into()).await;
            update_tracker(tracker, |tracker| tracker.touch_expired(touch));
        });
    }
}

/// Takes the value out of `value`, leaving its default, unless the part is
/// gone.
fn take_value<T: Default + 'static>(mut value: CopyValue<T>) -> Option<T> {
    let Ok(mut stored) = value.try_write() else {
        return None;
    };
    let taken = std::mem::take(&mut *stored);
    Some(taken)
}

/// Runs `change` on the tracker, unless the part is gone.
fn update_tracker(
    mut tracker: CopyValue<DismissTracker>,
    change: impl FnOnce(&mut DismissTracker),
) {
    let Ok(mut tracker) = tracker.try_write() else {
        return;
    };
    change(&mut tracker);
}

/// How long the end of a composition takes to settle: WebKit sends it
/// before the key that ends it.
fn composition_wait(is_web_kit: bool) -> u64 {
    if is_web_kit {
        let wait = WEBKIT_COMPOSITION_END_MS.unsigned_abs();
        return wait.into();
    }
    0
}

/// Reads the script's reports for as long as the popup is followed.
async fn listen(dismiss: Dismiss, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(message) => dismiss.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}
