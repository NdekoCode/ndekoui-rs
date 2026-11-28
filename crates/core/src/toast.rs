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

use crate::js::js_number;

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

/// A toast's measured height, newest first in a stack's list.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastHeight {
    pub id: ToastId,
    pub height: f64,
    /// The toast's own position, if it has one.
    pub position: Option<ToastPosition>,
}

/// A toast that has just mounted adds its height ahead of the others.
pub fn add_height(heights: &mut Vec<ToastHeight>, entry: ToastHeight) {
    heights.insert(0, entry);
}

/// Updates a toast's height, or adds it ahead of the others when missing.
pub fn set_height(heights: &mut Vec<ToastHeight>, entry: ToastHeight) {
    let existing = heights.iter_mut().find(|height| height.id == entry.id);
    let Some(existing) = existing else {
        add_height(heights, entry);
        return;
    };
    existing.height = entry.height;
}

/// A toast leaving takes its height out of the list.
pub fn remove_height(heights: &mut Vec<ToastHeight>, id: &ToastId) {
    heights.retain(|height| &height.id != id);
}

/// Where a toast's height sits in the list, or -1 before it is measured,
/// as `heights.findIndex(...) || 0` reads.
pub fn height_index(heights: &[ToastHeight], id: &ToastId) -> isize {
    let found = heights.iter().position(|height| &height.id == id);
    let Some(found) = found else {
        return -1;
    };
    found as isize
}

/// How far a toast sits from its stack's edge once the stack opens: the
/// heights of the newer toasts and a gap after each.
pub fn toast_offset(heights: &[ToastHeight], height_index: isize, gap: f64) -> f64 {
    let mut before = 0.0;
    for (index, height) in heights.iter().enumerate() {
        let is_before = (index as isize) < height_index;
        if is_before {
            before += height.height;
        }
    }
    let gaps = height_index as f64 * gap;
    gaps + before
}

/// The height of the newest toast, which the closed stack gives the others.
pub fn front_toast_height(heights: &[ToastHeight]) -> f64 {
    let Some(front) = heights.first() else {
        return 0.0;
    };
    let is_set = front.height != 0.0 && !front.height.is_nan();
    if !is_set {
        return 0.0;
    }
    front.height
}

/// What a stack's room from the page's edges is: one value for every edge,
/// or a value per edge, the others at the default.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ViewportOffset {
    #[default]
    Default,
    All(String),
    Edges {
        top: Option<String>,
        right: Option<String>,
        bottom: Option<String>,
        left: Option<String>,
    },
}

const EDGES: [&str; 4] = ["top", "right", "bottom", "left"];

/// The `--offset-*` and `--mobile-offset-*` properties of a stack, as
/// `assignOffset` writes them.
pub fn offset_properties(
    offset: &ViewportOffset,
    mobile_offset: &ViewportOffset,
) -> Vec<(String, String)> {
    let mut properties = Vec::new();
    push_offsets(&mut properties, "--offset", offset, VIEWPORT_OFFSET);
    let mobile_prefix = "--mobile-offset";
    push_offsets(
        &mut properties,
        mobile_prefix,
        mobile_offset,
        MOBILE_VIEWPORT_OFFSET,
    );
    properties
}

fn push_offsets(
    properties: &mut Vec<(String, String)>,
    prefix: &str,
    offset: &ViewportOffset,
    default_value: &str,
) {
    for (index, edge) in EDGES.iter().enumerate() {
        let name = format!("{prefix}-{edge}");
        let value = offset_of(offset, index, default_value);
        properties.push((name, value));
    }
}

fn offset_of(offset: &ViewportOffset, edge_index: usize, default_value: &str) -> String {
    match offset {
        ViewportOffset::Default => default_value.to_string(),
        ViewportOffset::All(value) => value.clone(),
        ViewportOffset::Edges {
            top,
            right,
            bottom,
            left,
        } => {
            let edges = [top, right, bottom, left];
            let given = edges[edge_index].clone();
            given.unwrap_or_else(|| default_value.to_string())
        }
    }
}

/// A stack's style: its front toast's height, its width and gap, the
/// caller's style over them, then the room from the page's edges.
pub fn toaster_style(
    front_toast_height: f64,
    gap: f64,
    caller_style: Option<&str>,
    offsets: &[(String, String)],
) -> String {
    let front_height = format!("{}px", js_number(front_toast_height));
    let gap_value = format!("{}px", js_number(gap));
    let mut properties = vec![
        ("--front-toast-height".to_string(), front_height),
        ("--width".to_string(), TOAST_WIDTH.to_string()),
        ("--gap".to_string(), gap_value),
    ];
    spread_style(&mut properties, caller_style);
    for (name, value) in offsets {
        set_property(&mut properties, name, value);
    }
    style_text(&properties)
}

