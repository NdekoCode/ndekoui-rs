//! The `Toaster`: the region that holds the page's stacks of toasts, one
//! list for each corner its toasts ask for.

use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::toast::{
    CONTAINER_ARIA_LABEL, DEFAULT_HOTKEY, GAP, KeyPress, SwipeDirections, TOASTER_STYLE,
    ToastDefaults, ToastHeight, ToastId, ToastPosition, ToastType, ToasterDir, ToasterTheme,
    VISIBLE_TOASTS, ViewportOffset, front_toast_height, is_hotkey, offset_properties, region_label,
    toaster_style,
};
use serde::{Deserialize, Serialize};

use super::ToastView;
use super::item::ToastItem;
use super::store::{self, Published, ToastRecord, wait_frame};
use crate::use_id;
use crate::visibility::use_document_visible;

/// The script that follows the page for the region.
const SCRIPT: &str = include_str!("toaster.js");

/// The icon of each kind of toast, and the close button's glyph.
#[derive(Clone, Default)]
pub struct ToastIcons {
    pub success: Option<ToastView>,
    pub info: Option<ToastView>,
    pub warning: Option<ToastView>,
    pub error: Option<ToastView>,
    pub loading: Option<ToastView>,
    pub close: Option<ToastView>,
}

impl ToastIcons {
    pub(super) fn of_kind(&self, kind: Option<ToastType>) -> Option<&ToastView> {
        let icon = match kind? {
            ToastType::Success => &self.success,
            ToastType::Info => &self.info,
            ToastType::Warning => &self.warning,
            ToastType::Error => &self.error,
            ToastType::Loading => &self.loading,
            ToastType::Default => return None,
        };
        icon.as_ref()
    }
}

/// Icons are the same when they are the very same views.
fn is_same_view(first: Option<&ToastView>, second: Option<&ToastView>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => Rc::ptr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}

impl PartialEq for ToastIcons {
    fn eq(&self, other: &Self) -> bool {
        let pairs = [
            (&self.success, &other.success),
            (&self.info, &other.info),
            (&self.warning, &other.warning),
            (&self.error, &other.error),
            (&self.loading, &other.loading),
            (&self.close, &other.close),
        ];
        for (first, second) in pairs {
            let is_same = is_same_view(first.as_ref(), second.as_ref());
            if !is_same {
                return false;
            }
        }
        true
    }
}

/// A toast as a stack holds it: dismissed ones stay, `delete`d, until their
/// exit ends.
#[derive(Clone, PartialEq)]
pub(super) struct ToastEntry {
    pub(super) record: ToastRecord,
    pub(super) delete: bool,
}

/// What a `Toaster`'s props fix for all its toasts, as it first draws.
pub(super) struct StackConfig {
    pub(super) invert: Option<bool>,
    pub(super) expand: bool,
    pub(super) close_button: bool,
    pub(super) rich_colors: Option<bool>,
    pub(super) duration: Option<f64>,
    pub(super) visible_toasts: usize,
    pub(super) defaults: ToastDefaults,
    pub(super) gap: f64,
    pub(super) icons: ToastIcons,
    pub(super) swipe_directions: Option<SwipeDirections>,
    hotkey: Vec<&'static str>,
    list_class: Option<String>,
    list_style: Option<String>,
    offsets: Vec<(String, String)>,
    dir: Option<ToasterDir>,
}

/// What the script sends.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageEvent {
    /// A key the page heard, and whether the focus was in the stack.
    Key {
        code: String,
        alt: bool,
        ctrl: bool,
        meta: bool,
        shift: bool,
        #[serde(rename = "inList")]
        in_list: bool,
    },
    /// A press on a list started or ended.
    Interacting { value: bool },
    /// Whether the page has text selected.
    Selection { value: bool },
    /// Whether the system's scheme is dark.
    Scheme { value: bool },
    /// The page's text direction.
    Direction { value: String },
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ToasterMessage {
    /// Focus the stack, for its hotkey.
    FocusList,
    /// A list went away: give the focus back, if it took it.
    RestoreFocus,
    /// The region is gone: stop.
    Close,
}

