//! React Aria's interactions for Dioxus: the page's input modality, which
//! decides whether focus shows a ring, presses by pointer, keyboard or
//! screen reader, and hovers that ignore fingers. The parts show them as
//! React Aria Components' `data-focus-visible`, `data-pressed` and
//! `data-hovered`.
//!
//! The state machines live in `ndekoui_core::aria_interactions`. A page
//! script, started once for the app, hands them the events in the page's
//! order: the modality's, those of each marked part and the release events
//! of a press under way. It stops events and keeps their default during
//! the event, as usePress does, since Dioxus desktop and mobile run Rust
//! outside the webview.
//!
//! ```ignore
//! use ndekoui_dioxus::aria_interactions::{use_aria_mark, use_focus_ring, use_hover, use_press, PressOptions};
//!
//! let mark = use_aria_mark();
//! let press = use_press(&mark, PressOptions { on_press: Some(save), ..PressOptions::default() });
//! let hover = use_hover(&mark, false);
//! let ring = use_focus_ring();
//! rsx! {
//!     div {
//!         "data-ndekoui-aria": mark.value(),
//!         "data-pressed": press.is_pressed().then_some("true"),
//!         onfocus: move |_| ring.focus(),
//!         onblur: move |_| ring.blur(),
//!     }
//! }
//! ```
//!
//! Ported from `react-aria` 3.53.1 (`useFocusVisible`, `useFocusRing`,
//! `usePress`, `useHover`), Apache License 2.0, Copyright 2019 Adobe.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use dioxus::core::spawn_forever;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_core::aria_interactions::{
    ActiveElement, HoverTracker, ModalityKey, ModalityTracker, PressCallback, PressResponse,
    PressTracker, key_reaches_rings,
};
pub use ndekoui_core::aria_interactions::{Modality, PressPointer};
use serde::{Deserialize, Serialize};

use crate::use_id;

/// The attribute React Aria gives every pressable element.
pub const PRESSABLE_ATTRIBUTE: &str = "data-react-aria-pressable";

/// The attribute that marks a part for the page script.
pub const MARK_ATTRIBUTE: &str = "data-ndekoui-aria";

/// The page side of the interactions.
const SCRIPT: &str = include_str!("aria_interactions.js");

/// Counts the modality's changes of hands, as React Aria's change handlers
/// hear them: focused rings read the modality again on each.
static MODALITY_CHANGE: GlobalSignal<u64> = Signal::global(|| 0);

thread_local! {
    /// The page's modality (`useFocusVisible`'s globals).
    static MODALITY: RefCell<ModalityTracker> = RefCell::new(ModalityTracker::default());
    /// The page script, once started.
    static PAGE: RefCell<Option<Eval>> = const { RefCell::new(None) };
    /// Whether the page runs on a Mac, as the page script reports it.
    static ON_MAC: Cell<bool> = const { Cell::new(false) };
    /// The marked parts the page script reports to.
    static PARTS: RefCell<HashMap<String, Handlers>> = RefCell::new(HashMap::new());
}

/// What one marked part listens to.
#[derive(Clone, Copy, Default)]
struct Handlers {
    press: Option<Press>,
    hover: Option<Hover>,
    text_input: Option<Callback<TextInput>>,
    focus_within: Option<Callback<bool>>,
}

impl Handlers {
    /// Whether the part listens to nothing any more.
    fn is_empty(&self) -> bool {
        let has_press = self.press.is_some();
        let has_hover = self.hover.is_some();
        let has_text_input = self.text_input.is_some();
        let has_focus_within = self.focus_within.is_some();
        let listens = has_press || has_hover || has_text_input || has_focus_within;
        !listens
    }
}

/// Text typed into a part that takes text, as its `beforeinput` and
/// `input` events give it. The page keeps the part's text as it was: the
/// part draws what the text becomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextInput {
    /// The event's `inputType`, such as `insertText`.
    pub input_type: String,
    /// The event's `data`: the text typed, if any.
    pub data: Option<String>,
    /// Whether it comes from the `input` event that ends a composition step,
    /// after the page put the text back.
    pub is_composed: bool,
}

