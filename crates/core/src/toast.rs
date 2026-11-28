//! The toasts of the `sonner` package 2.0.8, which ndekoui's `Toaster`
//! shows, without a DOM: the ids and the history `toast()` keeps, where each
//! toast of a stack sits and the styles that place it, the close timer that
//! pauses while the stack is open, the swipe that dismisses a toast, and the
//! hotkey that opens the stack.
//!
//! Each flavour's `toast` part keeps the toasts' content, measures them,
//! follows the pointer and the keys, hands the numbers to these rules and
//! writes their answers back.

use std::collections::HashSet;
use std::fmt;

/// How many toasts of a stack show at once: `VISIBLE_TOASTS_AMOUNT`.
pub const VISIBLE_TOASTS: usize = 3;

/// The room between the page's edges and a stack: `VIEWPORT_OFFSET`.
pub const VIEWPORT_OFFSET: &str = "24px";

/// The same room on a page at most 600 pixels wide.
pub const MOBILE_VIEWPORT_OFFSET: &str = "16px";

/// How long a toast stays, in milliseconds: `TOAST_LIFETIME`.
pub const TOAST_LIFETIME_MS: f64 = 4000.0;

/// How wide a toast is: `TOAST_WIDTH`, in pixels.
pub const TOAST_WIDTH: &str = "356px";

/// The room between two toasts of an open stack, in pixels: `GAP`.
pub const GAP: f64 = 14.0;

/// How far, in pixels, a swipe goes to dismiss a toast: `SWIPE_THRESHOLD`.
pub const SWIPE_THRESHOLD: f64 = 45.0;

/// How fast, in pixels a millisecond, a shorter swipe dismisses a toast.
pub const SWIPE_VELOCITY: f64 = 0.11;

/// How long a dismissed toast plays its exit before it leaves the stack, in
/// milliseconds: `TIME_BEFORE_UNMOUNT`.
pub const TIME_BEFORE_UNMOUNT_MS: u64 = 200;

/// The name of the stacks' region, ahead of its hotkey.
pub const CONTAINER_ARIA_LABEL: &str = "Notifications";

/// The name of a toast's close button.
pub const CLOSE_BUTTON_ARIA_LABEL: &str = "Close toast";

/// The keys that open the stacks and focus them: Alt and T.
pub const DEFAULT_HOTKEY: [&str; 2] = ["altKey", "KeyT"];

/// How many toasts, dismissed ones first, the history keeps.
const MAX_HISTORY_SIZE: usize = 100;

/// A toast's id: the caller's, or the next number.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ToastId {
    /// A number, as the ids `toast()` hands out.
    Number(u64),
    /// The caller's own text.
    Text(String),
}

impl fmt::Display for ToastId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => write!(formatter, "{number}"),
            Self::Text(text) => formatter.write_str(text),
        }
    }
}

impl From<u64> for ToastId {
    fn from(number: u64) -> Self {
        Self::Number(number)
    }
}

impl From<&str> for ToastId {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl From<String> for ToastId {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// What kind of message a toast carries: its `data-type`, its icon and its
/// classes. A toast of none is a plain message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastType {
    /// Set when a promise resolves to content of its own.
    Default,
    Success,
    Info,
    Warning,
    Error,
    /// Waits for a promise: no timer, a spinner for its icon.
    Loading,
}

impl ToastType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Loading => "loading",
        }
    }
}

/// The key of a toast's classes in `classNames`: its type, or `default`.
pub fn class_key(kind: Option<ToastType>) -> &'static str {
    let Some(kind) = kind else {
        return ToastType::Default.as_str();
    };
    kind.as_str()
}

/// Classes for a toast's parts, from its `Toaster` or for one toast:
/// sonner's `classNames`. A kind's class (`success`, `default` for a toast
/// without a kind...) goes on the toast.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastClassNames {
    pub toast: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub loader: Option<String>,
    pub close_button: Option<String>,
    pub cancel_button: Option<String>,
    pub action_button: Option<String>,
    pub success: Option<String>,
    pub error: Option<String>,
    pub info: Option<String>,
    pub warning: Option<String>,
    pub loading: Option<String>,
    pub default: Option<String>,
    pub content: Option<String>,
    pub icon: Option<String>,
}

