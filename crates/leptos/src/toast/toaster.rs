//! The `Toaster`: the region that holds the page's stacks of toasts, one
//! list for each corner its toasts ask for.

use std::cell::Cell;
use std::time::Duration;

use leptos::html::Ol;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::toast::{
    CONTAINER_ARIA_LABEL, DEFAULT_HOTKEY, GAP, KeyPress, SwipeDirections, TOASTER_STYLE,
    ToastDefaults, ToastHeight, ToastId, ToastPosition, ToastType, ToasterDir, ToasterTheme,
    VISIBLE_TOASTS, ViewportOffset, front_toast_height, is_hotkey, offset_properties, region_label,
    toaster_style,
};
use web_sys::{
    Element, Event, EventTarget, FocusEvent, FocusOptions, HtmlElement, KeyboardEvent,
    MediaQueryList, PointerEvent,
};

use super::item::ToastItem;
use super::store::{self, Published, ToastRecord};
use crate::listener::{BUBBLE, Listener};
use crate::visibility::use_document_visible;

const DARK_QUERY: &str = "(prefers-color-scheme: dark)";

/// The icon of each kind of toast, and the close button's glyph.
#[derive(Clone, Default)]
pub struct ToastIcons {
    pub success: Option<ViewFn>,
    pub info: Option<ViewFn>,
    pub warning: Option<ViewFn>,
    pub error: Option<ViewFn>,
    pub loading: Option<ViewFn>,
    pub close: Option<ViewFn>,
}

impl ToastIcons {
    pub(super) fn of_kind(&self, kind: Option<ToastType>) -> Option<&ViewFn> {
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

/// A toast as a stack holds it: dismissed ones stay, `delete`d, until their
/// exit ends.
#[derive(Clone, PartialEq)]
pub(super) struct ToastEntry {
    pub(super) record: ToastRecord,
    pub(super) delete: bool,
}

/// What a `Toaster`'s props fix for all its toasts.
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
    list_class: Option<String>,
    list_style: Option<String>,
    offsets: Vec<(String, String)>,
    dir: Option<ToasterDir>,
}

/// What a `Toaster`'s lists and toasts share.
#[derive(Clone, Copy)]
pub(super) struct Stack {
    pub(super) toasts: RwSignal<Vec<ToastEntry>>,
    pub(super) filtered: Memo<Vec<ToastEntry>>,
    pub(super) heights: RwSignal<Vec<ToastHeight>>,
    pub(super) expanded: RwSignal<bool>,
    pub(super) interacting: RwSignal<bool>,
    pub(super) is_page_shown: Signal<bool>,
    pub(super) config: StoredValue<StackConfig>,
    theme: Memo<&'static str>,
    list: StoredValue<Option<HtmlElement>, LocalStorage>,
    last_focused: StoredValue<Option<HtmlElement>, LocalStorage>,
    is_focus_within: StoredValue<bool>,
}

impl Stack {
    /// A toast's exit has ended: it leaves the stack, and the history learns
    /// it is gone if nothing dismissed it there.
    pub(super) fn remove_toast(self, id: &ToastId) {
        let mut was_deleted = false;
        let _ = self.toasts.try_update(|toasts| {
            was_deleted = is_deleted(toasts, id);
            toasts.retain(|entry| &entry.record.id != id);
        });
        if !was_deleted {
            store::dismiss(id.clone());
        }
    }

    fn set_expanded(self, is_expanded: bool) {
        let is_same = self.expanded.get_untracked() == is_expanded;
        if !is_same {
            self.expanded.set(is_expanded);
        }
    }

    fn set_interacting(self, is_interacting: bool) {
        let is_same = self.interacting.get_untracked() == is_interacting;
        if !is_same {
            self.interacting.set(is_interacting);
        }
    }