/// Where a toast sits in its stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastPlace {
    /// Its place from the newest, 0 at the front.
    pub index: usize,
    /// How many toasts share its position.
    pub count: usize,
    /// Its offset once the stack opens, in pixels.
    pub offset: f64,
    /// Its own height, or `None` for `auto` in a stack that is always open.
    pub initial_height: Option<f64>,
}

/// A toast's style: its place in the stack, then the caller's styles.
pub fn toast_style(place: ToastPlace, caller_styles: &[&str]) -> String {
    let index = place.index.to_string();
    let z_index = place.count as isize - place.index as isize;
    let offset = format!("{}px", js_number(place.offset));
    let initial_height = initial_height_of(place.initial_height);
    let mut properties = vec![
        ("--index".to_string(), index.clone()),
        ("--toasts-before".to_string(), index),
        ("--z-index".to_string(), z_index.to_string()),
        ("--offset".to_string(), offset),
        ("--initial-height".to_string(), initial_height),
    ];
    for caller_style in caller_styles {
        spread_style(&mut properties, Some(caller_style));
    }
    style_text(&properties)
}

fn initial_height_of(height: Option<f64>) -> String {
    let Some(height) = height else {
        return "auto".to_string();
    };
    format!("{}px", js_number(height))
}

/// Writes a style's declarations over `properties`, as an object spread
/// does: a property already there keeps its place with the new value.
fn spread_style(properties: &mut Vec<(String, String)>, style: Option<&str>) {
    let Some(style) = style else {
        return;
    };
    for declaration in style.split(';') {
        let parts = declaration.split_once(':');
        let Some((name, value)) = parts else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        set_property(properties, name, value.trim());
    }
}

fn set_property(properties: &mut Vec<(String, String)>, name: &str, value: &str) {
    let existing = properties.iter_mut().find(|(known, _)| known == name);
    let Some(existing) = existing else {
        properties.push((name.to_string(), value.to_string()));
        return;
    };
    existing.1 = value.to_string();
}

fn style_text(properties: &[(String, String)]) -> String {
    let mut declarations = Vec::new();
    for (name, value) in properties {
        declarations.push(format!("{name}:{value}"));
    }
    declarations.join(";")
}

/// How long a toast stays: its own duration, else its stack's, else
/// [`TOAST_LIFETIME_MS`]. A duration of 0 counts as none.
pub fn toast_duration(own: Option<f64>, toaster: Option<f64>) -> f64 {
    let durations = [own, toaster];
    for duration in durations.into_iter().flatten() {
        let is_set = duration != 0.0 && !duration.is_nan();
        if is_set {
            return duration;
        }
    }
    TOAST_LIFETIME_MS
}

/// Whether a toast closes on its own: not while it waits for a promise, nor
/// when its own duration is infinite.
pub fn closes_on_its_own(kind: Option<ToastType>, own_duration: Option<f64>) -> bool {
    let is_loading = kind == Some(ToastType::Loading);
    if is_loading {
        return false;
    }
    let is_endless = own_duration == Some(f64::INFINITY);
    !is_endless
}

/// A toast's close timer, which pauses while its stack is open, pressed or
/// hidden, and resumes with the time left. Times are in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastTimer {
    remaining: f64,
    started_at: f64,
    paused_at: f64,
}

impl ToastTimer {
    pub fn new(duration: f64) -> Self {
        Self {
            remaining: duration,
            started_at: 0.0,
            paused_at: 0.0,
        }
    }

    /// A new duration starts the count again.
    pub fn set_duration(&mut self, duration: f64) {
        self.remaining = duration;
    }

    /// The time left.
    pub fn remaining(&self) -> f64 {
        self.remaining
    }

    /// Stops the count at `now`, keeping the time left.
    pub fn pause(&mut self, now: f64) {
        let has_run = self.paused_at < self.started_at;
        if has_run {
            let elapsed = now - self.started_at;
            self.remaining -= elapsed;
        }
        self.paused_at = now;
    }

    /// Starts the count at `now`: the toast closes after the returned
    /// delay, or never when the time left is infinite.
    pub fn start(&mut self, now: f64) -> Option<f64> {
        let is_endless = self.remaining == f64::INFINITY;
        if is_endless {
            return None;
        }
        self.started_at = now;
        Some(self.remaining)
    }
}
