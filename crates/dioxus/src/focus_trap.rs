//! Base UI's focus manager for a popup, for Dioxus, as its
//! `FloatingFocusManager` keeps the focus. Around a modal popup, two hidden
//! guards send the Tab key back to its other end and the rest of the page
//! is hidden from assistive technology while it is open. A non-modal popup
//! drawn in a portal lets the Tab key go from its trigger into it and from
//! it to the element after the trigger, through the guards its portal
//! draws where it stands (`Portal { guards: true }`), and closes when the
//! focus leaves it (`on_focus_out`). Either way, the popup's first tabbable
//! element takes the focus as it opens, and the focus goes back to the
//! trigger once it has left the page, unless the owner called
//! `skip_return_focus`.
//!
//! ```ignore
//! use_focus_trap(FocusTrapOptions {
//!     open: is_open(),
//!     mounted: transition.is_mounted(),
//!     popup_id: popup_in_page.then(|| popup_id.clone()),
//!     trigger_id: Some(trigger_id.clone()),
//!     opened_with,
//!     closed_with,
//!     initial_focus: FocusOnOpen::Chosen(use_callback(default_popup_focus)),
//!     restore_focus: RestoreFocus::Popup,
//!     ..FocusTrapOptions::new()
//! });
//! rsx! {
//!     FocusGuard {}
//!     div { id: popup_id, ... }
//!     FocusGuard {}
//! }
//! ```
//!
//! A script does the work on the page, since Dioxus desktop and mobile run
//! Rust outside the webview: it reads the candidate elements, and
//! `ndekoui_core::tabbable` says which ones the Tab key reaches. Call the
//! hook in a component that outlives the popup, such as the root of the
//! dialog, so the focus goes back once the popup has left the page. Live
//! regions keep their announcements behind the popup, and the Tab key stays
//! put in a popup where it reaches nothing. Closed from the keyboard, the
//! popup gives the focus back with its ring.

use dioxus::core::spawn_forever;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::popup::{InitialFocus, initial_focus};
use ndekoui_core::tabbable::{CANDIDATE_SELECTOR, TabCandidate, tabbable_positions};
use serde::{Deserialize, Serialize};

/// What opened or closed a popup, which the options name.
pub use ndekoui_core::popup::InteractionType;

/// The script that keeps the focus in the popup.
const SCRIPT: &str = include_str!("focus_trap.js");
/// Where the script takes the id of the popup's element.
const POPUP_SLOT: &str = "__POPUP__";
/// Whether the page runs in WebKit on an Apple system, where VoiceOver's
/// cursor focuses only buttons, as Base UI's `platform` flags tell.
const APPLE_WEBKIT: &str = r#"
const isWebKit = CSS.supports("-webkit-backdrop-filter", "none");
const reported = navigator.platform ?? "";
const platform = reported.toLowerCase();
const touchPoints = navigator.maxTouchPoints;
const namesIos = platform === "ios";
const namesDevice = platform.startsWith("ip");
const isMacNamed = platform === "macintel";
const hasTouch = touchPoints > 1;
const isIpadAsMac = isMacNamed && hasTouch;
const isIos = namesIos || namesDevice || isIpadAsMac;
const isMac = platform.startsWith("mac");
const isApple = isIos || isMac;
return isWebKit && isApple;
"#;
/// The style of a focus guard, Base UI's `visuallyHidden`.
const GUARD_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
/// The `data-type` of a guard inside the popup's portal.
const INSIDE: &str = "inside";
/// The `data-type` of a guard where a portal stands.
const OUTSIDE: &str = "outside";
const TRUE: &str = "true";
const BUTTON: &str = "button";
const POPUP: &str = "popup";
const FIRST_TABBABLE: &str = "firstTabbable";
const ELEMENT: &str = "element";
const UNCHANGED: &str = "unchanged";
const OFF: &str = "off";
const TABBABLE: &str = "tabbable";

