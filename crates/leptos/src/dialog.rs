//! Base UI 1.9.0's Dialog and AlertDialog for Leptos: a root that holds the
//! open state, a trigger, a portal, a backdrop, a popup, a title, a
//! description and a close button, drawn with Base UI's attributes.
//!
//! ```ignore
//! view! {
//!     <DialogRoot>
//!         <DialogTrigger>"Open"</DialogTrigger>
//!         <DialogPortal>
//!             <DialogBackdrop class="fixed inset-0"/>
//!             <DialogPopup class="fixed">
//!                 <DialogTitle>"Title"</DialogTitle>
//!                 <DialogDescription>"Description"</DialogDescription>
//!                 <DialogClose>"Close"</DialogClose>
//!             </DialogPopup>
//!         </DialogPortal>
//!     </DialogRoot>
//! }
//! ```
//!
//! The popup enters with `data-starting-style` and leaves with
//! `data-ending-style`, and stays in the page until its animations end. A
//! modal dialog locks the page's scroll, keeps the focus inside it, hides
//! the rest of the page from assistive technology and closes on Escape or
//! on a press on its backdrop. A non-modal dialog lets the Tab key out to
//! the element after its trigger, and closes when the focus leaves it,
//! unless `disable_pointer_dismissal` keeps it open. An alert dialog
//! closes only from its own buttons and Escape. A dialog opened inside
//! another one draws above it, and Escape or a press outside close only
//! the topmost. The popup takes the focus back when its focused element
//! leaves the page.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::either::Either;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::popup::{
    CloseEvent, OpenChangeReason, close_interaction, closed_attribute, is_virtual_click,
    open_attribute,
};

/// The element a description is drawn as, from `ndekoui_core::popup`.
pub use ndekoui_core::popup::DescriptionElement;
/// What opened a popup, which `initial_focus` reads.
pub use ndekoui_core::popup::InteractionType;
use web_sys::{Element, Event, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent};

use crate::button::Button;
use crate::dismiss::{DismissOptions, pointer_type_of, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrap, FocusTrapOptions, InitialFocusTarget, RestoreFocus,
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
const PORTAL_ATTRIBUTE: &str = "data-base-ui-portal";
const KEYBOARD: &str = "keyboard";
const BACKDROP_STYLE: &str = "user-select:none;-webkit-user-select:none";
const INTERNAL_BACKDROP_STYLE: &str =
    "position:fixed;inset:0;user-select:none;-webkit-user-select:none";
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

/// An element a part loads into the dialog's state.
type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

/// Chooses where the focus goes as the popup opens, from what opened it.
type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

/// The state every part of one dialog reads.
#[derive(Clone, Copy)]
pub struct DialogContext {
    open: Signal<bool>,
    internal_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    modal: bool,
    disable_pointer_dismissal: bool,
    role: &'static str,
    popup_id: StoredValue<String>,
    title_id: RwSignal<Option<String>>,
    description_id: RwSignal<Option<String>>,
    popup: ElementSignal,
    backdrop: ElementSignal,
    internal_backdrop: ElementSignal,
    trigger: ElementSignal,
    triggers: StoredValue<Vec<Element>, LocalStorage>,
    transition: TransitionPresence,
    opened_with: RwSignal<Option<InteractionType>>,
    closed_with: RwSignal<Option<InteractionType>>,
    parent: Option<NestedParent>,
    nested_open: RwSignal<u32>,
    /// The popup's `initial_focus`, read as it opens.
    initial_focus: StoredValue<Option<ChooseFocus>>,
}

/// The focus trap of one dialog, for its popup's guards.
#[derive(Clone, Copy)]
struct DialogTrap(FocusTrap);

/// What a nested dialog tells the dialog it opened from.
#[derive(Clone, Copy)]
struct NestedParent {
    nested_open: RwSignal<u32>,
}

impl DialogContext {
    /// Whether the dialog is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Opens or closes the dialog, as Base UI's `store.setOpen`, giving
    /// `on_open_change` the new state.
    pub fn set_open(&self, next: bool, event: Option<&Event>) {
        let current = self.open.get_untracked();
        if current == next {
            return;
        }
        if !next {
            let closed_with = closing_interaction(event);
            self.closed_with.set(closed_with);
        }
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(next);
        }
        self.internal_open.set(next);
    }

    /// Whether no dialog opened from this one is open.
    fn is_topmost(&self) -> bool {
        let nested_open = self.nested_open.get();
        nested_open == 0
    }

    fn is_mounted(&self) -> bool {
        self.transition.is_mounted()
    }

    fn is_trigger(&self, element: &Element) -> bool {
        let node: &web_sys::Node = element.as_ref();
        self.triggers
            .with_value(|triggers| triggers.iter().any(|trigger| trigger.contains(Some(node))))
    }

    /// Whether a press outside closes the dialog, as Base UI's dialog
    /// answers `outsidePress`: only the topmost one, from the primary
    /// button or one finger, and for a modal dialog only on its backdrop.
    fn allows_outside_press(&self, event: &Event) -> bool {
        let is_primary = is_primary_press(event);
        if !is_primary {
            return false;
        }
        let is_topmost = self.nested_open.get_untracked() == 0;
        let closes_on_press = is_topmost && !self.disable_pointer_dismissal;
        if !closes_on_press {
            return false;
        }
        if !self.modal {
            return true;
        }
        let internal = self.internal_backdrop.get_untracked();
        let backdrop = self.backdrop.get_untracked();
        let has_backdrop = internal.is_some() || backdrop.is_some();
        if !has_backdrop {
            return true;
        }
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(target) = target else {
            return false;
        };
        let is_internal = is_same(internal.as_ref(), Some(&target));
        let is_backdrop = is_same(backdrop.as_ref(), Some(&target));
        let holds_popup = self.holds_popup(&target);
        is_internal || is_backdrop || holds_popup
    }

    /// Whether the target is an ancestor of the popup other than a portal
    /// node, such as `<body>`.
    fn holds_popup(&self, target: &Element) -> bool {
        let popup = self.popup.get_untracked();
        let Some(popup) = popup else {
            return false;
        };
        let contains_popup = target.contains(Some(popup.as_ref()));
        let is_portal = target.has_attribute(PORTAL_ATTRIBUTE);
        contains_popup && !is_portal
    }
}