    /// Gives the focus back to where it was before it entered the stack, if
    /// it knows where.
    fn restore_focus(self) -> bool {
        let last_focused = self.last_focused.try_update_value(Option::take);
        let Some(Some(element)) = last_focused else {
            return false;
        };
        focus_without_scroll(&element);
        true
    }
}

fn is_deleted(toasts: &[ToastEntry], id: &ToastId) -> bool {
    let entry = toasts.iter().find(|entry| &entry.record.id == id);
    let Some(entry) = entry else {
        return false;
    };
    entry.delete
}

/// The page's stacks of toasts: sonner's `Toaster`. It listens to
/// `toast()` and shows the toasts meant for it, newest at the front, in a
/// region alt+T reaches.
#[component]
pub fn Toaster(
    /// Shows only the toasts given this `toaster_id`; without it, those
    /// given none.
    #[prop(into, optional)]
    id: Option<String>,
    #[prop(optional)] invert: Option<bool>,
    /// Where the stack sits, `BottomRight` by default.
    #[prop(optional)]
    position: ToastPosition,
    /// The keys that open the stack and focus it, as `KeyboardEvent` names
    /// them: `altKey` and `KeyT` by default.
    #[prop(optional)]
    hotkey: Option<Vec<&'static str>>,
    /// Keeps the stack open.
    #[prop(optional)]
    expand: bool,
    #[prop(optional)] close_button: bool,
    /// The lists' classes.
    #[prop(into, optional)]
    class: Option<String>,
    #[prop(optional)] offset: ViewportOffset,
    #[prop(optional)] mobile_offset: ViewportOffset,
    #[prop(into, optional)] theme: Signal<ToasterTheme>,
    #[prop(optional)] rich_colors: Option<bool>,
    /// How long each toast stays, in milliseconds: 4000 by default.
    #[prop(optional)]
    duration: Option<f64>,
    /// The lists' inline style, written over their own.
    #[prop(into, optional)]
    style: Option<String>,
    #[prop(default = VISIBLE_TOASTS)] visible_toasts: usize,
    #[prop(optional)] toast_options: ToastDefaults,
    #[prop(optional)] dir: Option<ToasterDir>,
    /// The room between toasts of an open stack, in pixels.
    #[prop(default = GAP)]
    gap: f64,
    #[prop(optional)] icons: ToastIcons,
    /// The region's name in place of "Notifications alt+T".
    #[prop(into, optional)]
    custom_aria_label: Option<String>,
    #[prop(into, optional)] container_aria_label: Option<String>,
    #[prop(optional)] swipe_directions: Option<SwipeDirections>,
) -> impl IntoView {
    let hotkey = hotkey.unwrap_or_else(|| DEFAULT_HOTKEY.to_vec());
    let container_label = container_aria_label.unwrap_or_else(|| CONTAINER_ARIA_LABEL.into());
    let label = region_label(custom_aria_label.as_deref(), &container_label, &hotkey);
    let toasts = RwSignal::new(Vec::<ToastEntry>::new());
    let filtered = Memo::new(move |_| {
        let toaster_id = id.as_deref();
        toasts.with(|all| toasts_of_toaster(all, toaster_id))
    });
    let is_system_dark = RwSignal::new(false);
    let theme_name = Memo::new(move |_| {
        let chosen = theme.get();
        let is_dark = is_system_dark.get();
        chosen.name(is_dark)
    });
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
        list_class: class,
        list_style: style,
        offsets,
        dir,
    };
    let stack = Stack {
        toasts,
        filtered,
        heights: RwSignal::new(Vec::new()),
        expanded: RwSignal::new(false),
        interacting: RwSignal::new(false),
        is_page_shown: use_document_visible(),
        config: StoredValue::new(config),
        theme: theme_name,
        list: StoredValue::new_local(None),
        last_focused: StoredValue::new_local(None),
        is_focus_within: StoredValue::new(false),
    };
    let listeners = StoredValue::new_local(Vec::<Listener>::new());

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        add_stylesheet();
        let key = store::subscribe(move |published| receive(toasts, published));
        let keydown = listen_to_keys(stack, hotkey.clone());
        let mut attached = vec![keydown];
        if let Some(scheme) = listen_to_scheme(is_system_dark) {
            attached.push(scheme);
        }
        listeners.set_value(attached);
        on_cleanup(move || store::unsubscribe(key));
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
    // A stack of one toast or none is never open.
    Effect::new(move |_| {
        let count = toasts.with(Vec::len);
        if count <= 1 {
            stack.set_expanded(false);
        }
    });

