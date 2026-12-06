//! Base UI 1.9.0's Dialog and AlertDialog for Dioxus: a root that holds the
//! open state, a trigger, a portal, a backdrop, a popup, a title, a
//! description and a close button, drawn with Base UI's attributes.
//!
//! ```ignore
//! rsx! {
//!     DialogRoot {
//!         DialogTrigger { "Open" }
//!         DialogPortal {
//!             DialogBackdrop { class: "fixed inset-0" }
//!             DialogPopup { class: "fixed",
//!                 DialogTitle { "Title" }
//!                 DialogDescription { "Description" }
//!                 DialogClose { "Close" }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! The popup enters with `data-starting-style` and leaves with
//! `data-ending-style`, and stays in the page until its animations end. The
//! dialog is modal: it locks the page's scroll, keeps the focus inside it,
//! hides the rest of the page from assistive technology and closes on
//! Escape or on a press on its backdrop, unless `disable_pointer_dismissal`
//! keeps it open. An alert dialog closes only from its own buttons and
//! Escape. A dialog opened inside another one draws above it, and Escape or
//! a press outside close only the topmost. The popup takes the focus back
//! when its focused element leaves the page.

use dioxus::prelude::*;
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::popup::{CloseEvent, close_interaction, closed_attribute, open_attribute};

/// The element a description is drawn as, from `ndekoui_core::popup`.
pub use ndekoui_core::popup::DescriptionElement;
/// What opened a popup, which `initial_focus` reads.
pub use ndekoui_core::popup::InteractionType;

use crate::button::Button;
use crate::dismiss::{DismissOptions, Dismissal, OutsidePressFilter, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, RestoreFocus,
    default_popup_focus, use_focus_trap,
};
use crate::id::use_id;
use crate::motion::{TransitionPresence, use_transition_status};
use crate::portal::Portal;
use crate::scroll_lock::use_scroll_lock;

const DIALOG: &str = "dialog";
const ALERT_DIALOG: &str = "alertdialog";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";
const BACKDROP_STYLE: &str = "user-select:none;-webkit-user-select:none";
const INTERNAL_BACKDROP_STYLE: &str =
    "position:fixed;inset:0;user-select:none;-webkit-user-select:none";
const BACKDROP_SUFFIX: &str = "-backdrop";
const INTERNAL_BACKDROP_SUFFIX: &str = "-internal-backdrop";
/// The keys a composite widget moves with, kept inside the popup as Base
/// UI's `COMPOSITE_KEYS`.
const COMPOSITE_KEYS: [&str; 6] = [
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Home",
    "End",
];

/// The state every part of one dialog reads.
#[derive(Clone, Copy)]
pub struct DialogContext {
    open: Memo<bool>,
    internal_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    disable_pointer_dismissal: bool,
    role: &'static str,
    popup_id: CopyValue<String>,
    title_id: Signal<Option<String>>,
    description_id: Signal<Option<String>>,
    popup_in_page: Signal<bool>,
    trigger: Signal<Option<String>>,
    triggers: Signal<Vec<String>>,
    transition: TransitionPresence,
    opened_with: Signal<Option<InteractionType>>,
    closed_with: Signal<Option<InteractionType>>,
    parent_nested_open: Option<Signal<u32>>,
    nested_open: Signal<u32>,
    /// The popup's `initial_focus`, read as it opens.
    initial_focus: CopyValue<Option<ChooseFocus>>,
}

/// Chooses where the focus goes as the popup opens, from what opened it.
type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

impl DialogContext {
    /// Whether the dialog is open.
    pub fn is_open(&self) -> bool {
        (self.open)()
    }

    /// Opens or closes the dialog from the code, as Base UI's
    /// `store.setOpen`, giving `on_open_change` the new state.
    pub fn set_open(&self, next: bool) {
        self.change(next, None);
    }

    /// Opens or closes the dialog, noting what closed it, so the focus goes
    /// back with a ring after a key.
    fn change(&self, next: bool, closed_with: Option<InteractionType>) {
        let current = *self.open.peek();
        if current == next {
            return;
        }
        if !next {
            let mut closing = self.closed_with;
            closing.set(closed_with);
        }
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call(next);
        }
        let mut internal_open = self.internal_open;
        internal_open.set(next);
    }

    /// The id of the popup's element.
    fn popup_id(&self) -> String {
        self.popup_id.cloned()
    }

    fn backdrop_id(&self) -> String {
        let popup_id = self.popup_id();
        format!("{popup_id}{BACKDROP_SUFFIX}")
    }

    fn internal_backdrop_id(&self) -> String {
        let popup_id = self.popup_id();
        format!("{popup_id}{INTERNAL_BACKDROP_SUFFIX}")
    }

    /// The popup's id once its element is in the page, for the scripts.
    fn shown_popup_id(&self) -> Option<String> {
        let is_in_page = (self.popup_in_page)();
        if !is_in_page {
            return None;
        }
        let popup_id = self.popup_id();
        Some(popup_id)
    }

    fn is_nested(&self) -> bool {
        self.parent_nested_open.is_some()
    }
}