/// What the page script reports.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageEvent {
    Key {
        key: String,
        meta: bool,
        alt: bool,
        ctrl: bool,
        #[serde(rename = "isMac")]
        is_mac: bool,
        /// The `type` of the focused `<input>`, none for another element.
        #[serde(rename = "inputType")]
        input_type: Option<String>,
        /// The focus is in a `<textarea>` or an editable element.
        #[serde(rename = "editsText")]
        edits_text: bool,
    },
    Pointer {
        down: bool,
    },
    VirtualClick,
    Focus,
    WindowFocus,
    WindowBlur,
    FocusCall,
    #[serde(rename_all = "camelCase")]
    PressDown {
        mark: String,
        button: i16,
        pointer_id: i32,
        pointer_type: String,
        is_virtual: bool,
    },
    #[serde(rename_all = "camelCase")]
    PressUp {
        mark: String,
        button: i16,
        pointer_type: String,
    },
    #[serde(rename_all = "camelCase")]
    PressEnter {
        mark: String,
        pointer_id: i32,
    },
    #[serde(rename_all = "camelCase")]
    PressLeave {
        mark: String,
        pointer_id: i32,
    },
    #[serde(rename_all = "camelCase")]
    PressClick {
        mark: String,
        button: i16,
        is_virtual: bool,
    },
    PressKeyDown {
        mark: String,
        repeat: bool,
    },
    #[serde(rename_all = "camelCase")]
    PagePointerUp {
        mark: String,
        pointer_id: i32,
        button: i16,
        over: bool,
    },
    #[serde(rename_all = "camelCase")]
    PageKeyUp {
        mark: String,
        repeat: bool,
        on_part: bool,
    },
    Cancel {
        mark: String,
    },
    ClickWaitEnd {
        mark: String,
        clicked: bool,
    },
    #[serde(rename_all = "camelCase")]
    HoverEnter {
        mark: String,
        pointer_type: String,
    },
    #[serde(rename_all = "camelCase")]
    HoverLeave {
        mark: String,
        pointer_type: String,
    },
    #[serde(rename_all = "camelCase")]
    TextInput {
        mark: String,
        input_type: String,
        data: Option<String>,
        composed: bool,
    },
    FocusWithin {
        mark: String,
        within: bool,
    },
    Platform {
        #[serde(rename = "isMac")]
        is_mac: bool,
    },
}

/// What Rust asks of the page script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageMessage<'a> {
    #[serde(rename_all = "camelCase")]
    Watch {
        mark: &'a str,
        press: bool,
        hover: bool,
        disabled: bool,
        prevent_focus: bool,
        text_input: bool,
        focus_within: bool,
    },
    #[serde(rename_all = "camelCase")]
    Options {
        mark: &'a str,
        disabled: bool,
        prevent_focus: bool,
    },
    Unwatch {
        mark: &'a str,
    },
    AwaitClick {
        mark: &'a str,
    },
    Click {
        mark: &'a str,
    },
    Finish {
        mark: &'a str,
    },
    Focus {
        mark: &'a str,
        scroll: bool,
    },
}

/// Sends a message to the page script, once it runs.
fn send(message: &PageMessage<'_>) {
    let page = PAGE.with_borrow(|page| *page);
    let Some(page) = page else {
        return;
    };
    let _ = page.send(message);
}

/// Starts the page script, once for the app. Runs after mount only.
fn listen_to_page() {
    let is_listening = PAGE.with_borrow(Option::is_some);
    if is_listening {
        return;
    }
    let page = document::eval(SCRIPT);
    PAGE.with_borrow_mut(|stored| *stored = Some(page));
    spawn_forever(follow_page(page));
}

async fn follow_page(mut page: Eval) {
    loop {
        let received = page.recv::<PageEvent>().await;
        let Ok(event) = received else {
            return;
        };
        handle(event);
    }
}

/// The handlers of a marked part, if it is still there.
fn handlers_of(mark: &str) -> Handlers {
    PARTS.with_borrow(|parts| parts.get(mark).copied().unwrap_or_default())
}

/// Runs `step` on the press of `mark`, if it has one.
fn with_press(mark: &str, step: impl FnOnce(Press)) {
    let press = handlers_of(mark).press;
    if let Some(press) = press {
        step(press);
    }
}

