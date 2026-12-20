use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, Icon, IconProps, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceList, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, TravelGroup, use_entering_presence_list, use_presence, use_presence_list,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};
use ndekoui_dioxus::{Orientation, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

pub const SETTINGS_SURFACE_BASE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const SETTINGS_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03] hairline-divide-y divide-border";

const ROW_LABEL: &str = "text-[13px] font-medium";

const TABS: &str =
    "flex flex-col gap-6 md:grid md:grid-cols-[11rem_minmax(0,42rem)] md:items-start md:gap-10";

const TAB_LIST: &str = "relative -mx-4 flex gap-1 overflow-x-auto px-4 md:sticky md:top-10 md:mx-0 md:flex-col md:overflow-visible md:px-0";

const TAB: &str = "text-muted-foreground hover:text-foreground data-active:text-foreground focus-visible:ring-ring/25 relative z-10 flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-md px-2.5 text-left text-[13px] font-medium whitespace-nowrap transition-colors duration-150 outline-none focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const TAB_INDICATOR: &str = "bg-foreground/[0.06] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) rounded-md transition-[translate,width,height] duration-[250ms] ease-(--ease-in-out-strong)";

const PANEL: &str = "focus-visible:ring-ring/25 rounded-xl outline-none focus-visible:ring-[3px]";

const SEGMENTED: &str = "bg-foreground/[0.05] inline-flex w-fit items-center gap-0.5 rounded-lg p-0.5 data-disabled:opacity-50";

const SEGMENT: &str = "text-muted-foreground hover:text-foreground data-checked:text-foreground focus-visible:ring-ring/25 relative inline-flex h-7 cursor-pointer items-center justify-center rounded-md px-3 text-[13px] font-medium whitespace-nowrap transition-colors duration-150 outline-none focus-visible:ring-[3px] data-disabled:cursor-not-allowed";

const THUMB: &str = "bg-card hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] absolute inset-0 rounded-md shadow-[0_1px_2px_rgb(0_0_0/0.08)]";

const BAR: &str = "surface-raised pointer-events-auto flex w-full max-w-md items-center gap-2 rounded-full py-1.5 pr-1.5 pl-4";

const ERROR: &str = "text-destructive-ink overflow-hidden text-xs sm:max-w-64 sm:text-right";

/// The one row of a section panel's presence list.
const PANEL_KEY: &str = "panel";

const SAVE_DELAY_MS: u64 = 800;

const SAVED_HOLD_MS: u64 = 1100;

const STANDARD_EASE: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, STANDARD_EASE);

const THUMB_TRAVEL: Transition = Transition::tween(0.2, STANDARD_EASE);

const INSTANT: Transition = Transition::Instant;

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const BAR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(12.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(4.0),
    ..Target::NONE
};

/// The panel only enters: Base UI drops the panel of the tab left behind at once.
const PANEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: PANEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: PANEL_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const DOT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.4),
    ..Target::NONE
};

const DOT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: DOT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: DOT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const ERROR_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ERROR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ERROR_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ERROR_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn bar_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BAR_VARIANTS
}

fn panel_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PANEL_VARIANTS
}

fn error_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ERROR_VARIANTS
}

fn dot_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    DOT_VARIANTS
}

fn thumb_travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    THUMB_TRAVEL
}

/// The id a control points to with `aria-describedby`, while its error shows.
pub fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Idle,
    Saving,
    Saved,
}

/// Values a settings page edits: it tells which of them a draft changed.
pub trait SettingsValues: Clone + 'static {
    /// The names of the values that differ between `self`, the saved values, and `draft`.
    fn changed_keys(&self, draft: &Self) -> Vec<&'static str>;
}

/// An edit made while Saved is still showing starts a new round of changes.
fn status_after_edit_of(current: SaveStatus) -> SaveStatus {
    if current == SaveStatus::Saved {
        return SaveStatus::Idle;
    }
    current
}

/// The saved values and the draft, kept apart, with the state of the save.
pub struct SettingsDraft<V: SettingsValues> {
    saved: Signal<V>,
    draft: Signal<V>,
    pending: Signal<Option<V>>,
    status: Signal<SaveStatus>,
}