/// What a `Toaster`'s lists and toasts share.
#[derive(Clone, Copy)]
pub(super) struct Stack {
    pub(super) toasts: Signal<Vec<ToastEntry>>,
    pub(super) filtered: Memo<Vec<ToastEntry>>,
    pub(super) heights: Signal<Vec<ToastHeight>>,
    pub(super) expanded: Signal<bool>,
    pub(super) interacting: Signal<bool>,
    pub(super) is_page_shown: ReadSignal<bool>,
    pub(super) has_selection: CopyValue<bool>,
    pub(super) config: CopyValue<StackConfig>,
    is_system_dark: Signal<bool>,
    document_dir: Signal<String>,
    script: CopyValue<Option<Eval>>,
}

impl Stack {
    /// A toast's exit has ended: it leaves the stack, and the history learns
    /// it is gone if nothing dismissed it there.
    pub(super) fn remove_toast(self, id: &ToastId) {
        let mut toasts = self.toasts;
        let mut was_deleted = false;
        if let Ok(mut entries) = toasts.try_write() {
            was_deleted = is_deleted(&entries, id);
            entries.retain(|entry| &entry.record.id != id);
        }
        if !was_deleted {
            store::dismiss(id.clone());
        }
    }

    fn set_expanded(self, is_expanded: bool) {
        set_flag(self.expanded, is_expanded);
    }

    fn collapse_unless_pressed(self) {
        let is_interacting = self.interacting.try_peek().map(|current| *current);
        let is_interacting = is_interacting.unwrap_or(false);
        if !is_interacting {
            self.set_expanded(false);
        }
    }

    /// Starts the script, once the region carries its mark.
    fn open(self, mark: String) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let page = document::eval(SCRIPT);
        let _ = page.send(mark);
        let _ = page.send(TOASTER_STYLE);
        let mut stored = self.script;
        stored.set(Some(page));
        spawn(listen(self, page));
    }

    fn send(self, message: &ToasterMessage) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn hears(mut self, event: PageEvent) {
        match event {
            PageEvent::Key {
                code,
                alt,
                ctrl,
                meta,
                shift,
                in_list,
            } => {
                let press = KeyPress {
                    code: &code,
                    alt,
                    ctrl,
                    meta,
                    shift,
                };
                let is_pressed = self.config.with(|config| is_hotkey(&config.hotkey, &press));
                if is_pressed {
                    self.set_expanded(true);
                    self.send(&ToasterMessage::FocusList);
                }
                let is_escape = code == "Escape";
                if is_escape && in_list {
                    self.set_expanded(false);
                }
            }
            PageEvent::Interacting { value } => set_flag(self.interacting, value),
            PageEvent::Selection { value } => self.has_selection.set(value),
            PageEvent::Scheme { value } => set_flag(self.is_system_dark, value),
            PageEvent::Direction { value } => self.document_dir.set(value),
        }
    }
}

/// Writes a flag only when it changes, and not once it is gone.
fn set_flag(mut flag: Signal<bool>, value: bool) {
    let current = flag.try_peek().map(|current| *current);
    let is_same = current.is_ok_and(|current| current == value);
    if !is_same {
        let _ = flag.try_write().map(|mut written| *written = value);
    }
}

fn is_deleted(toasts: &[ToastEntry], id: &ToastId) -> bool {
    let entry = toasts.iter().find(|entry| &entry.record.id == id);
    let Some(entry) = entry else {
        return false;
    };
    entry.delete
}