/// Where the focus goes as a popup opens, as Base UI's `initialFocus`
/// takes it.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum FocusOnOpen {
    /// The popup's first tabbable element, or the popup itself: Base UI's
    /// `true`.
    #[default]
    FirstTabbable,
    /// Nowhere, Base UI's `false`: the focus stays where it is.
    Unchanged,
    /// Chosen as the popup opens, from what opened it, as Base UI's
    /// function form.
    Chosen(Callback<Option<InteractionType>, InitialFocusTarget>),
}

/// The element a popup's focus trap moves the focus to as it opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitialFocusTarget {
    /// The popup's first tabbable element, or the popup itself.
    FirstTabbable,
    /// The popup's element.
    Popup,
    /// The element with this id, or the popup's first tabbable element when
    /// the page has none.
    Element(String),
    /// None: the focus stays where it is.
    Unchanged,
}

/// Where the focus goes when the focused element of a popup leaves the
/// page, as Base UI's `restoreFocus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RestoreFocus {
    /// Nowhere: the focus falls to the page's body, Base UI's `false`.
    #[default]
    Off,
    /// The popup's element takes it, Base UI's `"popup"`.
    Popup,
    /// The popup's tabbable element focused last takes it, or else its last
    /// tabbable element, or the popup, Base UI's `true`.
    Tabbable,
}

/// What a modal popup's focus trap follows, each time its component
/// renders.
#[derive(Clone, PartialEq)]
pub struct FocusTrapOptions {
    /// Whether the popup is open: the page is hidden while it is.
    pub open: bool,
    /// Whether the popup is in the page: the focus goes back once it is not.
    pub mounted: bool,
    /// The id of the popup's element, once the element is in the page.
    pub popup_id: Option<String>,
    /// The id of the trigger that opened the popup, which takes the focus
    /// back.
    pub trigger_id: Option<String>,
    /// What the person opened the popup with; `None` for a popup opened
    /// from the code, which gives the focus back to the element focused
    /// before it rather than to the trigger.
    pub opened_with: Option<InteractionType>,
    /// What the person closed the popup with.
    pub closed_with: Option<InteractionType>,
    /// Where the focus goes as the popup opens.
    pub initial_focus: FocusOnOpen,
    /// Whether the focus goes back once the popup has left the page, as
    /// Base UI's `returnFocus`, read as it leaves.
    pub return_focus: bool,
    /// Where the focus goes when the focused element leaves the page.
    pub restore_focus: RestoreFocus,
    /// Whether the trap follows the focus leaving the popup, as Base UI's
    /// `closeOnFocusOut`: a non-modal popup closes when the focus leaves
    /// it, and a popup restores the focus when its focused element leaves
    /// the page.
    pub close_on_focus_out: bool,
    /// Whether the focus stays in the popup while the rest of the page is
    /// hidden from assistive technology, as Base UI's `modal`. The Tab key
    /// leaves a non-modal popup drawn in a portal through the guards the
    /// portal draws where it stands (`Portal { guards: true }`).
    pub modal: bool,
    /// Runs when the focus leaves a non-modal popup for an unrelated
    /// element: the owner closes the popup with
    /// `OpenChangeReason::FocusOut`.
    pub on_focus_out: Option<Callback<()>>,
    /// The id of the element Shift+Tab reaches from the popup's first
    /// element, in place of the guard before the portal, as Base UI's
    /// `previousFocusableElement`.
    pub previous_focusable_id: Option<String>,
    /// The id of the element Tab reaches from the popup's last element, in
    /// place of the guard after the portal, as Base UI's
    /// `nextFocusableElement`.
    pub next_focusable_id: Option<String>,
    /// The ids of elements outside the popup that count as inside it, as
    /// Base UI's `getInsideElements`.
    pub inside_ids: Vec<String>,
    /// The ids of the elements of the popup's tree: the popups opened from
    /// this one, the popup this one was opened from, and their triggers, as
    /// Base UI's floating tree tells. The focus moving into one leaves the
    /// popup open, and the focus in one counts as inside the popup when it
    /// leaves the page.
    pub tree_ids: Vec<String>,
}