/// The dialog an element loads its node into.
#[derive(Clone, Copy)]
struct ElementNode {
    element: ElementSignal,
}

impl<E: ElementType> NodeRefContainer<E> for ElementNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// The popup's node: the dialog's state and its transition both follow it.
#[derive(Clone, Copy)]
struct PopupNode {
    element: ElementSignal,
    transition: TransitionPresence,
}

impl<E: ElementType> NodeRefContainer<E> for PopupNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.transition.node();
        NodeRefContainer::<E>::load(node, element);
    }
}

/// What kind of dialog a root holds.
#[derive(Clone, Copy)]
struct RootKind {
    modal: bool,
    disable_pointer_dismissal: bool,
    role: &'static str,
}

/// Groups the parts of a dialog, as Base UI's `Dialog.Root`. It draws no
/// element.
#[component]
pub fn DialogRoot(
    /// Whether the dialog is open, for a dialog the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the dialog starts open, for a dialog it controls itself.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// Whether the dialog locks the page and keeps the focus inside it.
    #[prop(optional, default = true)]
    modal: bool,
    /// Whether a press outside leaves the dialog open.
    #[prop(optional)]
    disable_pointer_dismissal: bool,
    children: Children,
) -> impl IntoView {
    let kind = RootKind {
        modal,
        disable_pointer_dismissal,
        role: DIALOG,
    };
    draw_dialog(open, default_open, on_open_change, kind, children)
}

/// Groups the parts of an alert dialog, as Base UI's `AlertDialog.Root`:
/// a modal dialog with the `alertdialog` role that a press outside never
/// closes.
#[component]
pub fn AlertDialogRoot(
    /// Whether the dialog is open, for a dialog the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the dialog starts open, for a dialog it controls itself.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the dialog opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let kind = RootKind {
        modal: true,
        disable_pointer_dismissal: true,
        role: ALERT_DIALOG,
    };
    draw_dialog(open, default_open, on_open_change, kind, children)
}