/// Runs a step of the modality. A step that hands it over tells the
/// focused parts, which read it again.
fn step_modality(step: impl FnOnce(&mut ModalityTracker) -> Option<Modality>) {
    let changed = MODALITY.with_borrow_mut(step);
    if changed.is_some() {
        notify_modality_change();
    }
}

/// Tells the focused parts that the modality changed hands.
fn notify_modality_change() {
    *MODALITY_CHANGE.write() += 1;
}

/// A key went down or up. A key typed into text moves the modality without
/// telling the focused parts (`isKeyboardFocusEvent`).
fn step_modality_key(input: ModalityKey<'_>, active: ActiveElement<'_>) {
    let changed = MODALITY.with_borrow_mut(|modality| modality.key(input));
    let is_change = changed.is_some();
    let reaches_rings = key_reaches_rings(input.key, active);
    if is_change && reaches_rings {
        notify_modality_change();
    }
}

/// Runs a step of the modality that never tells the focused parts.
fn step_modality_quietly(step: impl FnOnce(&mut ModalityTracker)) {
    MODALITY.with_borrow_mut(step);
}

fn handle(event: PageEvent) {
    match event {
        PageEvent::Key {
            key,
            meta,
            alt,
            ctrl,
            is_mac,
            input_type,
            edits_text,
        } => {
            let input = ModalityKey {
                key: &key,
                meta,
                alt,
                ctrl,
                is_mac,
            };
            let active = ActiveElement {
                input_type: input_type.as_deref(),
                edits_text,
            };
            step_modality_key(input, active);
        }
        PageEvent::Pointer { down } => step_modality(|modality| modality.pointer(down)),
        PageEvent::VirtualClick => step_modality_quietly(ModalityTracker::virtual_click),
        PageEvent::Focus => step_modality(ModalityTracker::element_focus),
        PageEvent::WindowFocus => step_modality_quietly(ModalityTracker::window_focus),
        PageEvent::WindowBlur => step_modality_quietly(ModalityTracker::window_blur),
        PageEvent::FocusCall => step_modality_quietly(ModalityTracker::focus_call),
        PageEvent::HoverEnter { mark, pointer_type } => {
            let hover = handlers_of(&mark).hover;
            if let Some(hover) = hover {
                hover.pointer_enter(&pointer_type);
            }
        }
        PageEvent::HoverLeave { mark, pointer_type } => {
            let hover = handlers_of(&mark).hover;
            if let Some(hover) = hover {
                hover.pointer_leave(&pointer_type);
            }
        }
        PageEvent::TextInput {
            mark,
            input_type,
            data,
            composed,
        } => {
            let on_input = handlers_of(&mark).text_input;
            let input = TextInput {
                input_type,
                data,
                is_composed: composed,
            };
            if let Some(on_input) = on_input {
                on_input.call(input);
            }
        }
        PageEvent::Platform { is_mac } => ON_MAC.with(|on_mac| on_mac.set(is_mac)),
        PageEvent::FocusWithin { mark, within } => {
            let on_change = handlers_of(&mark).focus_within;
            if let Some(on_change) = on_change {
                on_change.call(within);
            }
        }
        press_event => handle_press(press_event),
    }
}

fn handle_press(event: PageEvent) {
    match event {
        PageEvent::PressDown {
            mark,
            button,
            pointer_id,
            pointer_type,
            is_virtual,
        } => with_press(&mark, |press| {
            press.pointer_down(button, pointer_id, &pointer_type, is_virtual);
        }),
        PageEvent::PressUp {
            mark,
            button,
            pointer_type,
        } => with_press(&mark, |press| press.pointer_up(button, &pointer_type)),
        PageEvent::PressEnter { mark, pointer_id } => {
            with_press(&mark, |press| press.pointer_enter(pointer_id));
        }
        PageEvent::PressLeave { mark, pointer_id } => {
            with_press(&mark, |press| press.pointer_leave(pointer_id));
        }
        PageEvent::PressClick {
            mark,
            button,
            is_virtual,
        } => with_press(&mark, |press| press.click(button, is_virtual)),
        PageEvent::PressKeyDown { mark, repeat } => {
            with_press(&mark, |press| press.key_down(repeat));
        }
        PageEvent::PagePointerUp {
            mark,
            pointer_id,
            button,
            over,
        } => with_press(&mark, |press| {
            press.page_pointer_up(pointer_id, button, over)
        }),
        PageEvent::PageKeyUp {
            mark,
            repeat,
            on_part,
        } => with_press(&mark, |press| press.page_key_up(repeat, on_part)),
        PageEvent::Cancel { mark } => with_press(&mark, |press| press.cancel()),
        PageEvent::ClickWaitEnd { mark, clicked } => {
            with_press(&mark, |press| press.click_unclicked(clicked));
        }
        _ => {}
    }
}