/// What kind of dialog a root holds.
#[derive(Clone, Copy)]
struct RootKind {
    disable_pointer_dismissal: bool,
    role: &'static str,
}

/// Groups the parts of a modal dialog, as Base UI's `Dialog.Root`. It draws
/// no element.
#[component]
pub fn DialogRoot(
    /// Whether the dialog is open, for a dialog the caller controls.
    open: Option<bool>,
    /// Whether the dialog starts open, for a dialog it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// Whether a press outside leaves the dialog open.
    #[props(default)]
    disable_pointer_dismissal: bool,
    children: Element,
) -> Element {
    let kind = RootKind {
        disable_pointer_dismissal,
        role: DIALOG,
    };
    use_dialog_root(open, default_open, on_open_change, kind);
    rsx! {
        {children}
    }
}

/// Groups the parts of an alert dialog, as Base UI's `AlertDialog.Root`:
/// a modal dialog with the `alertdialog` role that a press outside never
/// closes.
#[component]
pub fn AlertDialogRoot(
    /// Whether the dialog is open, for a dialog the caller controls.
    open: Option<bool>,
    /// Whether the dialog starts open, for a dialog it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let kind = RootKind {
        disable_pointer_dismissal: true,
        role: ALERT_DIALOG,
    };
    use_dialog_root(open, default_open, on_open_change, kind);
    rsx! {
        {children}
    }
}

/// Makes the state of one dialog, shares it with its parts, and follows
/// it.
fn use_dialog_root(
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    kind: RootKind,
) {
    let parent = try_use_context::<DialogContext>();
    let internal_open = use_signal(|| default_open);
    let is_open = use_memo(use_reactive((&open,), move |(open,)| {
        controlled_or(open, internal_open)
    }));
    let transition = use_transition_status(is_open());
    let popup_id = use_id();
    let parent_nested_open = parent.map(|parent| parent.nested_open);
    let context = use_context_provider(|| DialogContext {
        open: is_open,
        internal_open,
        on_open_change: CopyValue::new(None),
        disable_pointer_dismissal: kind.disable_pointer_dismissal,
        role: kind.role,
        popup_id: CopyValue::new(popup_id),
        title_id: Signal::new(None),
        description_id: Signal::new(None),
        popup_in_page: Signal::new(false),
        trigger: Signal::new(None),
        triggers: Signal::new(Vec::new()),
        transition,
        opened_with: Signal::new(None),
        closed_with: Signal::new(None),
        parent_nested_open,
        nested_open: Signal::new(0),
        initial_focus: CopyValue::new(None),
    });
    let mut latest_handler = context.on_open_change;
    latest_handler.set(on_open_change);
    follow_dialog(context);
}

/// The caller's state when it holds one, the dialog's own otherwise.
fn controlled_or(open: Option<bool>, internal_open: Signal<bool>) -> bool {
    match open {
        Some(open) => open,
        None => internal_open(),
    }
}

/// The dismissal, the scroll lock, the focus trap and the nested count of
/// one dialog.
fn follow_dialog(context: DialogContext) {
    let is_open = context.is_open();
    let nested_open = (context.nested_open)();
    let is_topmost = nested_open == 0;
    let closes_on_press = is_topmost && !context.disable_pointer_dismissal;
    let shown_popup = context.shown_popup_id();
    let trigger_ids = context.triggers.read().clone();
    let backdrop_ids = vec![context.internal_backdrop_id(), context.backdrop_id()];
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let closed_with = close_interaction(close_event, None);
        context.change(false, closed_with);
    });
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: shown_popup.clone(),
        trigger_ids,
        escape_key: is_topmost,
        outside_press: closes_on_press,
        outside_press_events: OutsidePressEvents::all(PressMode::Intentional),
        filter: OutsidePressFilter {
            primary_only: true,
            backdrop_ids: Some(backdrop_ids),
        },
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    use_scroll_lock(is_open);
    let chosen = use_callback(move |opened_with: Option<InteractionType>| {
        let popup_choice = context.initial_focus.cloned();
        let Some(popup_choice) = popup_choice else {
            return default_popup_focus(opened_with);
        };
        popup_choice.call(opened_with)
    });
    let is_mounted = context.transition.is_mounted();
    use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted: is_mounted,
        popup_id: shown_popup,
        trigger_id: (context.trigger)(),
        opened_with: (context.opened_with)(),
        closed_with: (context.closed_with)(),
        initial_focus: FocusOnOpen::Chosen(chosen),
        restore_focus: RestoreFocus::Popup,
        close_on_focus_out: !context.disable_pointer_dismissal,
        ..FocusTrapOptions::new()
    });
    // The parent counts the dialogs open above it, as Base UI's
    // `onNestedDialogOpen` tells it. Effects run once the page has the
    // render, and never on the server.
    use_effect(move || {
        let Some(mut parent_count) = context.parent_nested_open else {
            return;
        };
        let is_open = context.is_open();
        let own = (context.nested_open)();
        let count = above_count(is_open, own);
        parent_count.set(count);
    });
    use_drop(move || {
        let Some(mut parent_count) = context.parent_nested_open else {
            return;
        };
        let written = parent_count.try_write();
        if let Ok(mut count) = written {
            *count = 0;
        }
    });
    let forget = use_reactive((&is_mounted,), move |(is_mounted,)| {
        if is_mounted {
            return;
        }
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(false);
        let mut nested = context.nested_open;
        nested.set(0);
    });
    use_effect(forget);
}