impl<V: SettingsValues> Clone for SettingsDraft<V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V: SettingsValues> Copy for SettingsDraft<V> {}

impl<V: SettingsValues> SettingsDraft<V> {
    /// Reads the draft, following it.
    pub fn with_draft<R>(self, read: impl FnOnce(&V) -> R) -> R {
        let draft = self.draft.read();
        read(&draft)
    }

    /// Reads the values as last saved, following them.
    pub fn with_saved<R>(self, read: impl FnOnce(&V) -> R) -> R {
        let saved = self.saved.read();
        read(&saved)
    }

    /// The names of the values the draft changed, following both.
    pub fn changed_keys(self) -> Vec<&'static str> {
        let saved = self.saved.read();
        let draft = self.draft.read();
        saved.changed_keys(&draft)
    }

    pub fn status(self) -> SaveStatus {
        self.status.cloned()
    }

    /// Whether the bar shows: while there are changes, and until the save has settled.
    pub fn is_bar_shown(self) -> bool {
        let changed_keys = self.changed_keys();
        let has_changes = !changed_keys.is_empty();
        let is_settled = self.status() == SaveStatus::Idle;
        has_changes || !is_settled
    }

    pub fn change(self, edit: impl FnOnce(&mut V)) {
        let mut draft = self.draft;
        draft.with_mut(edit);
        let current = *self.status.peek();
        let next = status_after_edit_of(current);
        if next != current {
            let mut status = self.status;
            status.set(next);
        }
    }

    pub fn discard(self) {
        let saved = self.saved.peek().clone();
        let mut draft = self.draft;
        draft.set(saved);
    }

    pub fn save(self) {
        let is_saving = *self.status.peek() == SaveStatus::Saving;
        if is_saving {
            return;
        }
        let snapshot = self.draft.peek().clone();
        let mut pending = self.pending;
        let mut status = self.status;
        pending.set(Some(snapshot));
        status.set(SaveStatus::Saving);
    }
}

fn finish_saving<V: SettingsValues>(
    mut saved: Signal<V>,
    pending: Signal<Option<V>>,
    mut status: Signal<SaveStatus>,
    on_saved: EventHandler<V>,
) {
    let snapshot = pending.peek().clone();
    if let Some(values) = snapshot {
        saved.set(values.clone());
        on_saved.call(values);
    }
    status.set(SaveStatus::Saved);
}

/// Keeps the saved values and the draft apart. Saving stands in for a request with a fixed
/// delay, then holds the Saved state long enough to be read. The shell hears each save, so a
/// page opened again starts from what was saved.
pub fn use_settings_draft<V: SettingsValues>(
    initial_values: V,
    on_saved: EventHandler<V>,
) -> SettingsDraft<V> {
    let first_values = initial_values.clone();
    let saved = use_signal(move || first_values);
    let draft = use_signal(move || initial_values);
    let pending = use_signal(|| None::<V>);
    let mut status = use_signal(|| SaveStatus::Idle);
    use_cleanup_effect(move || {
        let is_saving = status() == SaveStatus::Saving;
        if !is_saving {
            return;
        }
        let finish = move || finish_saving(saved, pending, status, on_saved);
        let timer = start_timeout(finish, SAVE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        let is_saved = status() == SaveStatus::Saved;
        if !is_saved {
            return;
        }
        let timer = start_timeout(move || status.set(SaveStatus::Idle), SAVED_HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    SettingsDraft {
        saved,
        draft,
        pending,
        status,
    }
}

pub fn has_change_in(changed_keys: &[&'static str], section_keys: &[&'static str]) -> bool {
    section_keys.iter().any(|key| changed_keys.contains(key))
}

/// The page: a title, a line under it, the sections, and the bar pinned to the bottom.
#[component]
pub fn SettingsPage(
    title: &'static str,
    #[props(into)] line: String,
    bar: Element,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col overflow-y-auto",
            div { class: "mx-auto flex w-full max-w-4xl flex-1 flex-col gap-6 px-4 py-8 md:gap-8 md:px-6 md:py-10",
                header { class: "flex flex-col gap-1",
                    h1 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{title}"
                    }
                    p { class: "text-muted-foreground text-[13px] text-pretty", "{line}" }
                }
                {children}
            }
            {bar}
        }
    }
}

/// A section of the rail: its tab, and whether it holds unsaved changes.
#[derive(Clone, Copy)]
pub struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    pub has_changes: bool,
}