impl ToastClassNames {
    /// The class of a kind of toast.
    pub fn of_kind(&self, kind: Option<ToastType>) -> Option<&str> {
        let class = match class_key(kind) {
            "success" => &self.success,
            "error" => &self.error,
            "info" => &self.info,
            "warning" => &self.warning,
            "loading" => &self.loading,
            _ => &self.default,
        };
        class.as_deref()
    }
}

/// Settings every toast of a `Toaster` starts from: sonner's
/// `toastOptions`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastDefaults {
    pub class: Option<String>,
    pub description_class: Option<String>,
    pub style: Option<String>,
    pub unstyled: Option<bool>,
    pub class_names: Option<ToastClassNames>,
    pub cancel_button_style: Option<String>,
    pub action_button_style: Option<String>,
    pub close_button_aria_label: Option<String>,
    pub duration: Option<f64>,
    pub close_button: Option<bool>,
}

/// A stack's colour scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToasterTheme {
    #[default]
    Light,
    Dark,
    /// The system's, as `prefers-color-scheme` reads it.
    System,
}

impl ToasterTheme {
    /// The stack's `data-sonner-theme`: a `System` theme follows the
    /// system's scheme.
    pub fn name(self, is_system_dark: bool) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System if is_system_dark => "dark",
            Self::System => "light",
        }
    }
}

/// The direction of a stack's text: its `dir`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToasterDir {
    Ltr,
    Rtl,
    /// The page's direction.
    Auto,
}

/// Where a stack sits on the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl ToastPosition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::TopCenter => "top-center",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomCenter => "bottom-center",
            Self::BottomRight => "bottom-right",
        }
    }

    /// The position a `top-right` name gives.
    pub fn named(name: &str) -> Option<Self> {
        let position = match name {
            "top-left" => Self::TopLeft,
            "top-center" => Self::TopCenter,
            "top-right" => Self::TopRight,
            "bottom-left" => Self::BottomLeft,
            "bottom-center" => Self::BottomCenter,
            "bottom-right" => Self::BottomRight,
            _ => return None,
        };
        Some(position)
    }

    /// The edge it sits on: `top` or `bottom`, its `data-y-position`.
    pub fn y(self) -> &'static str {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => "top",
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => "bottom",
        }
    }

    /// Its side: `left`, `center` or `right`, its `data-x-position`.
    pub fn x(self) -> &'static str {
        match self {
            Self::TopLeft | Self::BottomLeft => "left",
            Self::TopCenter | Self::BottomCenter => "center",
            Self::TopRight | Self::BottomRight => "right",
        }
    }
}

/// The history `toast()` writes to and the stacks read: every toast still
/// shown or recently dismissed, oldest first, with the ids it hands out.
/// It keeps the flavour's own records, which carry the content.
#[derive(Clone, Debug)]
pub struct ToastHistory<R> {
    toasts: Vec<R>,
    dismissed: HashSet<ToastId>,
    pending: HashSet<ToastId>,
    next_number: u64,
}

impl<R> Default for ToastHistory<R> {
    fn default() -> Self {
        Self {
            toasts: Vec::new(),
            dismissed: HashSet::new(),
            pending: HashSet::new(),
            next_number: 1,
        }
    }
}

/// A record the history keeps: it knows its id.
pub trait HasToastId {
    fn toast_id(&self) -> &ToastId;
}

/// What `create` did.
#[derive(Clone, Debug, PartialEq)]
pub struct Created<R> {
    /// The record to hand the stacks.
    pub record: R,
    /// Whether a dismissal waiting for the next frame was called off: the
    /// flavour cancels that frame.
    pub cancels_dismissal: bool,
}