/// The number of dialogs open from the parent: this one and those above
/// it, or none once it is closed.
fn above_count(is_open: bool, own: u32) -> u32 {
    if is_open {
        return own + 1;
    }
    0
}

/// The dialog of the part, which must be drawn inside a root.
fn use_dialog() -> DialogContext {
    let context = try_use_context::<DialogContext>();
    context.expect("a dialog part is drawn inside DialogRoot or AlertDialogRoot")
}

/// A button that opens the dialog, as Base UI's `Dialog.Trigger`. Other
/// attributes reach the `<button>` through `attributes`.
#[component]
pub fn DialogTrigger(
    /// The classes of the button.
    #[props(into)]
    class: Option<String>,
    /// Whether the button ignores the user.
    #[props(default)]
    disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let mut last_pointer = use_signal(String::new);
    let registered = id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut triggers = context.triggers;
        let id = registered.clone();
        triggers.write().push(id);
    });
    let removed = id.clone();
    use_drop(move || {
        let mut triggers = context.triggers;
        let written = triggers.try_write();
        if let Ok(mut triggers) = written {
            triggers.retain(|trigger| *trigger != removed);
        }
    });
    let active_trigger = (context.trigger)();
    let is_active = active_trigger.as_deref() == Some(id.as_str());
    let is_open = context.is_open();
    let opened_here = is_open && is_active;
    let expanded = bool_text(opened_here);
    let controls = opened_here.then(|| context.popup_id());
    let popup_open = open_attribute(opened_here);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type.clone());
        set_open_method(context, &pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let clicked = id.clone();
    let click = move |_event: MouseEvent| {
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        set_open_method(context, &pointer_type);
        let is_open = *context.open.peek();
        if is_open {
            return;
        }
        let mut trigger = context.trigger;
        trigger.set(Some(clicked.clone()));
        context.change(true, None);
    };
    rsx! {
        Button {
            class,
            disabled,
            onclick: click,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            "data-base-ui-click-trigger": PRESENT,
            id,
            "aria-haspopup": DIALOG,
            "aria-expanded": expanded,
            "aria-controls": controls,
            "data-popup-open": popup_open,
            attributes,
            {children}
        }
    }
}

/// Notes what opens the dialog, while it is closed: the pointer that
/// pressed the trigger, or a key when no pointer did.
fn set_open_method(context: DialogContext, pointer_type: &str) {
    let is_open = *context.open.peek();
    if is_open {
        return;
    }
    let opened_with = interaction_of(pointer_type);
    let mut opening = context.opened_with;
    opening.set(opened_with);
}

