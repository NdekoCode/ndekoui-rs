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

/// The ways a swipe may dismiss a toast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwipeDirections {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl SwipeDirections {
    /// Toward the stack's edge and its side, as `getDefaultSwipeDirections`
    /// gives them: a centred stack swipes only toward its edge.
    pub fn of_position(position: ToastPosition) -> Self {
        let y = position.y();
        let x = position.x();
        Self {
            top: y == "top",
            bottom: y == "bottom",
            left: x == "left",
            right: x == "right",
        }
    }

    fn allows_down(self) -> bool {
        self.top || self.bottom
    }

    fn allows_across(self) -> bool {
        self.left || self.right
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

/// The axis a swipe locks to once it moves more than a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeAxis {
    X,
    Y,
}

/// Where a dismissing swipe sends the toast: its `data-swipe-direction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeOut {
    Left,
    Right,
    Up,
    Down,
}

impl SwipeOut {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// How far a swipe has moved a toast, in pixels: its `--swipe-amount-x`
/// and `--swipe-amount-y`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwipeAmount {
    pub x: f64,
    pub y: f64,
}

impl SwipeAmount {
    /// The amount as a CSS length.
    pub fn x_value(self) -> String {
        format!("{}px", js_number(self.x))
    }

    pub fn y_value(self) -> String {
        format!("{}px", js_number(self.y))
    }
}

/// How a swipe ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeEnd {
    /// The toast is leaving that way: dismiss it.
    Dismiss(SwipeOut),
    /// Too short and too slow: the toast springs back.
    Reset,
    /// The toast is already leaving.
    Ignored,
}

/// A toast's swipe: pressed, moved along one axis, then released far or
/// fast enough to dismiss it toward an allowed side. Moves toward a side
/// that is not allowed are dampened, not blocked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swipe {
    start: Option<(f64, f64)>,
    pressed_at: Option<f64>,
    axis: Option<SwipeAxis>,
    amount: SwipeAmount,
    is_swiping: bool,
    is_swiped: bool,
    out: Option<SwipeOut>,
}

impl Swipe {
    /// A press at `x`, `y` at `now`. A press on a button starts no swipe.
    pub fn press(&mut self, x: f64, y: f64, now: f64, on_button: bool) {
        self.pressed_at = Some(now);
        if on_button {
            return;
        }
        self.is_swiping = true;
        self.start = Some((x, y));
    }

    /// A move to `x`, `y`: the new amount to write, or `None` when no swipe
    /// runs or text is selected. The move that locks the axis still moves
    /// nothing, as the lock reaches the next move.
    pub fn drag(
        &mut self,
        x: f64,
        y: f64,
        directions: SwipeDirections,
        has_selection: bool,
    ) -> Option<SwipeAmount> {
        let (start_x, start_y) = self.start?;
        if has_selection {
            return None;
        }
        let delta_x = x - start_x;
        let delta_y = y - start_y;
        let axis = self.axis;
        let has_moved = delta_x.abs() > 1.0 || delta_y.abs() > 1.0;
        let locks = axis.is_none() && has_moved;
        if locks {
            let locked = axis_of(delta_x, delta_y);
            self.axis = Some(locked);
        }
        let amount = swipe_amount(axis, delta_x, delta_y, directions);
        let has_amount = amount.x.abs() > 0.0 || amount.y.abs() > 0.0;
        if has_amount {
            self.is_swiped = true;
        }
        self.amount = amount;
        Some(amount)
    }

    /// The release at `now`: dismiss the toast, or let it spring back.
    pub fn release(&mut self, now: f64, directions: SwipeDirections) -> SwipeEnd {
        let is_leaving = self.out.is_some();
        if is_leaving {
            return SwipeEnd::Ignored;
        }
        self.start = None;
        let amount = self.amount;
        let time_taken = time_since(self.pressed_at, now);
        let is_across = self.axis == Some(SwipeAxis::X);
        let along = amount_along(is_across, amount);
        let velocity = along.abs() / time_taken;
        let out = swipe_out_of(is_across, amount);
        let is_allowed = allows_out(directions, out);
        let is_far = along.abs() >= SWIPE_THRESHOLD;
        let is_fast = velocity > SWIPE_VELOCITY;
        let dismisses = is_allowed && (is_far || is_fast);
        if dismisses {
            self.out = Some(out);
            return SwipeEnd::Dismiss(out);
        }
        self.amount = SwipeAmount::default();
        self.is_swiped = false;
        self.is_swiping = false;
        self.axis = None;
        SwipeEnd::Reset
    }