/// Whether focus shows a ring now: the page was not last used with a
/// pointer (`isFocusVisible`).
pub fn is_focus_visible() -> bool {
    MODALITY.with_borrow(ModalityTracker::is_focus_visible)
}

/// How the page was last used (`getInteractionModality`).
pub fn interaction_modality() -> Option<Modality> {
    MODALITY.with_borrow(|modality| modality.current)
}

/// Focuses the part marked `mark` without scrolling to it
/// (`focusWithoutScrolling`). The call counts as an event before the
/// focus, so the modality stays.
pub fn focus_without_scrolling(mark: &str) {
    send(&PageMessage::Focus {
        mark,
        scroll: false,
    });
}

/// Focuses the part marked `mark` without scrolling, then, once it holds
/// the focus, brings it into view as React Aria's `scrollIntoViewport`
/// does, unless the page's scrolling is locked.
pub fn focus_into_view(mark: &str) {
    send(&PageMessage::Focus { mark, scroll: true });
}

/// The mark that ties a part's element to its press and hover. The part
/// writes [`AriaMark::value`] as [`MARK_ATTRIBUTE`].
#[derive(Clone, PartialEq)]
pub struct AriaMark(String);

impl AriaMark {
    /// The value of the part's [`MARK_ATTRIBUTE`].
    pub fn value(&self) -> String {
        self.0.clone()
    }
}

/// A part's mark for the page script, written once the part is mounted:
/// React's server markup has no such attribute.
pub(crate) fn shown_mark(mark: &AriaMark, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.value())
}

/// What React Aria's ids start with.
const ID_PREFIX: &str = "react-aria-";

/// An id for one part, as React Aria writes it (`react-aria-` first).
pub(crate) fn use_aria_id() -> String {
    let id = use_id();
    format!("{ID_PREFIX}{id}")
}

/// A mark for one part, kept for the component's life. It starts the page
/// script once mounted.
pub fn use_aria_mark() -> AriaMark {
    let id = use_id();
    use_effect(listen_to_page);
    use_hook(|| AriaMark(id))
}

/// Tells the page script what the part `mark` listens to.
fn watch(mark: &str, handlers: Handlers) {
    let options = handlers.press.map(|press| press.options.peek().clone());
    let disabled = options.as_ref().is_some_and(|options| options.is_disabled);
    let prevent_focus = options
        .as_ref()
        .is_some_and(|options| options.prevent_focus_on_press);
    send(&PageMessage::Watch {
        mark,
        press: handlers.press.is_some(),
        hover: handlers.hover.is_some(),
        disabled,
        prevent_focus,
        text_input: handlers.text_input.is_some(),
        focus_within: handlers.focus_within.is_some(),
    });
}

/// Records one handler of the part `mark` and tells the page script.
fn register(mark: &str, record: impl FnOnce(&mut Handlers)) {
    let handlers = PARTS.with_borrow_mut(|parts| {
        let entry = parts.entry(mark.to_string()).or_default();
        record(entry);
        *entry
    });
    watch(mark, handlers);
}

/// Forgets the part `mark` once both handlers are gone.
fn unregister(mark: &str, forget: impl FnOnce(&mut Handlers)) {
    let is_empty = PARTS.with_borrow_mut(|parts| {
        let Some(entry) = parts.get_mut(mark) else {
            return false;
        };
        forget(entry);
        let is_empty = entry.is_empty();
        if is_empty {
            parts.remove(mark);
        }
        is_empty
    });
    if is_empty {
        send(&PageMessage::Unwatch { mark });
    }
}