#[component]
fn UnsavedDot(is_shown: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = dot_variants_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);
    rsx! {
        if presence.is_mounted() {
            span {
                class: "bg-primary ml-auto size-1.5 shrink-0 rounded-full",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                span { class: "sr-only", "Unsaved changes" }
            }
        }
    }
}

/// Sections as tabs: a rail beside the column on wide screens, a row above it on phones. One
/// highlight travels between them. A plain function, as its items hold icons, which props
/// cannot compare.
pub fn section_tabs(
    label: &'static str,
    items: &[NavItem],
    value: &'static str,
    mut on_value_change: impl FnMut(&'static str) + 'static,
    children: Element,
) -> Element {
    let ids: Vec<&'static str> = items.iter().map(|item| item.id).collect();
    let change_value = move |next: String| {
        let found = ids.iter().find(|id| **id == next);
        if let Some(id) = found {
            on_value_change(id);
        }
    };
    rsx! {
        TabsPrimitive {
            value,
            on_value_change: change_value,
            orientation: Orientation::Vertical,
            class: TABS,
            TabsListPrimitive { aria_label: label, class: TAB_LIST,
                for item in items.iter() {
                    TabsTabPrimitive { key: "{item.id}", value: item.id, class: TAB,
                        {(item.icon)(IconProps::default())}
                        "{item.label}"
                        UnsavedDot { is_shown: item.has_changes }
                    }
                }
                TabsIndicatorPrimitive { class: TAB_INDICATOR }
            }
            {children}
        }
    }
}

fn panel_key_of(key: &&'static str) -> &'static str {
    key
}

/// The panel's one row: entering on mount once the person has switched sections, at rest on the
/// section shown at first. `should_enter` never changes for a panel, so the hooks keep their
/// order.
fn use_panel_list(should_enter: bool) -> PresenceList<&'static str, &'static str> {
    let items = [PANEL_KEY];
    if should_enter {
        return use_entering_presence_list(&items, panel_key_of, PresenceMode::Sync);
    }
    use_presence_list(&items, panel_key_of, PresenceMode::Sync)
}

#[component]
fn PanelRow(presence: PresenceRow, motion: PresenceMotion, children: Element) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "flex flex-col gap-8",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// What the panel draws each time its tab opens it.
#[component]
fn PanelBody(animates_in: bool, children: Element) -> Element {
    let should_enter = use_hook(|| animates_in);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = panel_variants_of(should_reduce_motion());
    let list = use_panel_list(should_enter);
    let rows = list.rows();
    rsx! {
        for row in rows {
            PanelRow { key: "{row.key}", presence: row.presence, motion, {children.clone()} }
        }
    }
}

/// A section's panel. `animates_in` is false on the section shown at first, so nothing moves
/// on load.
#[component]
pub fn SectionPanel(value: &'static str, animates_in: bool, children: Element) -> Element {
    rsx! {
        TabsPanelPrimitive { value, class: PANEL,
            PanelBody { animates_in, {children} }
        }
    }
}

#[component]
pub fn SettingsSection(title: &'static str, line: &'static str, children: Element) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    rsx! {
        section { aria_labelledby: labelled_by, class: "flex flex-col gap-3",
            div { class: "flex items-end justify-between gap-3",
                div { class: "flex flex-col gap-0.5",
                    h2 { id: heading_id, class: "text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground text-xs", "{line}" }
                }
            }
            div { class: SETTINGS_SURFACE, {children} }
        }
    }
}

#[component]
pub fn SettingsRow(
    label: &'static str,
    line: Element,
    #[props(into)] label_id: Option<String>,
    #[props(into)] line_id: Option<String>,
    #[props(into)] html_for: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex min-h-14 flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between sm:gap-6",
            div { class: "flex min-w-0 flex-col gap-0.5",
                if let Some(target) = html_for {
                    label { id: label_id, r#for: target, class: ROW_LABEL, "{label}" }
                } else {
                    p { id: label_id, class: ROW_LABEL, "{label}" }
                }
                p { id: line_id, class: "text-muted-foreground text-xs", {line} }
            }
            div { class: "flex shrink-0 flex-col sm:items-end", {children} }
        }
    }
}