    let lists = move || {
        let has_shown = filtered.with(|shown| !shown.is_empty());
        if !has_shown {
            return Vec::new();
        }
        toasts.with(|all| possible_positions(position, all))
    };
    view! {
        <section
            aria-label=label
            tabindex="-1"
            aria-live="polite"
            aria-relevant="additions text"
            aria-atomic="false"
            data-react-aria-top-layer="true"
        >
            <For each=lists key=|list_position| list_position.as_str() let:list_position>
                <ToastList stack=stack position=list_position is_first={list_position == position} />
            </For>
        </section>
    }
}

/// What a stack does with a toast it hears of: it adds or updates it on
/// the next task, or marks it deleted on the next frame.
fn receive(toasts: RwSignal<Vec<ToastEntry>>, published: Published) {
    match published {
        Published::Dismiss(id) => {
            let _ = request_animation_frame_with_handle(move || {
                let _ = toasts.try_update(|entries| mark_deleted(entries, &id));
            });
        }
        Published::Toast(record) => {
            let _ = set_timeout_with_handle(
                move || {
                    let _ = toasts.try_update(|entries| add_or_update(entries, *record));
                },
                Duration::ZERO,
            );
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

thread_local! {
    static HAS_STYLESHEET: Cell<bool> = const { Cell::new(false) };
}

/// Adds the stacks' stylesheet at the end of the page's head, once.
fn add_stylesheet() {
    let is_added = HAS_STYLESHEET.get();
    if is_added {
        return;
    }
    let document = document();
    let head = document.query_selector("head");
    let Ok(Some(head)) = head else {
        return;
    };
    let Ok(sheet) = document.create_element("style") else {
        return;
    };
    sheet.set_text_content(Some(TOASTER_STYLE));
    let _ = head.append_child(&sheet);
    HAS_STYLESHEET.set(true);
}

/// The hotkey opens the stack and focuses its list; Escape closes it while
/// the focus is in it.
fn listen_to_keys(stack: Stack, hotkey: Vec<&'static str>) -> Listener {
    let document: EventTarget = document().into();
    Listener::new(&document, "keydown", BUBBLE, move |event| {
        on_key_down(stack, &hotkey, event);
    })
}

fn on_key_down(stack: Stack, hotkey: &[&str], event: Event) {
    let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
        return;
    };
    let code = event.code();
    let press = KeyPress {
        code: &code,
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
        shift: event.shift_key(),
    };
    let has_hotkey = !hotkey.is_empty();
    let is_pressed = has_hotkey && is_hotkey(hotkey, &press);
    let list = stack.list.get_value();
    if is_pressed {
        stack.set_expanded(true);
        if let Some(list) = &list {
            let _ = list.focus();
        }
    }
    let is_escape = code == "Escape";
    if is_escape && is_focus_in(list.as_ref()) {
        stack.set_expanded(false);
    }
}

fn is_focus_in(list: Option<&HtmlElement>) -> bool {
    let Some(list) = list else {
        return false;
    };
    let active = document().active_element();
    let Some(active) = active else {
        return false;
    };
    let list_node: &web_sys::Node = list.as_ref();
    list_node.contains(Some(active.as_ref()))
}

/// Follows the system's colour scheme, for a `System` theme.
fn listen_to_scheme(is_system_dark: RwSignal<bool>) -> Option<Listener> {
    let query = window().match_media(DARK_QUERY);
    let query: MediaQueryList = query.ok().flatten()?;
    is_system_dark.set(query.matches());
    let followed = query.clone();
    let listener = Listener::new(&query, "change", BUBBLE, move |_| {
        is_system_dark.set(followed.matches());
    });
    Some(listener)
}

fn focus_without_scroll(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

/// The page's text direction: its `dir`, else its computed direction.
fn document_direction() -> String {
    let root = document().document_element();
    let Some(root) = root else {
        return "ltr".into();
    };
    let given = root.get_attribute("dir");
    let is_given = given.as_deref().is_some_and(|dir| dir != "auto");
    if is_given && let Some(given) = given {
        return given;
    }
    let style = window().get_computed_style(&root);
    let Ok(Some(style)) = style else {
        return "ltr".into();
    };
    let direction = style.get_property_value("direction");
    direction.unwrap_or_else(|_| "ltr".into())
}

fn dir_of(dir: Option<ToasterDir>) -> String {
    match dir {
        Some(ToasterDir::Ltr) => "ltr".into(),
        Some(ToasterDir::Rtl) => "rtl".into(),
        Some(ToasterDir::Auto) | None => document_direction(),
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

fn ids_of(entries: &[ToastEntry]) -> Vec<ToastId> {
    let mut ids = Vec::new();
    for entry in entries {
        ids.push(entry.record.id.clone());
    }
    ids
}

/// Whether a press starts on a part that cannot be dismissed, which keeps
/// the stack from counting it.
fn is_on_undismissible(event: &Event) -> bool {
    let target = event.target();
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let dismissible = element.get_attribute("data-dismissible");
    dismissible.as_deref() == Some("false")
}

/// One corner's list of toasts.
#[component]
fn ToastList(stack: Stack, position: ToastPosition, is_first: bool) -> impl IntoView {
    let node = NodeRef::<Ol>::new();
    let list = Memo::new(move |_| {
        stack
            .filtered
            .with(|all| toasts_in_list(all, position, is_first))
    });
    let ids = move || list.with(|entries| ids_of(entries));
    let (class, dir) = stack
        .config
        .with_value(|config| (config.list_class.clone(), config.dir));
    let style = move || {
        let front_height = stack.heights.with(|heights| front_toast_height(heights));
        stack.config.with_value(|config| {
            toaster_style(
                front_height,
                config.gap,
                config.list_style.as_deref(),
                &config.offsets,
            )
        })
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let element: HtmlElement = element.into();
        stack.list.set_value(Some(element));
    });
    // A list that goes away gives the focus back, if it took it.
    on_cleanup(move || {
        let _ = stack.list.try_set_value(None);
        let has_restored = stack.restore_focus();
        if has_restored {
            let _ = stack.is_focus_within.try_set_value(false);
        }
    });

    let on_focus_in = move |event: FocusEvent| {
        let is_undismissible = is_on_undismissible(&event);
        if is_undismissible {
            return;
        }
        let is_within = stack.is_focus_within.get_value();
        if is_within {
            return;
        }
        stack.is_focus_within.set_value(true);
        let came_from = event.related_target();
        let came_from = came_from.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        stack.last_focused.set_value(came_from);
    };
    let on_focus_out = move |event: FocusEvent| {
        let is_within = stack.is_focus_within.get_value();
        if !is_within {
            return;
        }
        let goes_to = event.related_target();
        let goes_to = goes_to.and_then(|target| target.dyn_into::<web_sys::Node>().ok());
        let list = event.current_target();
        let list = list.and_then(|target| target.dyn_into::<Element>().ok());
        let stays_inside = list.is_some_and(|list| list.contains(goes_to.as_ref()));
        if stays_inside {
            return;
        }
        stack.is_focus_within.set_value(false);
        let _ = stack.restore_focus();
    };
    let on_mouse_leave = move |_| {
        let is_interacting = stack.interacting.get_untracked();
        if !is_interacting {
            stack.set_expanded(false);
        }
    };
    let on_pointer_down = move |event: PointerEvent| {
        let is_undismissible = is_on_undismissible(&event);
        if !is_undismissible {
            stack.set_interacting(true);
        }
    };

    view! {
        <ol
            node_ref=node
            dir=dir_of(dir)
            tabindex="-1"
            class=class
            data-sonner-toaster="true"
            data-sonner-theme=move || stack.theme.get()
            data-y-position=position.y()
            data-x-position=position.x()
            style=style
            on:focusout=on_focus_out
            on:focusin=on_focus_in
            on:mouseenter=move |_| stack.set_expanded(true)
            on:mousemove=move |_| stack.set_expanded(true)
            on:mouseleave=on_mouse_leave
            on:dragend=move |_| stack.set_expanded(false)
            on:pointerdown=on_pointer_down
            on:pointerup=move |_| stack.set_interacting(false)
        >
            <For each=ids key=|id| id.clone() let:id>
                <ToastItem stack=stack id=id position=position list=list />
            </For>
        </ol>
    }
}