/// Reads the script's events for as long as the region lives.
async fn listen(stack: Stack, mut page: Eval) {
    loop {
        let received = page.recv::<PageEvent>().await;
        match received {
            Ok(event) => stack.hears(event),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The page's stacks of toasts: sonner's `Toaster`. It listens to
/// `toast()` and shows the toasts meant for it, newest at the front, in a
/// region alt+T reaches. Its props are read as it first draws, but for
/// `theme`, which it follows.
#[component]
pub fn Toaster(
    /// Shows only the toasts given this `toaster_id`; without it, those
    /// given none.
    #[props(into)]
    id: Option<String>,
    invert: Option<bool>,
    /// Where the stack sits, `BottomRight` by default.
    #[props(default)]
    position: ToastPosition,
    /// The keys that open the stack and focus it, as `KeyboardEvent` names
    /// them: `altKey` and `KeyT` by default.
    hotkey: Option<Vec<&'static str>>,
    /// Keeps the stack open.
    #[props(default)]
    expand: bool,
    #[props(default)] close_button: bool,
    /// The lists' classes.
    #[props(into)]
    class: Option<String>,
    #[props(default)] offset: ViewportOffset,
    #[props(default)] mobile_offset: ViewportOffset,
    #[props(default)] theme: ToasterTheme,
    rich_colors: Option<bool>,
    /// How long each toast stays, in milliseconds: 4000 by default.
    duration: Option<f64>,
    /// The lists' inline style, written over their own.
    #[props(into)]
    style: Option<String>,
    #[props(default = VISIBLE_TOASTS)] visible_toasts: usize,
    #[props(default)] toast_options: ToastDefaults,
    dir: Option<ToasterDir>,
    /// The room between toasts of an open stack, in pixels.
    #[props(default = GAP)]
    gap: f64,
    #[props(default)] icons: ToastIcons,
    /// The region's name in place of "Notifications alt+T".
    #[props(into)]
    custom_aria_label: Option<String>,
    #[props(into)] container_aria_label: Option<String>,
    swipe_directions: Option<SwipeDirections>,
) -> Element {
    let mark_id = use_id();
    let mut is_mounted = use_signal(|| false);
    let toasts = use_signal(Vec::<ToastEntry>::new);
    let toaster_id = use_hook(|| CopyValue::new(id));
    let filtered = use_memo(move || {
        let toaster_id = toaster_id.read();
        let all = toasts.read();
        toasts_of_toaster(&all, toaster_id.as_deref())
    });
    let heights = use_signal(Vec::new);
    let expanded = use_signal(|| false);
    let interacting = use_signal(|| false);
    let is_system_dark = use_signal(|| false);
    let document_dir = use_signal(|| "ltr".to_string());
    let is_page_shown = use_document_visible();
    let has_selection = use_hook(|| CopyValue::new(false));
    let script = use_hook(|| CopyValue::new(None));
    let mut subscription = use_hook(|| CopyValue::new(None::<u64>));
    let hotkey = hotkey.unwrap_or_else(|| DEFAULT_HOTKEY.to_vec());
    let container_label = container_aria_label.unwrap_or_else(|| CONTAINER_ARIA_LABEL.into());
    let label = region_label(custom_aria_label.as_deref(), &container_label, &hotkey);
    let config = use_hook(|| {
        let close_button = toast_options.close_button.unwrap_or(close_button);
        let duration = toast_options.duration.or(duration);
        let offsets = offset_properties(&offset, &mobile_offset);
        let config = StackConfig {
            invert,
            expand,
            close_button,
            rich_colors,
            duration,
            visible_toasts,
            defaults: toast_options,
            gap,
            icons,
            swipe_directions,
            hotkey,
            list_class: class,
            list_style: style,
            offsets,
            dir,
        };
        CopyValue::new(config)
    });
    let stack = use_context_provider(|| Stack {
        toasts,
        filtered,
        heights,
        expanded,
        interacting,
        is_page_shown,
        has_selection,
        config,
        is_system_dark,
        document_dir,
        script,
    });

    // Effects run once the page has the render, and never on the server.
    let script_mark = mark_id.clone();
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_subscribed = subscription.peek().is_some();
        if !has_mounted || is_subscribed {
            return;
        }
        stack.open(script_mark.clone());
        let key = store::subscribe(move |published| receive(toasts, published));
        subscription.set(Some(key));
    });
    // A stack of one toast or none is never open.
    use_effect(move || {
        let count = toasts.read().len();
        if count <= 1 {
            stack.set_expanded(false);
        }
    });
    use_drop(move || {
        let key = subscription.try_peek().map(|key| *key);
        if let Ok(Some(key)) = key {
            store::unsubscribe(key);
        }
        stack.send(&ToasterMessage::Close);
    });

    let theme_name = theme.name(is_system_dark());
    let list_dir = config.with(|config| config.dir);
    let list_dir = dir_of(list_dir, &document_dir.read());
    let has_shown = !filtered.read().is_empty();
    let mut positions = Vec::new();
    if has_shown {
        positions = possible_positions(position, &toasts.read());
    }
    let mark = is_mounted().then_some(mark_id);

    rsx! {
        section {
            "aria-label": label,
            tabindex: "-1",
            "aria-live": "polite",
            "aria-relevant": "additions text",
            "aria-atomic": "false",
            "data-react-aria-top-layer": "true",
            "data-ndekoui-toaster": mark,
            onmounted: move |_| is_mounted.set(true),
            for list_position in positions {
                ToastList {
                    key: "{list_position.as_str()}",
                    position: list_position,
                    is_first: list_position == position,
                    theme: theme_name,
                    dir: list_dir.clone(),
                }
            }
        }
    }
}

/// What a stack does with a toast it hears of: it adds or updates it at
/// once, or marks it deleted on the next frame.
fn receive(mut toasts: Signal<Vec<ToastEntry>>, published: Published) {
    match published {
        Published::Dismiss(id) => {
            spawn_forever(async move {
                wait_frame().await;
                let _ = toasts
                    .try_write()
                    .map(|mut entries| mark_deleted(&mut entries, &id));
            });
        }
        Published::Toast(record) => {
            let _ = toasts
                .try_write()
                .map(|mut entries| add_or_update(&mut entries, *record));
        }
    }
}

fn mark_deleted(entries: &mut [ToastEntry], id: &ToastId) {
    for entry in entries {
        let is_this = &entry.record.id == id;
        if is_this {
            entry.delete = true;
        }
    }
}

fn add_or_update(entries: &mut Vec<ToastEntry>, record: ToastRecord) {
    let existing = entries
        .iter_mut()
        .find(|entry| entry.record.id == record.id);
    let Some(existing) = existing else {
        let entry = ToastEntry {
            record,
            delete: false,
        };
        entries.insert(0, entry);
        return;
    };
    existing.record = record;
}

fn toasts_of_toaster(all: &[ToastEntry], toaster_id: Option<&str>) -> Vec<ToastEntry> {
    let mut shown = Vec::new();
    for entry in all {
        let entry_toaster = entry.record.options.toaster_id.as_deref();
        let is_mine = entry_toaster == toaster_id;
        if is_mine {
            shown.push(entry.clone());
        }
    }
    shown
}

/// The corners with lists: the stack's own, then those the page's toasts
/// ask for, once each, theirs or another stack's.
fn possible_positions(own: ToastPosition, toasts: &[ToastEntry]) -> Vec<ToastPosition> {
    let mut positions = vec![own];
    for entry in toasts {
        let Some(position) = entry.record.options.position else {
            continue;
        };
        let is_new = !positions.contains(&position);
        if is_new {
            positions.push(position);
        }
    }
    positions
}

fn dir_of(dir: Option<ToasterDir>, document_dir: &str) -> String {
    match dir {
        Some(ToasterDir::Ltr) => "ltr".into(),
        Some(ToasterDir::Rtl) => "rtl".into(),
        Some(ToasterDir::Auto) | None => document_dir.into(),
    }
}

fn toasts_in_list(all: &[ToastEntry], position: ToastPosition, is_first: bool) -> Vec<ToastEntry> {
    let mut listed = Vec::new();
    for entry in all {
        let own_position = entry.record.options.position;
        let goes_first = own_position.is_none() && is_first;
        let asks_here = own_position == Some(position);
        if goes_first || asks_here {
            listed.push(entry.clone());
        }
    }
    listed
}

/// One corner's list of toasts.
#[component]
fn ToastList(position: ToastPosition, is_first: bool, theme: &'static str, dir: String) -> Element {
    let stack = use_context::<Stack>();
    use_drop(move || stack.send(&ToasterMessage::RestoreFocus));

    let listed = stack
        .filtered
        .with(|all| toasts_in_list(all, position, is_first));
    let front_height = stack.heights.with(|heights| front_toast_height(heights));
    let (class, style) = stack.config.with(|config| {
        let style = toaster_style(
            front_height,
            config.gap,
            config.list_style.as_deref(),
            &config.offsets,
        );
        (config.list_class.clone(), style)
    });

    rsx! {
        ol {
            dir,
            tabindex: "-1",
            class,
            "data-sonner-toaster": "true",
            "data-sonner-theme": theme,
            "data-y-position": position.y(),
            "data-x-position": position.x(),
            style,
            onmouseenter: move |_| stack.set_expanded(true),
            onmousemove: move |_| stack.set_expanded(true),
            onmouseleave: move |_| stack.collapse_unless_pressed(),
            ondragend: move |_| stack.set_expanded(false),
            for (index, entry) in listed.into_iter().enumerate() {
                ToastItem {
                    key: "{entry.record.id}",
                    entry: entry.clone(),
                    index,
                    position,
                }
            }
        }
    }
}