    /// A native drag of the toast ended: the swipe stops.
    pub fn drag_end(&mut self) {
        self.is_swiping = false;
        self.axis = None;
        self.start = None;
    }

    /// Whether a press is being followed, so a move may swipe.
    pub fn is_tracking(&self) -> bool {
        self.start.is_some()
    }

    /// Its `data-swiping`.
    pub fn is_swiping(&self) -> bool {
        self.is_swiping
    }

    /// Its `data-swiped`.
    pub fn is_swiped(&self) -> bool {
        self.is_swiped
    }

    /// Its `data-swipe-direction` once a swipe dismissed it.
    pub fn out(&self) -> Option<SwipeOut> {
        self.out
    }

    pub fn amount(&self) -> SwipeAmount {
        self.amount
    }
}

fn swipe_amount(
    axis: Option<SwipeAxis>,
    delta_x: f64,
    delta_y: f64,
    directions: SwipeDirections,
) -> SwipeAmount {
    let mut amount = SwipeAmount::default();
    match axis {
        Some(SwipeAxis::Y) if directions.allows_down() => {
            let goes_up = directions.top && delta_y < 0.0;
            let goes_down = directions.bottom && delta_y > 0.0;
            let is_allowed = goes_up || goes_down;
            amount.y = follow_or_dampen(delta_y, is_allowed);
        }
        Some(SwipeAxis::X) if directions.allows_across() => {
            let goes_left = directions.left && delta_x < 0.0;
            let goes_right = directions.right && delta_x > 0.0;
            let is_allowed = goes_left || goes_right;
            amount.x = follow_or_dampen(delta_x, is_allowed);
        }
        _ => {}
    }
    amount
}

/// The pointer's move toward an allowed side, or a dampened one that never
/// runs ahead of it.
fn follow_or_dampen(delta: f64, is_allowed: bool) -> f64 {
    if is_allowed {
        return delta;
    }
    let factor = delta.abs() / 20.0;
    let dampening = 1.0 / (1.5 + factor);
    let dampened = delta * dampening;
    let is_smaller = dampened.abs() < delta.abs();
    if is_smaller {
        return dampened;
    }
    delta
}

/// The axis a first move locks to: across when it went further across.
fn axis_of(delta_x: f64, delta_y: f64) -> SwipeAxis {
    let is_across = delta_x.abs() > delta_y.abs();
    if is_across {
        return SwipeAxis::X;
    }
    SwipeAxis::Y
}

/// The milliseconds since the press, or `NaN` without one.
fn time_since(pressed_at: Option<f64>, now: f64) -> f64 {
    let Some(pressed_at) = pressed_at else {
        return f64::NAN;
    };
    now - pressed_at
}

fn amount_along(is_across: bool, amount: SwipeAmount) -> f64 {
    if is_across {
        return amount.x;
    }
    amount.y
}

fn swipe_out_of(is_across: bool, amount: SwipeAmount) -> SwipeOut {
    if is_across {
        let goes_right = amount.x > 0.0;
        if goes_right {
            return SwipeOut::Right;
        }
        return SwipeOut::Left;
    }
    let goes_down = amount.y > 0.0;
    if goes_down {
        return SwipeOut::Down;
    }
    SwipeOut::Up
}

fn allows_out(directions: SwipeDirections, out: SwipeOut) -> bool {
    match out {
        SwipeOut::Left => directions.left,
        SwipeOut::Right => directions.right,
        SwipeOut::Up => directions.top,
        SwipeOut::Down => directions.bottom,
    }
}