/// Starts the state of one dialog and draws `children` with it, in an
/// owner of their own, so a dialog beside this one keeps its own state.
fn draw_dialog(
    open: MaybeProp<bool>,
    default_open: bool,
    on_open_change: Option<Callback<bool>>,
    kind: RootKind,
    children: Children,
) -> impl IntoView {
    let parent = use_context::<DialogContext>();
    let internal_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let controlled = open.get();
        controlled.unwrap_or_else(|| internal_open.get())
    });
    let transition = use_transition_status(is_open);
    let popup_id = StoredValue::new(use_id());
    let nested_parent = parent.map(|parent| NestedParent {
        nested_open: parent.nested_open,
    });
    let context = DialogContext {
        open: is_open,
        internal_open,
        on_open_change,
        modal: kind.modal,
        disable_pointer_dismissal: kind.disable_pointer_dismissal,
        role: kind.role,
        popup_id,
        title_id: RwSignal::new(None),
        description_id: RwSignal::new(None),
        popup: RwSignal::new_local(None),
        backdrop: RwSignal::new_local(None),
        internal_backdrop: RwSignal::new_local(None),
        trigger: RwSignal::new_local(None),
        triggers: StoredValue::new_local(Vec::new()),
        transition,
        opened_with: RwSignal::new(None),
        closed_with: RwSignal::new(None),
        parent: nested_parent,
        nested_open: RwSignal::new(0),
        initial_focus: StoredValue::new(None),
    };
    let trap = follow_dialog(context);
    view! {
        <Provider value=context>
            <Provider value=trap>{children()}</Provider>
        </Provider>
    }
}

/// The listeners, the scroll lock, the focus trap and the nested count of
/// one dialog. Gives the focus trap its popup reads.
fn follow_dialog(context: DialogContext) -> DialogTrap {
    let popup: Signal<Option<Element>, LocalStorage> = context.popup.into();
    let is_topmost = Signal::derive(move || context.is_topmost());
    let events = Signal::derive(move || {
        let has_backdrop = context.backdrop.get().is_some();
        outside_press_events(context.modal, has_backdrop)
    });
    let allows = Callback::new(move |event: Event| context.allows_outside_press(&event));
    let is_trigger = Callback::new(move |element: Element| context.is_trigger(&element));
    let on_dismiss = Callback::new(move |(_reason, event): (OpenChangeReason, Event)| {
        context.set_open(false, Some(&event));
    });
    use_dismiss(DismissOptions {
        open: context.open,
        popup,
        escape_key: is_topmost,
        outside_press: Signal::stored(true),
        outside_press_events: events,
        allows: Some(allows),
        is_trigger: Some(is_trigger),
        is_inside_tree: None,
        on_dismiss: Some(on_dismiss),
    });
    let locks = Signal::derive(move || {
        let is_open = context.open.get();
        is_open && context.modal
    });
    use_scroll_lock(locks);
    let mounted = Signal::derive(move || context.is_mounted());
    let choose_focus = Callback::new(move |opened_with: Option<InteractionType>| {
        let chosen = context.initial_focus.get_value();
        let Some(chosen) = chosen else {
            return default_popup_focus(opened_with);
        };
        chosen.run(opened_with)
    });
    let initial_focus = FocusOnOpen::Chosen(choose_focus);
    let on_focus_out = Callback::new(move |event: ev::FocusEvent| {
        let event: &Event = event.as_ref();
        context.set_open(false, Some(event));
    });
    let trap = use_focus_trap(FocusTrapOptions {
        open: context.open,
        mounted,
        popup,
        trigger: context.trigger.into(),
        opened_with: context.opened_with.into(),
        closed_with: context.closed_with.into(),
        modal: context.modal,
        initial_focus,
        restore_focus: RestoreFocus::Popup,
        close_on_focus_out: !context.disable_pointer_dismissal,
        on_focus_out: Some(on_focus_out),
        ..FocusTrapOptions::new()
    });
    let dialog_trap = DialogTrap(trap);
    // The parent counts the dialogs open above it, as Base UI's
    // `onNestedDialogOpen` tells it.
    Effect::new(move |_| {
        let Some(parent) = context.parent else {
            return;
        };
        let is_open = context.open.get();
        let own = context.nested_open.get();
        let count = above_count(is_open, own);
        parent.nested_open.set(count);
    });
    on_cleanup(move || {
        let Some(parent) = context.parent else {
            return;
        };
        let _ = parent.nested_open.try_set(0);
    });
    Effect::new(move |_| {
        let is_mounted = context.is_mounted();
        if is_mounted {
            return;
        }
        context.popup.set(None);
        context.backdrop.set(None);
        context.internal_backdrop.set(None);
        context.nested_open.set(0);
    });
    dialog_trap
}

/// The press mode of a dialog, as Base UI's dialog answers
/// `outsidePressEvent`: intentional with a backdrop, which a modal dialog
/// always has, sloppy for a finger otherwise.
fn outside_press_events(is_modal: bool, has_backdrop: bool) -> OutsidePressEvents {
    let is_intentional = is_modal || has_backdrop;
    if is_intentional {
        return OutsidePressEvents::all(PressMode::Intentional);
    }
    OutsidePressEvents {
        mouse: PressMode::Intentional,
        touch: PressMode::Sloppy,
    }
}