/// What `dismiss` asks the stacks to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dismissal {
    /// Remove these toasts now.
    All(Vec<ToastId>),
    /// Remove this toast on the next frame, calling off the frame already
    /// waiting for it when `replaces_pending`.
    Next { id: ToastId, replaces_pending: bool },
}

impl<R: Clone + HasToastId> ToastHistory<R> {
    /// The id of a new toast: the caller's, unless it is empty text, or the
    /// next number.
    pub fn id_for(&mut self, given: Option<ToastId>) -> ToastId {
        let usable = given.filter(is_usable_id);
        if let Some(id) = usable {
            return id;
        }
        let number = self.next_number;
        self.next_number += 1;
        ToastId::Number(number)
    }

    /// Adds a toast, or updates the shown one with the same id. `build`
    /// receives that toast, if any, to merge the new fields into.
    pub fn create(&mut self, id: &ToastId, build: impl FnOnce(Option<&R>) -> R) -> Created<R> {
        let cancels_dismissal = self.pending.remove(id);
        if cancels_dismissal {
            self.dismissed.remove(id);
        }
        let was_dismissed = self.dismissed.remove(id);
        if was_dismissed {
            self.toasts.retain(|toast| toast.toast_id() != id);
        }
        let position = self.toasts.iter().position(|toast| toast.toast_id() == id);
        let Some(position) = position else {
            let record = build(None);
            self.toasts.push(record.clone());
            self.trim_history();
            return Created {
                record,
                cancels_dismissal,
            };
        };
        let record = build(Some(&self.toasts[position]));
        self.toasts[position] = record.clone();
        Created {
            record,
            cancels_dismissal,
        }
    }

    /// Dismisses one toast, or every shown one.
    pub fn dismiss(&mut self, id: Option<ToastId>) -> Dismissal {
        let Some(id) = id else {
            let shown = self.shown_ids();
            for id in &shown {
                self.dismissed.insert(id.clone());
            }
            return Dismissal::All(shown);
        };
        self.dismissed.insert(id.clone());
        let replaces_pending = !self.pending.insert(id.clone());
        Dismissal::Next {
            id,
            replaces_pending,
        }
    }

    /// The frame that a dismissal waited for has come.
    pub fn dismissal_sent(&mut self, id: &ToastId) {
        self.pending.remove(id);
    }

    /// The toasts not dismissed, oldest first: what a stack shows when it
    /// starts listening.
    pub fn shown(&self) -> Vec<R> {
        let mut shown = Vec::new();
        for toast in &self.toasts {
            let is_dismissed = self.dismissed.contains(toast.toast_id());
            if !is_dismissed {
                shown.push(toast.clone());
            }
        }
        shown
    }

    /// Every toast kept, oldest first: `toast.getHistory()`.
    pub fn all(&self) -> &[R] {
        &self.toasts
    }

    fn shown_ids(&self) -> Vec<ToastId> {
        let mut ids = Vec::new();
        for toast in &self.toasts {
            let id = toast.toast_id();
            let is_dismissed = self.dismissed.contains(id);
            if !is_dismissed {
                ids.push(id.clone());
            }
        }
        ids
    }

    /// Drops the oldest dismissed toasts past the history's size, never one
    /// still shown.
    fn trim_history(&mut self) {
        let extra = self.toasts.len().saturating_sub(MAX_HISTORY_SIZE);
        let mut to_remove = extra;
        if to_remove == 0 {
            return;
        }
        let dismissed = &mut self.dismissed;
        self.toasts.retain(|toast| {
            let id = toast.toast_id();
            let can_drop = to_remove > 0 && dismissed.contains(id);
            if can_drop {
                dismissed.remove(id);
                to_remove -= 1;
                return false;
            }
            true
        });
    }
}

fn is_usable_id(id: &ToastId) -> bool {
    match id {
        ToastId::Number(_) => true,
        ToastId::Text(text) => !text.is_empty(),
    }
}