/// A key press, as the hotkey reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyPress<'a> {
    /// `KeyboardEvent.code`.
    pub code: &'a str,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
}

impl KeyPress<'_> {
    /// Whether the press holds `key`: a modifier such as `altKey`, or the
    /// key's code such as `KeyT`.
    fn holds(&self, key: &str) -> bool {
        let modifier = match key {
            "altKey" => self.alt,
            "ctrlKey" => self.ctrl,
            "metaKey" => self.meta,
            "shiftKey" => self.shift,
            _ => false,
        };
        modifier || self.code == key
    }
}

/// Whether a press is the hotkey: every one of its keys held.
pub fn is_hotkey(hotkey: &[&str], press: &KeyPress<'_>) -> bool {
    if hotkey.is_empty() {
        return false;
    }
    hotkey.iter().all(|key| press.holds(key))
}

/// The hotkey as its region names it: `alt+T`.
pub fn hotkey_label(hotkey: &[&str]) -> String {
    let joined = hotkey.join("+");
    let without_key = joined.replace("Key", "");
    without_key.replace("Digit", "")
}

/// The region's name: the caller's, or the container's and the hotkey's.
pub fn region_label(custom: Option<&str>, container: &str, hotkey: &[&str]) -> String {
    if let Some(custom) = custom {
        return custom.to_string();
    }
    let hotkey = hotkey_label(hotkey);
    format!("{container} {hotkey}")
}