/// A part's focus and whether it shows a ring (`useFocusRing`).
#[derive(Clone, Copy)]
pub struct FocusRing {
    is_focused: Signal<bool>,
    is_visible: Signal<bool>,
}

impl FocusRing {
    /// Whether the part holds the focus (`data-focused`).
    pub fn is_focused(&self) -> bool {
        (self.is_focused)()
    }

    /// Whether the part shows a focus ring (`data-focus-visible`).
    pub fn is_focus_visible(&self) -> bool {
        let is_focused = (self.is_focused)();
        let is_visible = (self.is_visible)();
        is_focused && is_visible
    }

    /// `focus` on the part.
    pub fn focus(&self) {
        self.change(true);
    }

    /// `blur` on the part.
    pub fn blur(&self) {
        self.change(false);
    }

    /// `onFocusChange`: the part reads the modality as it is now.
    fn change(&self, focused: bool) {
        let mut is_focused = self.is_focused;
        is_focused.set(focused);
        let mut is_visible = self.is_visible;
        is_visible.set(is_focus_visible());
    }
}

/// Follows a part's focus and whether it shows a ring. The part calls
/// [`FocusRing::focus`] and [`FocusRing::blur`] from its own `focus` and
/// `blur`.
pub fn use_focus_ring() -> FocusRing {
    use_effect(listen_to_page);
    let is_focused = use_signal(|| false);
    let mut is_visible = use_signal(is_focus_visible);
    use_effect(move || {
        MODALITY_CHANGE.read();
        let focused = *is_focused.peek();
        if !focused {
            return;
        }
        is_visible.set(is_focus_visible());
    });
    FocusRing {
        is_focused,
        is_visible,
    }
}

/// What a press does, and when the part ignores it (`usePress`'s props).
#[derive(Clone, Default, PartialEq)]
pub struct PressOptions {
    /// The part ignores presses.
    pub is_disabled: bool,
    /// A press does not move the focus to the part.
    pub prevent_focus_on_press: bool,
    /// A pointer that leaves the part cancels the press.
    pub cancels_on_exit: bool,
    /// `onPressStart`.
    pub on_press_start: Option<Callback<PressPointer>>,
    /// `onPressUp`.
    pub on_press_up: Option<Callback<PressPointer>>,
    /// `onPressEnd`.
    pub on_press_end: Option<Callback<PressPointer>>,
    /// `onPress`.
    pub on_press: Option<Callback<PressPointer>>,
}

/// A part's press (`usePress`).
#[derive(Clone, Copy)]
pub struct Press {
    mark: CopyValue<String>,
    options: CopyValue<PressOptions>,
    tracker: CopyValue<PressTracker>,
    is_pressed: Signal<bool>,
}

/// Follows the presses of the part marked `mark`. `options` is read on
/// every render, so its callbacks and states stay current.
pub fn use_press(mark: &AriaMark, options: PressOptions) -> Press {
    let mark_value = mark.value();
    let press = use_hook(|| Press {
        mark: CopyValue::new(mark_value),
        options: CopyValue::new(options.clone()),
        tracker: CopyValue::new(PressTracker::default()),
        is_pressed: Signal::new(false),
    });
    press.update_options(options);
    use_effect(move || {
        let mark = press.mark.peek().clone();
        register(&mark, |handlers| handlers.press = Some(press));
    });
    use_drop(move || {
        let mark = press.mark.peek().clone();
        send(&PageMessage::Finish { mark: &mark });
        unregister(&mark, |handlers| handlers.press = None);
    });
    press
}

impl Press {
    /// Whether the part shows as pressed (`data-pressed`).
    pub fn is_pressed(&self) -> bool {
        (self.is_pressed)()
    }

    fn is_disabled(&self) -> bool {
        self.options.peek().is_disabled
    }