impl FocusTrapOptions {
    /// Base UI's defaults: a popup out of the page, whose first tabbable
    /// element takes the focus and which gives it back.
    pub fn new() -> Self {
        Self {
            open: false,
            mounted: false,
            popup_id: None,
            trigger_id: None,
            opened_with: None,
            closed_with: None,
            initial_focus: FocusOnOpen::FirstTabbable,
            return_focus: true,
            restore_focus: RestoreFocus::Off,
            close_on_focus_out: true,
            modal: true,
            on_focus_out: None,
            previous_focusable_id: None,
            next_focusable_id: None,
            inside_ids: Vec::new(),
            tree_ids: Vec::new(),
        }
    }
}

impl Default for FocusTrapOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// The choice Base UI's dialog and popover make, its
/// `createDefaultInitialFocus`: the popup itself after a touch, so no
/// virtual keyboard opens, and its first tabbable element otherwise.
pub fn default_popup_focus(opened_with: Option<InteractionType>) -> InitialFocusTarget {
    let choice = initial_focus(opened_with);
    match choice {
        InitialFocus::Popup => InitialFocusTarget::Popup,
        InitialFocus::FirstTabbable => InitialFocusTarget::FirstTabbable,
    }
}

/// What the script reads from the options.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageOptions {
    trigger_id: Option<String>,
    initial_focus: &'static str,
    initial_focus_id: Option<String>,
    opened_from_code: bool,
    return_focus: bool,
    restore_focus: &'static str,
    close_on_focus_out: bool,
    modal: bool,
    candidates: &'static str,
    previous_focusable_id: Option<String>,
    next_focusable_id: Option<String>,
    inside_ids: Vec<String>,
    tree_ids: Vec<String>,
}

/// What Rust sends the script.
#[derive(Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum PageMessage {
    Options { options: PageOptions, open: bool },
    Tabbable { request: u64, positions: Vec<usize> },
    Close { keyboard: bool },
    SkipReturn,
}

/// What the page says about one candidate.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateFacts {
    tab_index: i32,
    is_focusable: bool,
    radio_group: Option<String>,
    is_checked: bool,
}

/// What the script asks.
#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase")]
enum ScriptMessage {
    Tabbable {
        request: u64,
        candidates: Vec<CandidateFacts>,
    },
    FocusOut,
}

/// The focus manager of one popup, which the owner tells when the focus
/// stays where it is.
#[derive(Clone, Copy)]
pub struct FocusTrap {
    script: CopyValue<Option<Eval>>,
    /// The popup the script follows.
    followed: CopyValue<Option<String>>,
    /// Runs when the focus leaves a non-modal popup.
    on_focus_out: CopyValue<Option<Callback<()>>>,
}

/// Keeps the focus in the popup that `options` describe while it is in the
/// page, and gives it back once the popup has left.
pub fn use_focus_trap(options: FocusTrapOptions) -> FocusTrap {
    let script = use_hook(|| CopyValue::new(None));
    let followed = use_hook(|| CopyValue::new(None));
    let mut on_focus_out = use_hook(|| CopyValue::new(None));
    on_focus_out.set(options.on_focus_out);
    let trap = FocusTrap {
        script,
        followed,
        on_focus_out,
    };
    let session = session_of(&options);
    let page = page_options_of(&options);
    let is_open = options.open;
    let closed_with = options.closed_with;
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive(
        (&session, &page, &is_open, &closed_with),
        move |(session, page, is_open, closed_with)| {
            trap.follow(session, page, is_open, closed_with);
        },
    );
    use_effect(follow);
    use_drop(move || trap.stop(None));
    trap
}

/// The popup to follow: its id while it is in the page.
fn session_of(options: &FocusTrapOptions) -> Option<String> {
    if !options.mounted {
        return None;
    }
    options.popup_id.clone()
}