fn above_count(is_open: bool, own: u32) -> u32 {
    if is_open {
        return own + 1;
    }
    0
}

/// The dialog of the part, which must be drawn inside a root.
fn use_dialog() -> DialogContext {
    let context = use_context::<DialogContext>();
    context.expect("a dialog part is drawn inside DialogRoot or AlertDialogRoot")
}

/// The focus trap of the dialog of the part.
fn use_dialog_trap() -> FocusTrap {
    let trap = use_context::<DialogTrap>();
    let trap = trap.expect("a dialog part is drawn inside DialogRoot or AlertDialogRoot");
    trap.0
}

/// A button that opens the dialog, as Base UI's `Dialog.Trigger`.
#[component]
pub fn DialogTrigger(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let context = use_dialog();
    let id = use_id();
    let node = RwSignal::new_local(None::<Element>);
    let is_active = Signal::derive(move || {
        let trigger = context.trigger.get();
        let element = node.get();
        is_same(trigger.as_ref(), element.as_ref())
    });
    let expanded = move || {
        let is_open = context.open.get();
        let opened_here = is_open && is_active.get();
        bool_text(opened_here)
    };
    let controls = move || {
        let is_open = context.open.get();
        let opened_here = is_open && is_active.get();
        if !opened_here {
            return None;
        }
        let popup_id = context.popup_id.get_value();
        Some(popup_id)
    };
    let popup_open = move || {
        let is_open = context.open.get();
        let opened_here = is_open && is_active.get();
        open_attribute(opened_here)
    };
    let last_pointer = StoredValue::new(String::new());
    let on_pointer_down = Callback::new(move |event: ev::PointerEvent| {
        let is_prevented = event.default_prevented();
        if is_prevented {
            return;
        }
        let pointer_type = event.pointer_type();
        last_pointer.set_value(pointer_type.clone());
        set_open_method(context, &pointer_type);
    });
    let on_click = Callback::new(move |event: ev::MouseEvent| {
        let pointer_type = click_interaction(&event, last_pointer);
        set_open_method(context, &pointer_type);
        let element = node.get_untracked();
        let is_open = context.open.get_untracked();
        if is_open {
            return;
        }
        context.trigger.set(element);
        let event: &Event = event.as_ref();
        context.set_open(true, Some(event));
    });
    let trigger_id = id.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let found = document().get_element_by_id(&trigger_id);
        let Some(element) = found else {
            return;
        };
        context.triggers.update_value(|triggers| {
            triggers.push(element.clone());
        });
        node.set(Some(element));
    });
    on_cleanup(move || {
        let element = node.try_get_untracked().flatten();
        let Some(element) = element else {
            return;
        };
        let _ = context.triggers.try_update_value(|triggers| {
            triggers.retain(|trigger| !is_same(Some(trigger), Some(&element)));
        });
    });
    view! {
        <Button
            class=class
            disabled=disabled
            on_click=on_click
            on_pointer_down=on_pointer_down
            attr:data-base-ui-click-trigger=PRESENT
            attr:id=id
            attr:aria-haspopup=DIALOG
            attr:aria-expanded=expanded
            attr:aria-controls=controls
            attr:data-popup-open=popup_open
        >
            {children()}
        </Button>
    }
}

/// The interaction a trigger's click reports, as Base UI's
/// `useEnhancedClickHandler` reads it.
pub(crate) fn click_interaction(
    event: &ev::MouseEvent,
    last_pointer: StoredValue<String>,
) -> String {
    let detail = event.detail();
    let is_from_key = detail == 0;
    if is_from_key {
        return KEYBOARD.to_string();
    }
    let pointer_type = pointer_type_of(event.as_ref());
    if !pointer_type.is_empty() {
        return pointer_type;
    }
    let last = last_pointer.get_value();
    last_pointer.set_value(String::new());
    last
}

/// Remembers what opens a closed dialog, as Base UI's `openMethod`.
fn set_open_method(context: DialogContext, interaction: &str) {
    let is_open = context.open.get_untracked();
    if is_open {
        return;
    }
    let opened_with = interaction_of(interaction);
    context.opened_with.set(opened_with);
}