    /// Takes the render's options; a part that becomes disabled ends its
    /// press, and the page script learns the new states.
    fn update_options(&self, next: PressOptions) {
        let previous = self.options.peek().clone();
        if previous == next {
            return;
        }
        let mut options = self.options;
        options.set(next.clone());
        let disabled_changed = previous.is_disabled != next.is_disabled;
        let focus_changed = previous.prevent_focus_on_press != next.prevent_focus_on_press;
        let states_changed = disabled_changed || focus_changed;
        if !states_changed {
            return;
        }
        let mark = self.mark.peek().clone();
        send(&PageMessage::Options {
            mark: &mark,
            disabled: next.is_disabled,
            prevent_focus: next.prevent_focus_on_press,
        });
        let is_pressing = self.tracker.peek().is_pressed();
        let cancels = next.is_disabled && is_pressing;
        if cancels {
            self.cancel();
        }
    }

    fn step(&self, step: impl FnOnce(&mut PressTracker) -> PressResponse) -> PressResponse {
        let mut tracker = self.tracker;
        let mut written = tracker.write();
        step(&mut written)
    }

    fn answer(&self, response: &PressResponse) {
        let shows_pressed = self.tracker.peek().shows_pressed();
        let was_pressed = *self.is_pressed.peek();
        if was_pressed != shows_pressed {
            let mut is_pressed = self.is_pressed;
            is_pressed.set(shows_pressed);
        }
        for callback in &response.callbacks {
            self.run(*callback);
        }
        if response.awaits_click {
            let mark = self.mark.peek().clone();
            send(&PageMessage::AwaitClick { mark: &mark });
        }
        if response.stops_listening {
            let mark = self.mark.peek().clone();
            send(&PageMessage::Finish { mark: &mark });
        }
    }

    fn run(&self, callback: PressCallback) {
        let options = self.options.peek().clone();
        let (handler, pointer) = match callback {
            PressCallback::Start(pointer) => (options.on_press_start, pointer),
            PressCallback::Up(pointer) => (options.on_press_up, pointer),
            PressCallback::End(pointer) => (options.on_press_end, pointer),
            PressCallback::Press(pointer) => (options.on_press, pointer),
        };
        if let Some(handler) = handler {
            handler.call(pointer);
        }
    }

    fn cancel(&self) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.cancel(is_disabled));
        self.answer(&response);
    }

    fn pointer_down(&self, button: i16, pointer_id: i32, pointer_type: &str, is_virtual: bool) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| {
            tracker.pointer_down(button, pointer_id, pointer_type, is_virtual, is_disabled)
        });
        self.answer(&response);
    }

    fn pointer_up(&self, button: i16, pointer_type: &str) {
        let is_disabled = self.is_disabled();
        let response =
            self.step(|tracker| tracker.pointer_up_here(button, pointer_type, is_disabled));
        self.answer(&response);
    }

    fn pointer_enter(&self, pointer_id: i32) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.pointer_enter(pointer_id, is_disabled));
        self.answer(&response);
    }

    fn pointer_leave(&self, pointer_id: i32) {
        let options = self.options.peek().clone();
        let cancels = options.cancels_on_exit;
        let is_disabled = options.is_disabled;
        let response = self.step(|tracker| tracker.pointer_leave(pointer_id, cancels, is_disabled));
        self.answer(&response);
    }

    fn page_pointer_up(&self, pointer_id: i32, button: i16, is_over_part: bool) {
        let is_disabled = self.is_disabled();
        let response = self
            .step(|tracker| tracker.page_pointer_up(pointer_id, button, is_over_part, is_disabled));
        self.answer(&response);
    }

    /// The wait for a click after a pointer release ended: a click that
    /// came cancels a press still under way; without one, the part is
    /// focused and clicked.
    fn click_unclicked(&self, was_clicked: bool) {
        let is_pressing = self.tracker.peek().is_pressed();
        if !is_pressing {
            return;
        }
        if was_clicked {
            self.cancel();
            return;
        }
        let mark = self.mark.peek().clone();
        send(&PageMessage::Click { mark: &mark });
    }

    fn click(&self, button: i16, is_virtual: bool) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.click(button, is_virtual, is_disabled));
        self.answer(&response);
    }

    fn key_down(&self, is_repeat: bool) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.key_down(is_repeat, is_disabled));
        self.answer(&response);
    }

    fn page_key_up(&self, is_repeat: bool, is_on_part: bool) {
        let is_disabled = self.is_disabled();
        let response = self.step(|tracker| tracker.page_key_up(is_repeat, is_on_part, is_disabled));
        self.answer(&response);
    }
}