fn page_options_of(options: &FocusTrapOptions) -> PageOptions {
    let target = initial_target(options.initial_focus, options.opened_with);
    let initial_focus = initial_focus_name(&target);
    let initial_focus_id = initial_focus_id(target);
    let opened_from_code = options.opened_with.is_none();
    let restore_focus = restore_focus_name(options.restore_focus);
    PageOptions {
        trigger_id: options.trigger_id.clone(),
        initial_focus,
        initial_focus_id,
        opened_from_code,
        return_focus: options.return_focus,
        restore_focus,
        close_on_focus_out: options.close_on_focus_out,
        modal: options.modal,
        candidates: CANDIDATE_SELECTOR,
        previous_focusable_id: options.previous_focusable_id.clone(),
        next_focusable_id: options.next_focusable_id.clone(),
        inside_ids: options.inside_ids.clone(),
        tree_ids: options.tree_ids.clone(),
    }
}

/// The element the focus goes to as the popup opens, chosen from what
/// opened it.
fn initial_target(
    initial_focus: FocusOnOpen,
    opened_with: Option<InteractionType>,
) -> InitialFocusTarget {
    match initial_focus {
        FocusOnOpen::FirstTabbable => InitialFocusTarget::FirstTabbable,
        FocusOnOpen::Unchanged => InitialFocusTarget::Unchanged,
        FocusOnOpen::Chosen(choose) => choose.call(opened_with),
    }
}

fn initial_focus_name(target: &InitialFocusTarget) -> &'static str {
    match target {
        InitialFocusTarget::FirstTabbable => FIRST_TABBABLE,
        InitialFocusTarget::Popup => POPUP,
        InitialFocusTarget::Element(_) => ELEMENT,
        InitialFocusTarget::Unchanged => UNCHANGED,
    }
}

fn initial_focus_id(target: InitialFocusTarget) -> Option<String> {
    let InitialFocusTarget::Element(id) = target else {
        return None;
    };
    Some(id)
}

fn restore_focus_name(restore: RestoreFocus) -> &'static str {
    match restore {
        RestoreFocus::Off => OFF,
        RestoreFocus::Popup => POPUP,
        RestoreFocus::Tabbable => TABBABLE,
    }
}

impl FocusTrap {
    /// Keeps the focus where it is once the popup has left the page, as
    /// Base UI's `preventReturnFocus`: for a popup closed by a press on one
    /// of its items, or by a hover leaving its trigger.
    pub fn skip_return_focus(&self) {
        self.send(&PageMessage::SkipReturn);
    }

    fn follow(
        self,
        session: Option<String>,
        page: PageOptions,
        is_open: bool,
        closed_with: Option<InteractionType>,
    ) {
        let current = self.followed.peek().clone();
        let is_same = current == session;
        // The script that follows the popup reads the options as they are
        // now, also as it gives the focus back.
        let message = PageMessage::Options {
            options: page.clone(),
            open: is_open,
        };
        self.send(&message);
        if is_same {
            return;
        }
        self.stop(closed_with);
        let Some(popup_id) = session else {
            return;
        };
        self.start(&popup_id, page, is_open);
    }

