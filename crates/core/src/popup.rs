const PRESENT: &str = "";
const MOUSE: &str = "mouse";
const TOUCH: &str = "touch";
const PEN: &str = "pen";

pub fn open_attribute(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some(PRESENT);
    }
    None
}

pub fn closed_attribute(is_open: bool) -> Option<&'static str> {
    if is_open {
        return None;
    }
    Some(PRESENT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenChangeReason {
    None,
    TriggerPress,
    TriggerHover,
    TriggerFocus,
    OutsidePress,
    LinkPress,
    EscapeKey,
    ClosePress,
    FocusOut,
    Disabled,
    ImperativeAction,
    ItemPress,
    ListNavigation,
    CancelOpen,
    SiblingOpen,
}

impl OpenChangeReason {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionType {
    Mouse,
    Touch,
    Pen,
    Keyboard,
}

impl InteractionType {
    pub fn of_pointer_type(pointer_type: &str) -> Option<Self> {
        match pointer_type {
            MOUSE => Some(Self::Mouse),
            TOUCH => Some(Self::Touch),
            PEN => Some(Self::Pen),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseEvent<'a> {
    Key,
    Focus,
    Pointer {
        pointer_type: &'a str,
        is_virtual: bool,
    },
    Touch,
    Mouse {
        detail: i32,
    },
    Other,
}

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

pub fn is_virtual_click(detail: i32, pointer_type: &str) -> bool {
    let has_no_count = detail == 0;
    let has_no_pointer = pointer_type.is_empty();
    has_no_count && has_no_pointer
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitialFocus {
    FirstTabbable,
    Popup,
}

pub fn initial_focus(opened_with: Option<InteractionType>) -> InitialFocus {
    let is_touch = opened_with == Some(InteractionType::Touch);
    if is_touch {
        return InitialFocus::Popup;
    }
    InitialFocus::FirstTabbable
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DescriptionElement {
    #[default]
    Paragraph,
    Div,
}