/// The stylesheet the stacks need, which `sonner` adds at the end of the
/// page's head, outside any layer, so it wins over the page's utility
/// classes. Toasts here are always unstyled: the rules for sonner's own toast
/// look are left out, but not those that reach unstyled toasts (the font,
/// the focus ring, a dark stack's descriptions and close button, the loader).
pub const TOASTER_STYLE: &str = concat!(
    // A stack is a fixed list at its corner of the page, set in the
    // system font.
    "[data-sonner-toaster]{position:fixed;width:var(--width);",
    "font-family:ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,",
    "Roboto,Helvetica Neue,Arial,Noto Sans,sans-serif,Apple Color Emoji,",
    "Segoe UI Emoji,Segoe UI Symbol,Noto Color Emoji;",
    "box-sizing:border-box;padding:0;margin:0;list-style:none;outline:none;",
    "z-index:999999999;transition:transform 400ms ease}",
    "[data-sonner-toaster][data-y-position=top]{top:var(--offset-top)}",
    "[data-sonner-toaster][data-y-position=bottom]{bottom:var(--offset-bottom)}",
    "[data-sonner-toaster][data-x-position=left]{left:var(--offset-left)}",
    "[data-sonner-toaster][data-x-position=right]{right:var(--offset-right)}",
    "[data-sonner-toaster][data-x-position=center]{left:50%;transform:translateX(-50%)}",
    // A toast waits past its stack's edge, hidden, until it mounts; `--lift`
    // points away from that edge.
    "[data-sonner-toast]{--y:translateY(100%);",
    "--lift-amount:calc(var(--lift) * var(--gap));z-index:var(--z-index);",
    "position:absolute;opacity:0;transform:var(--y);touch-action:none;",
    "transition:transform 400ms,opacity 400ms,height 400ms,box-shadow 200ms;",
    "box-sizing:border-box;outline:none;overflow-wrap:anywhere}",
    "[data-sonner-toast]>*{transition:opacity 400ms}",
    "[data-sonner-toast]:focus-visible{",
    "box-shadow:0px 4px 12px rgba(0,0,0,0.1),0 0 0 2px rgba(0,0,0,0.2)}",
    "[data-sonner-toast][data-y-position=top]{top:0;--y:translateY(-100%);--lift:1;",
    "--lift-amount:calc(1 * var(--gap))}",
    "[data-sonner-toast][data-y-position=bottom]{bottom:0;--y:translateY(100%);",
    "--lift:-1;--lift-amount:calc(var(--lift) * var(--gap))}",
    "[data-sonner-toast][data-x-position=left]{left:0}",
    "[data-sonner-toast][data-x-position=right]{right:0}",
    // Mounted, it slides in. Collapsed, the toasts behind the front one
    // shrink by a twentieth each and peek out past it, cut to its height.
    // Open, each sits at its offset at its own height, with a strip over
    // the gap above it that keeps the pointer on the stack.
    "[data-sonner-toast][data-mounted=true]{--y:translateY(0);opacity:1}",
    "[data-sonner-toast][data-expanded=false][data-front=false]{",
    "--scale:var(--toasts-before) * 0.05 + 1;",
    "--y:translateY(calc(var(--lift-amount) * var(--toasts-before))) ",
    "scale(calc(-1 * var(--scale)));height:var(--front-toast-height)}",
    "[data-sonner-toast][data-mounted=true][data-expanded=true]{",
    "--y:translateY(calc(var(--lift) * var(--offset)));height:var(--initial-height)}",
    "[data-sonner-toast][data-expanded=true]::after{content:'';position:absolute;",
    "left:0;height:calc(var(--gap) + 1px);bottom:100%;width:100%}",
    // Past the visible count, it hides; this comes after the mounted rule.
    "[data-sonner-toast][data-visible=false]{opacity:0;pointer-events:none}",
    // Dismissed, the front toast slides back out past its edge, one behind
    // it leaves from its offset when open, or drops a little when collapsed;
    // a taller hit area keeps the pointer from falling through meanwhile.
    "[data-sonner-toast][data-removed=true][data-front=true][data-swipe-out=false]{",
    "--y:translateY(calc(var(--lift) * -100%));opacity:0}",
    "[data-sonner-toast][data-removed=true][data-front=false][data-swipe-out=false]",
    "[data-expanded=true]{",
    "--y:translateY(calc(var(--lift) * var(--offset) + var(--lift) * -100%));opacity:0}",
    "[data-sonner-toast][data-removed=true][data-front=false][data-swipe-out=false]",
    "[data-expanded=false]{--y:translateY(40%);opacity:0;",
    "transition:transform 500ms,opacity 200ms}",
    "[data-sonner-toast][data-swiping=false][data-removed=true]::before{content:'';",
    "position:absolute;inset:0;transform:scaleY(2)}",
    "[data-sonner-toast][data-removed=true][data-front=false]::before{",
    "height:calc(var(--initial-height) + 20%)}",
    // Swiping, it follows the pointer without easing, over a wide hit area;
    // swiped, its text cannot be selected.
    "[data-sonner-toast][data-swiping=true]{transform:var(--y) ",
    "translateY(var(--swipe-amount-y,0px)) translateX(var(--swipe-amount-x,0px));",
    "transition:none}",
    "[data-sonner-toast][data-swiping=true]::before{content:'';position:absolute;",
    "left:-100%;right:-100%;height:100%;z-index:-1}",
    "[data-sonner-toast][data-y-position=top][data-swiping=true]::before{bottom:50%;",
    "transform:scaleY(3) translateY(50%)}",
    "[data-sonner-toast][data-y-position=bottom][data-swiping=true]::before{top:50%;",
    "transform:scaleY(3) translateY(-50%)}",
    "[data-sonner-toast][data-swiped=true]{-webkit-user-select:none;user-select:none}",
    // Swiped out, it slides on off the page in the swipe's direction.
    "[data-sonner-toast][data-swipe-out=true][data-y-position=bottom],",
    "[data-sonner-toast][data-swipe-out=true][data-y-position=top]{",
    "animation-duration:200ms;animation-timing-function:ease-out;",
    "animation-fill-mode:forwards}",
    "[data-sonner-toast][data-swipe-out=true][data-swipe-direction=left]{",
    "animation-name:swipe-out-left}",
    "[data-sonner-toast][data-swipe-out=true][data-swipe-direction=right]{",
    "animation-name:swipe-out-right}",
    "[data-sonner-toast][data-swipe-out=true][data-swipe-direction=up]{",
    "animation-name:swipe-out-up}",
    "[data-sonner-toast][data-swipe-out=true][data-swipe-direction=down]{",
    "animation-name:swipe-out-down}",
    "@keyframes swipe-out-left{",
    "from{transform:var(--y) translateX(var(--swipe-amount-x));opacity:1}",
    "to{transform:var(--y) translateX(calc(var(--swipe-amount-x) - 100%));opacity:0}}",
    "@keyframes swipe-out-right{",
    "from{transform:var(--y) translateX(var(--swipe-amount-x));opacity:1}",
    "to{transform:var(--y) translateX(calc(var(--swipe-amount-x) + 100%));opacity:0}}",
    "@keyframes swipe-out-up{",
    "from{transform:var(--y) translateY(var(--swipe-amount-y));opacity:1}",
    "to{transform:var(--y) translateY(calc(var(--swipe-amount-y) - 100%));opacity:0}}",
    "@keyframes swipe-out-down{",
    "from{transform:var(--y) translateY(var(--swipe-amount-y));opacity:1}",
    "to{transform:var(--y) translateY(calc(var(--swipe-amount-y) + 100%));opacity:0}}",
    // On a page at most 600 pixels wide, the stack spans the page between
    // the narrow offsets; it comes after the corner rules it overrides.
    "@media (max-width:600px){",
    "[data-sonner-toaster]{position:fixed;right:var(--mobile-offset-right);",
    "left:var(--mobile-offset-left);width:100%}",
    "[data-sonner-toaster][dir=rtl]{left:calc(var(--mobile-offset-left) * -1)}",
    "[data-sonner-toaster] [data-sonner-toast]{left:0;right:0;",
    "width:calc(100% - var(--mobile-offset-left) * 2)}",
    "[data-sonner-toaster][data-x-position=left]{left:var(--mobile-offset-left)}",
    "[data-sonner-toaster][data-y-position=bottom]{bottom:var(--mobile-offset-bottom)}",
    "[data-sonner-toaster][data-y-position=top]{top:var(--mobile-offset-top)}",
    "[data-sonner-toaster][data-x-position=center]{left:var(--mobile-offset-left);",
    "right:var(--mobile-offset-right);transform:none}}",
    // A dark stack lightens descriptions and darkens the close button.
    "[data-sonner-toaster][data-sonner-theme=dark]{--normal-bg:#000;",
    "--normal-bg-hover:hsl(0,0%,12%);--normal-border:hsl(0,0%,20%);",
    "--normal-border-hover:hsl(0,0%,25%);--normal-text:hsl(0,0%,99%)}",
    "[data-sonner-toaster][data-sonner-theme=dark] [data-description]{",
    "color:hsl(0,0%,91%)}",
    "[data-sonner-toaster][data-sonner-theme=dark] [data-sonner-toast] [data-close-button]{",
    "background:var(--normal-bg);border-color:var(--normal-border);",
    "color:var(--normal-text)}",
    "[data-sonner-toaster][data-sonner-theme=dark] [data-sonner-toast] ",
    "[data-close-button]:hover{background:var(--normal-bg-hover);",
    "border-color:var(--normal-border-hover)}",
    // A promise's icon grows in once it settles, and its loader fades out.
    "[data-sonner-toast][data-promise=true] [data-icon]>svg{opacity:0;",
    "transform:scale(0.8);transform-origin:center;",
    "animation:sonner-fade-in 300ms ease forwards}",
    "@keyframes sonner-fade-in{0%{opacity:0;transform:scale(0.8)}",
    "100%{opacity:1;transform:scale(1)}}",
    ".sonner-loader{position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);",
    "transform-origin:center;transition:opacity 200ms,transform 200ms}",
    ".sonner-loader[data-visible=false]{opacity:0;",
    "transform:scale(0.8) translate(-50%,-50%)}",
    // With reduced motion, toasts and their parts jump.
    "@media (prefers-reduced-motion){[data-sonner-toast],[data-sonner-toast]>*{",
    "transition:none!important;animation:none!important}}",
);