/// The interaction of a press: its pointer, or a key when it has none.
fn interaction_of(pointer_type: &str) -> Option<InteractionType> {
    let is_from_key = pointer_type.is_empty();
    if is_from_key {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(pointer_type)
}

/// Draws the dialog's parts at the end of the page while the popup is in
/// it, as Base UI's `Dialog.Portal`, with the internal backdrop that takes
/// presses outside the popup.
#[component]
pub fn DialogPortal(children: Element) -> Element {
    let context = use_dialog();
    let is_mounted = context.transition.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    let is_open = context.is_open();
    let inert = closed_attribute(is_open);
    let internal_id = context.internal_backdrop_id();
    rsx! {
        Portal {
            div {
                id: internal_id,
                role: PRESENTATION,
                "data-base-ui-inert": PRESENT,
                "inert": inert,
                style: INTERNAL_BACKDROP_STYLE,
            }
            {children}
        }
    }
}

/// The layer under the popup, as Base UI's `Dialog.Backdrop`. A dialog
/// opened from another one draws none, so the page dims once.
#[component]
pub fn DialogBackdrop(
    /// The classes of the backdrop.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_dialog();
    let is_nested = context.is_nested();
    if is_nested {
        return rsx! {};
    }
    let is_open = context.is_open();
    let open = open_attribute(is_open);
    let closed = closed_attribute(is_open);
    let transition = context.transition;
    let id = context.backdrop_id();
    rsx! {
        div {
            id,
            role: PRESENTATION,
            style: BACKDROP_STYLE,
            class,
            "data-open": open,
            "data-closed": closed,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            ..attributes,
        }
    }
}

/// The dialog's box, as Base UI's `Dialog.Popup`, between the two guards
/// that keep the Tab key inside it. Other attributes reach the `<div>`
/// through `attributes`.
#[component]
pub fn DialogPopup(
    /// The classes of the popup.
    #[props(into)]
    class: Option<String>,
    /// Chooses where the focus goes as the popup opens, from what opened
    /// it, as Base UI's `initialFocus`; else the dialog's default.
    initial_focus: Option<ChooseFocus>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let mut chosen_focus = context.initial_focus;
    chosen_focus.set(initial_focus);
    let id = context.popup_id();
    let labelled_by = (context.title_id)();
    let described_by = (context.description_id)();
    let is_open = context.is_open();
    let open = open_attribute(is_open);
    let closed = closed_attribute(is_open);
    let is_nested = context.is_nested();
    let nested = is_nested.then_some(PRESENT);
    let count = (context.nested_open)();
    let has_nested = count > 0;
    let nested_open = has_nested.then_some(PRESENT);
    let style = format!("--nested-dialogs:{count}");
    let transition = context.transition;
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(true);
    };
    let keep_composite_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_composite = COMPOSITE_KEYS.contains(&key.as_str());
        if is_composite {
            event.stop_propagation();
        }
    };
    rsx! {
        FocusGuard {}
        div {
            id,
            role: context.role,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            style,
            class,
            "data-open": open,
            "data-closed": closed,
            "data-nested": nested,
            "data-nested-dialog-open": nested_open,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            onkeydown: keep_composite_keys,
            ..attributes,
            {children}
        }
        FocusGuard {}
    }
}

/// The dialog's heading, as Base UI's `Dialog.Title`: an `<h2>` that labels
/// the popup.
#[component]
pub fn DialogTitle(
    /// The classes of the heading.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let label = use_named_part(context.title_id, id.clone());
    rsx! {
        h2 { id: label, class, ..attributes, {children} }
    }
}

/// The dialog's text, as Base UI's `Dialog.Description`: a `<p>` that
/// describes the popup, or the element `element` names, as
/// `render={<div />}` draws it.
#[component]
pub fn DialogDescription(
    /// The classes of the description.
    #[props(into)]
    class: Option<String>,
    /// The element the description is drawn as.
    #[props(default)]
    element: DescriptionElement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let description = use_named_part(context.description_id, id.clone());
    let is_div = element == DescriptionElement::Div;
    if is_div {
        return rsx! {
            div { id: description, class, ..attributes, {children} }
        };
    }
    rsx! {
        p { id: description, class, ..attributes, {children} }
    }
}

/// Gives the popup the id of its title or description while the part is
/// drawn, and returns that id.
fn use_named_part(slot: Signal<Option<String>>, id: String) -> String {
    let named = id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut slot = slot;
        slot.set(Some(named.clone()));
    });
    use_drop(move || {
        let mut slot = slot;
        let written = slot.try_write();
        if let Ok(mut current) = written {
            *current = None;
        }
    });
    id
}

/// A button that closes the dialog, as Base UI's `Dialog.Close`. Other
/// attributes reach the `<button>` through `attributes`.
#[component]
pub fn DialogClose(
    /// The classes of the button.
    #[props(into)]
    class: Option<String>,
    /// Whether the button ignores the user.
    #[props(default)]
    disabled: bool,
    /// Runs on `click`, before the dialog closes.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let mut last_pointer = use_signal(String::new);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let close = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        let is_virtual = pointer_type.is_empty();
        let close_event = CloseEvent::Pointer {
            pointer_type: &pointer_type,
            is_virtual,
        };
        let closed_with = close_interaction(close_event, None);
        context.change(false, closed_with);
    };
    rsx! {
        Button {
            class,
            disabled,
            onclick: close,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            attributes,
            {children}
        }
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}