/// The interaction a trigger's click or pointer names: `keyboard`, or a
/// pointer type.
pub(crate) fn interaction_of(name: &str) -> Option<InteractionType> {
    let is_keyboard = name == KEYBOARD;
    if is_keyboard {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(name)
}

/// Draws its children in a portal while the dialog is in the page, with
/// the transparent backdrop that catches presses outside a modal dialog,
/// as Base UI's `Dialog.Portal`.
#[component]
pub fn DialogPortal(children: ChildrenFn) -> impl IntoView {
    let context = use_dialog();
    let is_mounted = move || context.is_mounted();
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                view! {
                    <Portal>
                        {internal_backdrop(context)}
                        {children()}
                    </Portal>
                }
            }
        </Show>
    }
}

/// The transparent layer under a modal dialog's backdrop, which catches a
/// press outside and marks the portal for the page's other dialogs, as
/// Base UI's `InternalBackdrop`.
fn internal_backdrop(context: DialogContext) -> impl IntoView {
    let inert = move || {
        let is_open = context.open.get();
        closed_attribute(is_open)
    };
    let internal_node = ElementNode {
        element: context.internal_backdrop,
    };
    context.modal.then(|| {
        view! {
            <div
                node_ref=internal_node
                role=PRESENTATION
                data-base-ui-inert=PRESENT
                inert=inert
                style=INTERNAL_BACKDROP_STYLE
            ></div>
        }
    })
}

/// The overlay under the popup, as Base UI's `Dialog.Backdrop`. A dialog
/// opened inside another draws none.
#[component]
pub fn DialogBackdrop(
    /// The backdrop's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let context = use_dialog();
    let is_nested = context.parent.is_some();
    let open = move || {
        let is_open = context.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = context.open.get();
        closed_attribute(is_open)
    };
    let starting = move || context.transition.starting_style();
    let ending = move || context.transition.ending_style();
    let backdrop_node = ElementNode {
        element: context.backdrop,
    };
    (!is_nested).then(|| {
        view! {
            <div
                node_ref=backdrop_node
                role=PRESENTATION
                style=BACKDROP_STYLE
                class=move || class.get()
                data-open=open
                data-closed=closed
                data-starting-style=starting
                data-ending-style=ending
            ></div>
        }
    })
}

/// The dialog itself, between the two focus guards of its trap, as Base
/// UI's `Dialog.Popup`. Attributes given to it land on the popup.
#[component]
pub fn DialogPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Chooses where the focus goes as the popup opens, from what opened
    /// it, as Base UI's `initialFocus`; else the dialog's default.
    #[prop(into, optional)]
    initial_focus: Option<ChooseFocus>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_dialog();
    context.initial_focus.set_value(initial_focus);
    let trap = use_dialog_trap();
    let id = context.popup_id.get_value();
    let labelled_by = move || context.title_id.get();
    let described_by = move || context.description_id.get();
    let open = move || {
        let is_open = context.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = context.open.get();
        closed_attribute(is_open)
    };
    let nested = context.parent.is_some().then_some(PRESENT);
    let nested_open = move || {
        let count = context.nested_open.get();
        let has_nested = count > 0;
        has_nested.then_some(PRESENT)
    };
    let style = move || {
        let count = context.nested_open.get();
        format!("--nested-dialogs:{count}")
    };
    let starting = move || context.transition.starting_style();
    let ending = move || context.transition.ending_style();
    let popup_node = PopupNode {
        element: context.popup,
        transition: context.transition,
    };
    let keep_composite_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_composite = COMPOSITE_KEYS.contains(&key.as_str());
        if is_composite {
            event.stop_propagation();
        }
    };
    let role = context.role;
    view! {
        <AttributeInterceptor let:attrs>
            <FocusGuard on_focus=trap.before_guard()/>
            <div
                node_ref=popup_node
                id=id.clone()
                role=role
                tabindex=-1
                {..attrs}
                data-base-ui-focusable=PRESENT
                aria-labelledby=labelled_by
                aria-describedby=described_by
                style=style
                class=move || class.get()
                data-open=open
                data-closed=closed
                data-nested=nested
                data-nested-dialog-open=nested_open
                data-starting-style=starting
                data-ending-style=ending
                on:keydown=keep_composite_keys
            >
                {children()}
            </div>
            <FocusGuard on_focus=trap.after_guard()/>
        </AttributeInterceptor>
    }
}

