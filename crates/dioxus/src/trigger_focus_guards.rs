//! The two hidden guards around a popup's trigger while the popup is open,
//! as Base UI 1.9.0's `useTriggerFocusGuards` for Menu and Popover.
//!
//! ```ignore
//! let guards = use_trigger_focus_guards(TriggerFocusGuardsOptions {
//!     open: is_open,
//!     trigger_id,
//!     positioner_id,
//!     popup_id,
//!     on_close: use_callback(move |()| close_for_focus_out()),
//! });
//! rsx! {
//!     if is_open {
//!         FocusGuard { id: guards.before_id() }
//!     }
//!     button { "Open" }
//!     if is_open {
//!         FocusGuard { id: guards.after_id() }
//!     }
//! }
//! ```
//!
//! The Tab key reaching a guard from outside the popup closes the popup
//! and moves on to the element beside the trigger. Tab pressed on the
//! trigger itself enters the popup through its first guard instead. The
//! popup's focus trap takes `after_id()` as its `next_focusable_id` and
//! `before_id()` among its `inside_ids`. A script listens to the page while
//! the popup is open, so the focus moves in the same frame as Base UI.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::tabbable::CANDIDATE_SELECTOR;
use serde::{Deserialize, Serialize};

use crate::id::use_id;

/// The script that listens to the guards.
const SCRIPT: &str = include_str!("trigger_focus_guards.js");

/// What a trigger's guards follow.
#[derive(Clone, PartialEq)]
pub struct TriggerFocusGuardsOptions {
    /// Whether the popup is open: the guards are drawn and listened to
    /// while it is.
    pub open: bool,
    /// The id of the trigger, the anchor of the Tab order once a guard has
    /// left the page.
    pub trigger_id: Option<String>,
    /// The id of the popup's positioner: the Tab key never lands inside it
    /// from a guard.
    pub positioner_id: Option<String>,
    /// The id of the popup's element, whose first guard takes the focus
    /// when Tab leaves the trigger forward.
    pub popup_id: Option<String>,
    /// Closes the popup for the focus leaving it, with
    /// `OpenChangeReason::FocusOut`.
    pub on_close: Callback<()>,
}

/// What the script reads.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageOptions {
    before_id: String,
    after_id: String,
    trigger_id: Option<String>,
    positioner_id: Option<String>,
    popup_id: Option<String>,
    candidates: &'static str,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase")]
enum ScriptMessage {
    /// A guard took the focus from inside the popup or from the trigger:
    /// the popup closes.
    Close,
}

/// The guards of one trigger.
#[derive(Clone, Copy)]
pub struct TriggerFocusGuards {
    before: CopyValue<String>,
    after: CopyValue<String>,
    script: CopyValue<Option<Eval>>,
    on_close: CopyValue<Option<Callback<()>>>,
}

impl TriggerFocusGuards {
    /// The id of the guard before the trigger, which counts as inside the
    /// popup, as Base UI's `beforeTriggerFocusGuardRef`.
    pub fn before_id(&self) -> String {
        self.before.cloned()
    }

    /// The id of the guard after the trigger, which the Tab key reaches
    /// from the popup's last element, as Base UI's `triggerFocusTargetRef`.
    pub fn after_id(&self) -> String {
        self.after.cloned()
    }

    fn follow(self, page: Option<PageOptions>) {
        let Some(page) = page else {
            self.stop();
            return;
        };
        let runs = self.script.peek().is_some();
        if runs {
            self.send(&page);
            return;
        }
        self.start(&page);
    }

    fn start(self, page: &PageOptions) {
        let script = document::eval(SCRIPT);
        let _ = script.send(page);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(script, self));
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

    /// Ends the script. The part may be gone already, as it is when its
    /// component is dropped.
    fn stop(self) {
        let mut stored = self.script;
        let Ok(mut stored) = stored.try_write() else {
            return;
        };
        let script = stored.take();
        let Some(script) = script else {
            return;
        };
        // `null` tells the script to stop listening and end.
        let _ = script.send(());
    }

    fn close(self) {
        let handler = self.on_close.try_peek();
        let Ok(handler) = handler else {
            return;
        };
        let Some(handler) = *handler else {
            return;
        };
        handler.call(());
    }
}

/// Sets up the guards of a popup's trigger.
pub fn use_trigger_focus_guards(options: TriggerFocusGuardsOptions) -> TriggerFocusGuards {
    let before_id = use_id();
    let after_id = use_id();
    let before = use_hook(move || CopyValue::new(before_id));
    let after = use_hook(move || CopyValue::new(after_id));
    let script = use_hook(|| CopyValue::new(None));
    let mut on_close = use_hook(|| CopyValue::new(None));
    on_close.set(Some(options.on_close));
    let guards = TriggerFocusGuards {
        before,
        after,
        script,
        on_close,
    };
    let page = page_options_of(guards, options);
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&page,), move |(page,)| guards.follow(page));
    use_effect(follow);
    use_drop(move || guards.stop());
    guards
}

/// What the script reads while the popup is open.
fn page_options_of(
    guards: TriggerFocusGuards,
    options: TriggerFocusGuardsOptions,
) -> Option<PageOptions> {
    if !options.open {
        return None;
    }
    let page = PageOptions {
        before_id: guards.before_id(),
        after_id: guards.after_id(),
        trigger_id: options.trigger_id,
        positioner_id: options.positioner_id,
        popup_id: options.popup_id,
        candidates: CANDIDATE_SELECTOR,
    };
    Some(page)
}

/// Closes the popup each time the script says so, until it ends.
async fn listen(mut script: Eval, guards: TriggerFocusGuards) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(ScriptMessage::Close) => guards.close(),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}