fn save_label_of(status: SaveStatus) -> &'static str {
    match status {
        SaveStatus::Saving => "Saving",
        SaveStatus::Saved => "Saved",
        SaveStatus::Idle => "Save changes",
    }
}

/// The glyph before the label: none while idle.
fn save_glyphs_of(status: SaveStatus) -> Vec<SaveStatus> {
    if status == SaveStatus::Idle {
        return Vec::new();
    }
    vec![status]
}

fn save_glyph_of(status: SaveStatus) -> Element {
    if status == SaveStatus::Saving {
        return rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        };
    }
    rsx! {
        CheckIcon {}
    }
}

fn status_key_of(status: &SaveStatus) -> SaveStatus {
    *status
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

#[component]
fn GlyphRow(status: SaveStatus, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {save_glyph_of(status)}
        }
    }
}

#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

/// The label becomes its next state and the pill resizes to it: Save changes, Saving, Saved.
#[component]
fn SaveButton(status: SaveStatus, on_save: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let label = save_label_of(status);
    let glyphs = save_glyphs_of(status);
    let is_busy = status != SaveStatus::Idle;
    let glyph_list = use_presence_list(&glyphs, status_key_of, PresenceMode::PopLayout);
    let label_list = use_swap(&label, label_key_of);
    let glyph_rows = glyph_list.rows();
    let label_rows = label_list.rows();
    rsx! {
        Button {
            size: ButtonSize::Sm,
            disabled: is_busy,
            focusable_when_disabled: true,
            onclick: move |_| on_save.call(()),
            class: "data-disabled:opacity-100",
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-1.5",
                for row in glyph_rows {
                    GlyphRow {
                        key: "{row.key:?}",
                        status: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
                for row in label_rows {
                    LabelRow {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

fn change_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 unsaved change".to_string();
    }
    format!("{count} unsaved changes")
}

fn bar_message_of(status: SaveStatus, change_count: usize) -> String {
    if status == SaveStatus::Saved {
        return "All changes saved".to_string();
    }
    change_count_label_of(change_count)
}

/// The bar that holds the unsaved changes. `message` replaces the count, for example to say
/// what blocks the save.
#[component]
pub fn UnsavedBar(
    is_shown: bool,
    status: SaveStatus,
    change_count: usize,
    message: Option<String>,
    on_discard: EventHandler<()>,
    on_save: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = bar_variants_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);
    let default_text = bar_message_of(status, change_count);
    let text = message.unwrap_or(default_text);
    let is_busy = status != SaveStatus::Idle;
    rsx! {
        div { class: "pointer-events-none sticky bottom-0 z-20 flex justify-center px-4 pb-4",
            if presence.is_mounted() {
                div {
                    role: "region",
                    aria_label: "Unsaved changes",
                    class: BAR,
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    p {
                        role: "status",
                        class: "min-w-0 flex-1 truncate text-[13px] tabular-nums",
                        "{text}"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: is_busy,
                        onclick: move |_| on_discard.call(()),
                        "Discard"
                    }
                    SaveButton { status, on_save }
                }
            }
        }
    }
}

/// One value of a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
}

#[component]
fn Thumb(group: TravelGroup, transition: Transition) -> Element {
    let thumb = use_travel(group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: THUMB,
            "data-ndekoui-travel": thumb.mark(),
            onmounted: move |event| thumb.on_mounted(event),
        }
    }
}

/// A setting with two to four values as one segmented radio group. The thumb slides to the
/// picked value.
#[component]
fn SegmentedChoice(
    options: &'static [ChoiceOption],
    value: &'static str,
    labelled_by: String,
    described_by: String,
    disabled: bool,
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = thumb_travel_of(should_reduce_motion());
    let thumb = use_travel_group();
    let change_value = move |next: String| {
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    rsx! {
        RadioGroupPrimitive {
            value,
            on_value_change: change_value,
            disabled,
            aria_labelledby: labelled_by,
            aria_describedby: described_by,
            class: SEGMENTED,
            for option in options.iter() {
                RadioPrimitive {
                    key: "{option.value}",
                    value: option.value,
                    class: SEGMENT,
                    if option.value == value {
                        Thumb { group: thumb, transition: travel }
                    }
                    span { class: "relative", "{option.label}" }
                }
            }
        }
    }
}

/// A field error that grows in under its control and folds away once the person types again.
#[component]
pub fn ErrorPresence(id: String, error: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = error_variants_of(should_reduce_motion());
    let has_error = error.is_some();
    let presence = use_presence(has_error, motion);
    // The error folds away with the last words it showed.
    let mut kept_error = use_hook(|| CopyValue::new(String::new()));
    if let Some(text) = error {
        kept_error.set(text);
    }
    let shown_error = kept_error.cloned();
    rsx! {
        if presence.is_mounted() {
            p {
                id,
                class: ERROR,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                span { class: "block pt-1.5", "{shown_error}" }
            }
        }
    }
}

#[component]
pub fn TextRow(
    #[props(into)] input_id: String,
    label: &'static str,
    #[props(into)] line: String,
    #[props(into)] value: String,
    error: Option<String>,
    auto_complete: &'static str,
    r#type: Option<&'static str>,
    input_mode: Option<&'static str>,
    placeholder: Option<&'static str>,
    max_length: Option<u32>,
    on_value_change: EventHandler<String>,
) -> Element {
    let error_id = use_id();
    let has_error = error.is_some();
    let described_by = described_by_of(has_error, &error_id);
    let max_length_text = max_length.map(|length| length.to_string());
    let label_for = input_id.clone();
    rsx! {
        SettingsRow { label, line: rsx! { "{line}" }, html_for: label_for,
            Input {
                id: input_id,
                value,
                on_value_change,
                class: "w-full sm:w-64",
                aria_invalid: "{has_error}",
                aria_describedby: described_by,
                r#type,
                autocomplete: auto_complete,
                inputmode: input_mode,
                placeholder,
                maxlength: max_length_text,
            }
            ErrorPresence { id: error_id, error }
        }
    }
}

#[component]
pub fn SwitchRow(
    label: &'static str,
    line: Element,
    checked: bool,
    #[props(default)] disabled: bool,
    on_checked_change: EventHandler<bool>,
) -> Element {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    rsx! {
        SettingsRow {
            label,
            line,
            label_id,
            line_id,
            Switch {
                checked,
                disabled,
                on_checked_change,
                aria_labelledby: labelled_by,
                aria_describedby: described_by,
            }
        }
    }
}

fn select_labels_of(options: &'static [ChoiceOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

#[component]
pub fn SelectRow(
    label: &'static str,
    line: &'static str,
    value: &'static str,
    options: &'static [ChoiceOption],
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let label_id = use_id();
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    let picked = Some(value.to_string());
    let labelled_by = label_id.clone();
    rsx! {
        SettingsRow { label, line: rsx! { "{line}" }, label_id,
            Select {
                items: select_labels_of(options),
                value: picked,
                on_value_change: change_value,
                SelectTrigger { aria_labelledby: labelled_by, class: "w-full sm:w-64", SelectValue {} }
                SelectContent { align: Align::End,
                    for option in options.iter() {
                        SelectItem { key: "{option.value}", value: option.value, "{option.label}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ChoiceRow(
    label: &'static str,
    line: Element,
    value: &'static str,
    options: &'static [ChoiceOption],
    #[props(default)] disabled: bool,
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    rsx! {
        SettingsRow {
            label,
            line,
            label_id,
            line_id,
            SegmentedChoice {
                options,
                value,
                labelled_by,
                described_by,
                disabled,
                on_value_change,
            }
        }
    }
}