    fn start(self, popup_id: &str, page: PageOptions, is_open: bool) {
        let source = SCRIPT.replace(POPUP_SLOT, popup_id);
        let script = document::eval(&source);
        let first = PageMessage::Options {
            options: page,
            open: is_open,
        };
        let _ = script.send(&first);
        let mut stored = self.script;
        stored.set(Some(script));
        let mut followed = self.followed;
        followed.set(Some(popup_id.to_string()));
        // The script keeps asking after the component goes away, as it
        // gives the focus back.
        spawn_forever(listen(script, self.on_focus_out));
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

    /// Tells the script the popup has left the page, so it shows the page
    /// again and gives the focus back. The script keeps running until the
    /// focus has moved.
    fn stop(self, closed_with: Option<InteractionType>) {
        let mut followed = self.followed;
        let Ok(mut followed) = followed.try_write() else {
            return;
        };
        let was_followed = followed.take();
        if was_followed.is_none() {
            return;
        }
        let keyboard = closed_with == Some(InteractionType::Keyboard);
        let message = PageMessage::Close { keyboard };
        self.send(&message);
    }
}

/// The answer to the script's question about tabbable elements.
fn tabbable_reply(request: u64, candidates: &[CandidateFacts]) -> PageMessage {
    let positions = positions_of(candidates);
    PageMessage::Tabbable { request, positions }
}

/// Tells the owner the focus left the popup, while the owner is there.
fn report_focus_out(on_focus_out: CopyValue<Option<Callback<()>>>) {
    let handler = on_focus_out.try_peek();
    let Ok(handler) = handler else {
        return;
    };
    let Some(handler) = *handler else {
        return;
    };
    handler.call(());
}

/// The positions of the candidates the Tab key reaches, in order.
fn positions_of(facts: &[CandidateFacts]) -> Vec<usize> {
    let mut candidates = Vec::new();
    for fact in facts {
        let candidate = TabCandidate {
            tab_index: fact.tab_index,
            is_focusable: fact.is_focusable,
            radio_group: fact.radio_group.as_deref(),
            is_checked: fact.is_checked,
        };
        candidates.push(candidate);
    }
    tabbable_positions(&candidates)
}

/// Answers the script's questions until it ends, the last one after the
/// popup has left the page.
async fn listen(mut script: Eval, on_focus_out: CopyValue<Option<Callback<()>>>) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(ScriptMessage::Tabbable {
                request,
                candidates,
            }) => {
                let reply = tabbable_reply(request, &candidates);
                let _ = script.send(&reply);
            }
            Ok(ScriptMessage::FocusOut) => report_focus_out(on_focus_out),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// A hidden element the Tab key reaches at one end of a popup, as Base UI's
/// `FocusGuard`. Draw one before the popup's element and one after it, in
/// its portal; the focus trap's script finds them there. A non-modal popup
/// has them only when it is drawn in a portal. The portal draws its own,
/// `outside`, where it stands. On Apple's systems in WebKit, where
/// VoiceOver's cursor focuses only buttons, it takes the `button` role once
/// it is in the page, so the cursor meets it too.
#[component]
pub fn FocusGuard(
    /// Whether the guard stands where a portal sits, outside the popup, as
    /// Base UI's `data-type="outside"` guards do.
    #[props(default)]
    outside: bool,
    /// Whether the guard stands beside a popup's trigger, as the guards of
    /// Base UI's `useTriggerFocusGuards`, which carry no `data-type`.
    #[props(default)]
    untyped: bool,
    /// The guard's id, for a script that finds it by id, such as a
    /// trigger's guards (`crate::trigger_focus_guards`).
    id: Option<String>,
) -> Element {
    let mut role = use_signal(|| None::<&'static str>);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        spawn(async move {
            let answer = document::eval(APPLE_WEBKIT).join::<bool>().await;
            let is_voice_over_path = answer.unwrap_or_default();
            if is_voice_over_path {
                role.set(Some(BUTTON));
            }
        });
    });
    let has_role = role().is_some();
    let hides = !has_role;
    let aria_hidden = hides.then_some(TRUE);
    let data_type = guard_type(outside, untyped);
    rsx! {
        span {
            id,
            "data-type": data_type,
            style: GUARD_STYLE,
            "aria-hidden": aria_hidden,
            tabindex: 0,
            role: role(),
            "data-base-ui-focus-guard": "",
        }
    }
}

fn guard_type(outside: bool, untyped: bool) -> Option<&'static str> {
    if untyped {
        return None;
    }
    if outside {
        return Some(OUTSIDE);
    }
    Some(INSIDE)
}