/// The dialog's heading, which labels it, as Base UI's `Dialog.Title`.
#[component]
pub fn DialogTitle(
    /// The heading's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_dialog();
    let id = use_id();
    context.title_id.set(Some(id.clone()));
    on_cleanup(move || {
        let _ = context.title_id.try_set(None);
    });
    view! {
        <h2 id=id class=move || class.get()>
            {children()}
        </h2>
    }
}

/// The dialog's description, as Base UI's `Dialog.Description`: a `<p>`,
/// or the element `element` names, as `render={<div />}` draws it.
#[component]
pub fn DialogDescription(
    /// The description's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The element the description is drawn as.
    #[prop(optional)]
    element: DescriptionElement,
    children: Children,
) -> impl IntoView {
    let context = use_dialog();
    let id = use_id();
    context.description_id.set(Some(id.clone()));
    on_cleanup(move || {
        let _ = context.description_id.try_set(None);
    });
    let is_div = element == DescriptionElement::Div;
    if is_div {
        return Either::Right(view! {
            <div id=id class=move || class.get()>
                {children()}
            </div>
        });
    }
    Either::Left(view! {
        <p id=id class=move || class.get()>
            {children()}
        </p>
    })
}

/// A button that closes the dialog, as Base UI's `Dialog.Close`.
#[component]
pub fn DialogClose(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Runs on a click, before the dialog closes.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let context = use_dialog();
    let close = Callback::new(move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event.clone());
        }
        let event: &Event = event.as_ref();
        context.set_open(false, Some(event));
    });
    view! {
        <Button class=class disabled=disabled on_click=close>
            {children()}
        </Button>
    }
}

/// How the person closed a popup, from the event that closed it.
pub(crate) fn closing_interaction(event: Option<&Event>) -> Option<InteractionType> {
    let event = event?;
    let pointer_type = pointer_type_of(event);
    let close_event = close_event_of(event, &pointer_type);
    close_interaction(close_event, None)
}

fn close_event_of<'a>(event: &Event, pointer_type: &'a str) -> CloseEvent<'a> {
    let is_key = event.is_instance_of::<KeyboardEvent>();
    if is_key {
        return CloseEvent::Key;
    }
    let is_focus = event.is_instance_of::<web_sys::FocusEvent>();
    if is_focus {
        return CloseEvent::Focus;
    }
    let is_pointer = event.is_instance_of::<PointerEvent>();
    if is_pointer {
        let detail = click_count(event);
        let is_virtual = is_virtual_click(detail, pointer_type);
        return CloseEvent::Pointer {
            pointer_type,
            is_virtual,
        };
    }
    let is_touch = event.is_instance_of::<TouchEvent>();
    if is_touch {
        return CloseEvent::Touch;
    }
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return CloseEvent::Other;
    };
    let detail = mouse_event.detail();
    CloseEvent::Mouse { detail }
}

fn click_count(event: &Event) -> i32 {
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return 0;
    };
    mouse_event.detail()
}

/// Whether a press comes from the primary button or a single finger.
fn is_primary_press(event: &Event) -> bool {
    if let Some(touch_event) = event.dyn_ref::<TouchEvent>() {
        return is_single_touch(touch_event);
    }
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return true;
    };
    mouse_event.button() == 0
}

fn is_single_touch(event: &TouchEvent) -> bool {
    let is_end = event.type_() == "touchend";
    if is_end {
        let lifted = event.changed_touches().length() == 1;
        let none_left = event.touches().length() == 0;
        return lifted && none_left;
    }
    event.touches().length() == 1
}

fn is_same(first: Option<&Element>, second: Option<&Element>) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    let first: &web_sys::Node = first.as_ref();
    first.is_same_node(Some(second.as_ref()))
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// Whether the dialog `probe` sees is open.
    fn is_open_seen(probe: OwnerProbe) -> Option<bool> {
        let seen = probe.read::<DialogContext>();
        seen.map(|root| root.open.get_untracked())
    }

    /// Whether `probe` sees a dialog's focus trap.
    fn sees_trap(probe: OwnerProbe) -> bool {
        let seen = probe.read::<DialogTrap>();
        seen.is_some()
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <DialogRoot default_open=true>{first.keep()}</DialogRoot>
            <AlertDialogRoot>{second.keep()}</AlertDialogRoot>
            {after.keep()}
        };
        assert_eq!(is_open_seen(first), Some(true));
        assert_eq!(is_open_seen(second), Some(false));
        assert_eq!(is_open_seen(after), None);
        assert!(!sees_trap(after));
    }
}
