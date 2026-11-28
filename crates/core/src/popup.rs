//! The open and close cycle of Base UI 1.9.0's popups, without a DOM: the
//! `data-*` attributes an open or closed popup draws, why it opened or
//! closed, with what, and where the focus goes when it opens. The entry and
//! exit transition is `transition_status`'s. The dialog parts of each
//! flavour apply these answers, and any other popup can.

const PRESENT: &str = "";
const MOUSE: &str = "mouse";
const TOUCH: &str = "touch";
const PEN: &str = "pen";

/// The value of a popup's or a backdrop's `data-open`, and of a trigger's
/// `data-popup-open`: present while it is open, as Base UI's
/// `popupStateMapping` writes it.
pub fn open_attribute(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some(PRESENT);
    }
    None
}

/// The value of a popup's or a backdrop's `data-closed`: present while it
/// is closed and still in the page.
pub fn closed_attribute(is_open: bool) -> Option<&'static str> {
    if is_open {
        return None;
    }
    Some(PRESENT)
}

/// Why a popup opened or closed, as Base UI's `reason` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenChangeReason {
    /// No reason given.
    None,
    /// A press on a trigger.
    TriggerPress,
    /// The pointer entered or left a trigger that opens on hover.
    TriggerHover,
    /// A trigger that opens on focus took or lost the focus.
    TriggerFocus,
    /// A press outside the popup.
    OutsidePress,
    /// A press on a link inside the popup.
    LinkPress,
    /// The Escape key.
    EscapeKey,
    /// A press on a close part.
    ClosePress,
    /// The focus left the popup.
    FocusOut,
    /// The trigger became disabled.
    Disabled,
    /// A call from the code, not the person.
    ImperativeAction,
    /// A press on an item, as a menu item closes its menu.
    ItemPress,
    /// The arrow keys of a list, as a menu opens or a submenu closes.
    ListNavigation,
    /// A press released away from the trigger it started on.
    CancelOpen,
    /// Another popup of the same group opening, as a sibling submenu.
    SiblingOpen,
}

impl OpenChangeReason {
    /// The name Base UI gives the reason.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::TriggerPress => "trigger-press",
            Self::TriggerHover => "trigger-hover",
            Self::TriggerFocus => "trigger-focus",
            Self::OutsidePress => "outside-press",
            Self::LinkPress => "link-press",
            Self::EscapeKey => "escape-key",
            Self::ClosePress => "close-press",
            Self::FocusOut => "focus-out",
            Self::Disabled => "disabled",
            Self::ImperativeAction => "imperative-action",
            Self::ItemPress => "item-press",
            Self::ListNavigation => "list-navigation",
            Self::CancelOpen => "cancel-open",
            Self::SiblingOpen => "sibling-open",
        }
    }
}

/// What a person used to open or close a popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionType {
    /// A mouse.
    Mouse,
    /// A finger.
    Touch,
    /// A pen.
    Pen,
    /// A key, or assistive technology.
    Keyboard,
}

impl InteractionType {
    /// The interaction of a pointer event's `pointerType`; an empty or
    /// unknown type gives none.
    pub fn of_pointer_type(pointer_type: &str) -> Option<Self> {
        match pointer_type {
            MOUSE => Some(Self::Mouse),
            TOUCH => Some(Self::Touch),
            PEN => Some(Self::Pen),
            _ => None,
        }
    }
}

/// What the event that closed a popup says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseEvent<'a> {
    /// A keyboard event.
    Key,
    /// A focus event.
    Focus,
    /// A pointer event, a click included in the browsers that send clicks as
    /// pointer events. `is_virtual` marks a click from a key or from
    /// assistive technology.
    Pointer {
        /// Its `pointerType`, empty for a click without a pointer.
        pointer_type: &'a str,
        /// Whether it is a click no pointer made.
        is_virtual: bool,
    },
    /// A touch event.
    Touch,
    /// A mouse event that is not a pointer event, with its click count.
    Mouse {
        /// Its `detail`: 0 for a click from a key.
        detail: i32,
    },
    /// Any other event.
    Other,
}

/// How the person closed a popup, from the event that closed it and the
/// last interaction the page saw, as Base UI's `getEventType` reads it. A
/// popup closed from the keyboard gives the focus back with a visible ring.
pub fn close_interaction(
    event: CloseEvent,
    last: Option<InteractionType>,
) -> Option<InteractionType> {
    match event {
        CloseEvent::Key => Some(InteractionType::Keyboard),
        CloseEvent::Focus => last.or(Some(InteractionType::Keyboard)),
        CloseEvent::Pointer {
            pointer_type,
            is_virtual,
        } => pointer_interaction(pointer_type, is_virtual, last),
        CloseEvent::Touch => Some(InteractionType::Touch),
        CloseEvent::Mouse { detail } => mouse_interaction(detail, last),
        CloseEvent::Other => None,
    }
}

fn pointer_interaction(
    pointer_type: &str,
    is_virtual: bool,
    last: Option<InteractionType>,
) -> Option<InteractionType> {
    let named = InteractionType::of_pointer_type(pointer_type);
    if named.is_some() {
        return named;
    }
    if is_virtual {
        return Some(InteractionType::Keyboard);
    }
    last.or(Some(InteractionType::Mouse))
}

fn mouse_interaction(detail: i32, last: Option<InteractionType>) -> Option<InteractionType> {
    if last.is_some() {
        return last;
    }
    let is_from_key = detail == 0;
    if is_from_key {
        return Some(InteractionType::Keyboard);
    }
    Some(InteractionType::Mouse)
}

/// Whether a click came from a key or assistive technology rather than a
/// pointer, as Base UI's `isVirtualClick` reads it outside Android: no
/// click count and no pointer type.
pub fn is_virtual_click(detail: i32, pointer_type: &str) -> bool {
    let has_no_count = detail == 0;
    let has_no_pointer = pointer_type.is_empty();
    has_no_count && has_no_pointer
}

/// The element that takes the focus when a popup opens, as Base UI's
/// default `initialFocus` chooses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitialFocus {
    /// The popup's first tabbable element, or the popup when it has none.
    FirstTabbable,
    /// The popup itself, so a touch does not raise the virtual keyboard.
    Popup,
}

/// The initial focus of a popup opened with `opened_with`.
pub fn initial_focus(opened_with: Option<InteractionType>) -> InitialFocus {
    let is_touch = opened_with == Some(InteractionType::Touch);
    if is_touch {
        return InitialFocus::Popup;
    }
    InitialFocus::FirstTabbable
}

/// The element a popup's description is drawn as. Base UI draws a `<p>`;
/// `render={<div />}` draws a `<div>`, which may hold blocks such as lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DescriptionElement {
    /// A `<p>`, Base UI's default.
    #[default]
    Paragraph,
    /// A `<div>`, for a description made of blocks.
    Div,
}
