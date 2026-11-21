//! Hover intent without a DOM: when the pointer on a trigger opens its
//! popup and leaving closes it, as Base UI 1.9.0 decides it with its
//! floating-ui-react hooks `useHoverReferenceInteraction` and
//! `useHoverFloatingInteraction`, `safePolygon` and `FloatingDelayGroup`.
//!
//! A flavour listens to a popup's triggers and to the popup, and hands each
//! event to the popup's [`HoverIntent`], with the [`HoverSettings`] of the
//! moment and the [`PopupState`]. The intent answers with [`HoverAction`]s,
//! taken in order: open or close the popup, start or stop one of its
//! [`HoverTimer`]s, start or stop following the pointer over the page.
//! While it follows, each pointer move goes to
//! [`HoverIntent::pointer_moved`], which runs the [`SafePolygon`]: the way
//! from the trigger to the popup along which the popup stays open. The
//! flavour tells the intent when the popup opens or closes for any reason
//! ([`HoverIntent::opened`], [`HoverIntent::closed`]).
//!
//! A [`DelayGroup`] is a tooltip provider: once one of its popups is open,
//! the next opens at once and the first closes.
//!
//! Ported from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
//! SAS, whose floating-ui-react hooks come from Floating UI, MIT License,
//! Copyright (c) 2021-present Floating UI contributors.
//! THIRD_PARTY_NOTICES.md holds both notices.

mod delay_group;
mod intent;
mod safe_polygon;

pub use delay_group::{DelayGroup, GroupAction, GroupDelay, MemberId};
pub use intent::{
    BlockScope, HoverAction, HoverIntent, HoverSettings, HoverTimer, OpenedWith, PopupState,
    TriggerId, TriggerLeave,
};
pub use safe_polygon::{POLYGON_CLOSE_MS, PolygonMove, PolygonVerdict, SafePolygon};

/// The elements a press counts as an interaction with, as Base UI's
/// `isInteractiveElement` matches them with `closest`.
pub const INTERACTIVE_SELECTOR: &str = "button,a[href],[role=\"button\"],select,[tabindex]:not([tabindex=\"-1\"]),input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";

/// An element that opens a popup of its own: a press inside one, on an
/// interactive element, keeps a hover popup open as a click would.
pub const HAS_POPUP_SELECTOR: &str = "[aria-haspopup]";

/// The attribute of a disabled trigger, which the pointer may leave a
/// popup for without the popup staying open.
pub const TRIGGER_DISABLED_ATTRIBUTE: &str = "data-trigger-disabled";

/// The element a nested popup's pointer block covers when nothing closer
/// does, as Base UI looks it up from the trigger.
pub const ROOT_OWNER_SELECTOR: &str = "[data-rootownerid]";
