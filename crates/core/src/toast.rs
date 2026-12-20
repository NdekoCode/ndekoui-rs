use std::collections::HashSet;
use std::fmt;

use crate::js::js_number;

pub const VISIBLE_TOASTS: usize = 3;

pub const VIEWPORT_OFFSET: &str = "24px";

pub const MOBILE_VIEWPORT_OFFSET: &str = "16px";

pub const TOAST_LIFETIME_MS: f64 = 4000.0;

pub const TOAST_WIDTH: &str = "356px";

pub const GAP: f64 = 14.0;

pub const SWIPE_THRESHOLD: f64 = 45.0;

pub const SWIPE_VELOCITY: f64 = 0.11;

pub const TIME_BEFORE_UNMOUNT_MS: u64 = 200;

pub const CONTAINER_ARIA_LABEL: &str = "Notifications";

pub const CLOSE_BUTTON_ARIA_LABEL: &str = "Close toast";

pub const DEFAULT_HOTKEY: [&str; 2] = ["altKey", "KeyT"];

const MAX_HISTORY_SIZE: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ToastId {
    Number(u64),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastType {
    Default,
    Success,
    Info,
    Warning,
    Error,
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

pub fn class_key(kind: Option<ToastType>) -> &'static str {
    let Some(kind) = kind else {
        return ToastType::Default.as_str();
    };
    kind.as_str()
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToasterTheme {
    #[default]
    Light,
    Dark,
    System,
}

impl ToasterTheme {
    pub fn name(self, is_system_dark: bool) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System if is_system_dark => "dark",
            Self::System => "light",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToasterDir {
    Ltr,
    Rtl,
    Auto,
}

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

    pub fn y(self) -> &'static str {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => "top",
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => "bottom",
        }
    }

    pub fn x(self) -> &'static str {
        match self {
            Self::TopLeft | Self::BottomLeft => "left",
            Self::TopCenter | Self::BottomCenter => "center",
            Self::TopRight | Self::BottomRight => "right",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwipeDirections {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl SwipeDirections {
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

pub trait HasToastId {
    fn toast_id(&self) -> &ToastId;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Created<R> {
    pub record: R,
    pub cancels_dismissal: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dismissal {
    All(Vec<ToastId>),
    Next { id: ToastId, replaces_pending: bool },
}

impl<R: Clone + HasToastId> ToastHistory<R> {
    pub fn id_for(&mut self, given: Option<ToastId>) -> ToastId {
        let usable = given.filter(is_usable_id);
        if let Some(id) = usable {
            return id;
        }
        let number = self.next_number;
        self.next_number += 1;
        ToastId::Number(number)
    }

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

    pub fn dismissal_sent(&mut self, id: &ToastId) {
        self.pending.remove(id);
    }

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

#[derive(Clone, Debug, PartialEq)]
pub struct ToastHeight {
    pub id: ToastId,
    pub height: f64,
    pub position: Option<ToastPosition>,
}

pub fn add_height(heights: &mut Vec<ToastHeight>, entry: ToastHeight) {
    heights.insert(0, entry);
}

pub fn set_height(heights: &mut Vec<ToastHeight>, entry: ToastHeight) {
    let existing = heights.iter_mut().find(|height| height.id == entry.id);
    let Some(existing) = existing else {
        add_height(heights, entry);
        return;
    };
    existing.height = entry.height;
}

pub fn remove_height(heights: &mut Vec<ToastHeight>, id: &ToastId) {
    heights.retain(|height| &height.id != id);
}

pub fn height_index(heights: &[ToastHeight], id: &ToastId) -> isize {
    let found = heights.iter().position(|height| &height.id == id);
    let Some(found) = found else {
        return -1;
    };
    found as isize
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastPlace {
    pub index: usize,
    pub count: usize,
    pub offset: f64,
    pub initial_height: Option<f64>,
}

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

pub fn closes_on_its_own(kind: Option<ToastType>, own_duration: Option<f64>) -> bool {
    let is_loading = kind == Some(ToastType::Loading);
    if is_loading {
        return false;
    }
    let is_endless = own_duration == Some(f64::INFINITY);
    !is_endless
}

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

    pub fn set_duration(&mut self, duration: f64) {
        self.remaining = duration;
    }

    pub fn remaining(&self) -> f64 {
        self.remaining
    }

    pub fn pause(&mut self, now: f64) {
        let has_run = self.paused_at < self.started_at;
        if has_run {
            let elapsed = now - self.started_at;
            self.remaining -= elapsed;
        }
        self.paused_at = now;
    }

    pub fn start(&mut self, now: f64) -> Option<f64> {
        let is_endless = self.remaining == f64::INFINITY;
        if is_endless {
            return None;
        }
        self.started_at = now;
        Some(self.remaining)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeAxis {
    X,
    Y,
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwipeAmount {
    pub x: f64,
    pub y: f64,
}

impl SwipeAmount {
    pub fn x_value(self) -> String {
        format!("{}px", js_number(self.x))
    }

    pub fn y_value(self) -> String {
        format!("{}px", js_number(self.y))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeEnd {
    Dismiss(SwipeOut),
    Reset,
    Ignored,
}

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
    pub fn press(&mut self, x: f64, y: f64, now: f64, on_button: bool) {
        self.pressed_at = Some(now);
        if on_button {
            return;
        }
        self.is_swiping = true;
        self.start = Some((x, y));
    }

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

    pub fn drag_end(&mut self) {
        self.is_swiping = false;
        self.axis = None;
        self.start = None;
    }

    pub fn is_tracking(&self) -> bool {
        self.start.is_some()
    }

    pub fn is_swiping(&self) -> bool {
        self.is_swiping
    }

    pub fn is_swiped(&self) -> bool {
        self.is_swiped
    }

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

fn axis_of(delta_x: f64, delta_y: f64) -> SwipeAxis {
    let is_across = delta_x.abs() > delta_y.abs();
    if is_across {
        return SwipeAxis::X;
    }
    SwipeAxis::Y
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyPress<'a> {
    pub code: &'a str,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
}

impl KeyPress<'_> {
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

pub fn is_hotkey(hotkey: &[&str], press: &KeyPress<'_>) -> bool {
    if hotkey.is_empty() {
        return false;
    }
    hotkey.iter().all(|key| press.holds(key))
}

pub fn hotkey_label(hotkey: &[&str]) -> String {
    let joined = hotkey.join("+");
    let without_key = joined.replace("Key", "");
    without_key.replace("Digit", "")
}

pub fn region_label(custom: Option<&str>, container: &str, hotkey: &[&str]) -> String {
    if let Some(custom) = custom {
        return custom.to_string();
    }
    let hotkey = hotkey_label(hotkey);
    format!("{container} {hotkey}")
}

pub const TOASTER_STYLE: &str = concat!(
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
    "[data-sonner-toast][data-mounted=true]{--y:translateY(0);opacity:1}",
    "[data-sonner-toast][data-expanded=false][data-front=false]{",
    "--scale:var(--toasts-before) * 0.05 + 1;",
    "--y:translateY(calc(var(--lift-amount) * var(--toasts-before))) ",
    "scale(calc(-1 * var(--scale)));height:var(--front-toast-height)}",
    "[data-sonner-toast][data-mounted=true][data-expanded=true]{",
    "--y:translateY(calc(var(--lift) * var(--offset)));height:var(--initial-height)}",
    "[data-sonner-toast][data-expanded=true]::after{content:'';position:absolute;",
    "left:0;height:calc(var(--gap) + 1px);bottom:100%;width:100%}",
    "[data-sonner-toast][data-visible=false]{opacity:0;pointer-events:none}",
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
    "[data-sonner-toast][data-promise=true] [data-icon]>svg{opacity:0;",
    "transform:scale(0.8);transform-origin:center;",
    "animation:sonner-fade-in 300ms ease forwards}",
    "@keyframes sonner-fade-in{0%{opacity:0;transform:scale(0.8)}",
    "100%{opacity:1;transform:scale(1)}}",
    ".sonner-loader{position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);",
    "transform-origin:center;transition:opacity 200ms,transform 200ms}",
    ".sonner-loader[data-visible=false]{opacity:0;",
    "transform:scale(0.8) translate(-50%,-50%)}",
    "@media (prefers-reduced-motion){[data-sonner-toast],[data-sonner-toast]>*{",
    "transition:none!important;animation:none!important}}",
);
