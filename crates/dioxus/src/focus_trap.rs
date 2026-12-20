use dioxus::core::spawn_forever;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::popup::{InitialFocus, initial_focus};
use ndekoui_core::tabbable::{CANDIDATE_SELECTOR, TabCandidate, tabbable_positions};
use serde::{Deserialize, Serialize};

pub use ndekoui_core::popup::InteractionType;

const SCRIPT: &str = include_str!("focus_trap.js");
const POPUP_SLOT: &str = "__POPUP__";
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
const GUARD_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
const INSIDE: &str = "inside";
const OUTSIDE: &str = "outside";
const TRUE: &str = "true";
const BUTTON: &str = "button";
const POPUP: &str = "popup";
const FIRST_TABBABLE: &str = "firstTabbable";
const ELEMENT: &str = "element";
const UNCHANGED: &str = "unchanged";
const OFF: &str = "off";
const TABBABLE: &str = "tabbable";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum FocusOnOpen {
    #[default]
    FirstTabbable,
    Unchanged,
    Chosen(Callback<Option<InteractionType>, InitialFocusTarget>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitialFocusTarget {
    FirstTabbable,
    Popup,
    Element(String),
    Unchanged,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RestoreFocus {
    #[default]
    Off,
    Popup,
    Tabbable,
}

#[derive(Clone, PartialEq)]
pub struct FocusTrapOptions {
    pub open: bool,
    pub mounted: bool,
    pub popup_id: Option<String>,
    pub trigger_id: Option<String>,
    pub opened_with: Option<InteractionType>,
    pub closed_with: Option<InteractionType>,
    pub initial_focus: FocusOnOpen,
    pub return_focus: bool,
    pub restore_focus: RestoreFocus,
    pub close_on_focus_out: bool,
    pub modal: bool,
    pub on_focus_out: Option<Callback<()>>,
    pub previous_focusable_id: Option<String>,
    pub next_focusable_id: Option<String>,
    pub inside_ids: Vec<String>,
    pub tree_ids: Vec<String>,
}

impl FocusTrapOptions {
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

pub fn default_popup_focus(opened_with: Option<InteractionType>) -> InitialFocusTarget {
    let choice = initial_focus(opened_with);
    match choice {
        InitialFocus::Popup => InitialFocusTarget::Popup,
        InitialFocus::FirstTabbable => InitialFocusTarget::FirstTabbable,
    }
}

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

#[derive(Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum PageMessage {
    Options { options: PageOptions, open: bool },
    Tabbable { request: u64, positions: Vec<usize> },
    Close { keyboard: bool },
    SkipReturn,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateFacts {
    tab_index: i32,
    is_focusable: bool,
    radio_group: Option<String>,
    is_checked: bool,
}

#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase")]
enum ScriptMessage {
    Tabbable {
        request: u64,
        candidates: Vec<CandidateFacts>,
    },
    FocusOut,
}

#[derive(Clone, Copy)]
pub struct FocusTrap {
    script: CopyValue<Option<Eval>>,
    followed: CopyValue<Option<String>>,
    on_focus_out: CopyValue<Option<Callback<()>>>,
}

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

fn tabbable_reply(request: u64, candidates: &[CandidateFacts]) -> PageMessage {
    let positions = positions_of(candidates);
    PageMessage::Tabbable { request, positions }
}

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

#[component]
pub fn FocusGuard(
    #[props(default)] outside: bool,
    #[props(default)] untyped: bool,
    id: Option<String>,
) -> Element {
    let mut role = use_signal(|| None::<&'static str>);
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