/// A part's hover (`useHover`): mice and pens hover, fingers do not.
#[derive(Clone, Copy)]
pub struct Hover {
    is_disabled: CopyValue<bool>,
    tracker: CopyValue<HoverTracker>,
    is_hovered: Signal<bool>,
    pointer_type: CopyValue<String>,
}

/// Follows the hovers of the part marked `mark`.
pub fn use_hover(mark: &AriaMark, is_disabled: bool) -> Hover {
    let mark_value = mark.value();
    let hover = use_hook(|| Hover {
        is_disabled: CopyValue::new(is_disabled),
        tracker: CopyValue::new(HoverTracker::default()),
        is_hovered: Signal::new(false),
        pointer_type: CopyValue::new(String::new()),
    });
    hover.update_disabled(is_disabled);
    let registered = mark_value.clone();
    use_effect(move || register(&registered, |handlers| handlers.hover = Some(hover)));
    use_drop(move || unregister(&mark_value, |handlers| handlers.hover = None));
    hover
}

impl Hover {
    /// Whether the pointer hovers the part (`data-hovered`).
    pub fn is_hovered(&self) -> bool {
        (self.is_hovered)()
    }

    fn update_disabled(&self, next: bool) {
        let previous = *self.is_disabled.peek();
        if previous == next {
            return;
        }
        let mut is_disabled = self.is_disabled;
        is_disabled.set(next);
        if !next {
            return;
        }
        let pointer_type = self.pointer_type.peek().clone();
        self.end(&pointer_type, true);
    }

    fn pointer_enter(&self, pointer_type: &str) {
        let mut stored_type = self.pointer_type;
        stored_type.set(pointer_type.to_string());
        let is_disabled = *self.is_disabled.peek();
        let mut tracker = self.tracker;
        let started = tracker
            .write()
            .pointer_enter(pointer_type, false, is_disabled);
        if !started {
            return;
        }
        let mut is_hovered = self.is_hovered;
        is_hovered.set(true);
    }

    fn pointer_leave(&self, pointer_type: &str) {
        let is_disabled = *self.is_disabled.peek();
        if is_disabled {
            return;
        }
        self.end(pointer_type, false);
    }

    fn end(&self, pointer_type: &str, is_disabling: bool) {
        let mut stored_type = self.pointer_type;
        stored_type.set(String::new());
        let mut tracker = self.tracker;
        let ended = end_hover(&mut tracker.write(), pointer_type, is_disabling);
        if !ended {
            return;
        }
        let mut is_hovered = self.is_hovered;
        is_hovered.set(false);
    }
}

/// Ends a hover because the pointer left, or because the part became
/// disabled. Returns whether the part stopped showing as hovered.
fn end_hover(tracker: &mut HoverTracker, pointer_type: &str, is_disabling: bool) -> bool {
    if is_disabling {
        return tracker.disable(pointer_type);
    }
    tracker.pointer_leave(pointer_type, false)
}

/// Hands the text typed into the part marked `mark` to `on_input`, the
/// page keeping the part's own text (`beforeinput` stopped). The page also
/// keeps the selection collapsed in the part while it holds the focus, and
/// the part's pointer presses stay away from the pressable parts around
/// it, as a date segment's do.
pub fn use_text_input(mark: &AriaMark, on_input: Callback<TextInput>) {
    let registered = mark.value();
    let forgotten = mark.value();
    use_effect(move || register(&registered, |handlers| handlers.text_input = Some(on_input)));
    use_drop(move || unregister(&forgotten, |handlers| handlers.text_input = None));
}

/// Tells `on_change` when the focus comes into the part marked `mark` or
/// leaves it for good (`useFocusWithin`).
pub fn use_focus_within(mark: &AriaMark, on_change: Callback<bool>) {
    let registered = mark.value();
    let forgotten = mark.value();
    use_effect(move || {
        register(&registered, |handlers| {
            handlers.focus_within = Some(on_change)
        })
    });
    use_drop(move || unregister(&forgotten, |handlers| handlers.focus_within = None));
}

/// Whether the page runs on a Mac (`isMac`), once the page script runs.
pub fn is_mac() -> bool {
    ON_MAC.with(Cell::get)
}
