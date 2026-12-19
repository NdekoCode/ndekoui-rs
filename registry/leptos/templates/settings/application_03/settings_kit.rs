use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, Icon, IconProps, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceList, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, TravelGroup, use_entering_presence_list, use_presence, use_presence_list,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};
use ndekoui_leptos::{Orientation, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SaveStatus {
    Idle,
    Saving,
    Saved,
}

/// Values a settings page edits: it tells which of them a draft changed.
pub trait SettingsValues: Clone + Send + Sync + 'static {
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
    saved: RwSignal<V>,
    draft: RwSignal<V>,
    pending: RwSignal<Option<V>>,
    status: RwSignal<SaveStatus>,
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
        self.draft.with(read)
    }

    /// Reads the values as last saved, following them.
    pub fn with_saved<R>(self, read: impl FnOnce(&V) -> R) -> R {
        self.saved.with(read)
    }

    /// The names of the values the draft changed, following both.
    pub fn changed_keys(self) -> Vec<&'static str> {
        let saved = self.saved;
        self.draft
            .with(|draft| saved.with(|saved| saved.changed_keys(draft)))
    }

    pub fn status(self) -> SaveStatus {
        self.status.get()
    }

    /// Whether the bar shows: while there are changes, and until the save has settled.
    pub fn is_bar_shown(self) -> bool {
        let changed_keys = self.changed_keys();
        let has_changes = !changed_keys.is_empty();
        let is_settled = self.status.get() == SaveStatus::Idle;
        has_changes || !is_settled
    }

    pub fn change(self, edit: impl FnOnce(&mut V)) {
        self.draft.update(edit);
        let current = self.status.get_untracked();
        let next = status_after_edit_of(current);
        if next != current {
            self.status.set(next);
        }
    }

    pub fn discard(self) {
        let saved = self.saved.get_untracked();
        self.draft.set(saved);
    }

    pub fn save(self) {
        let is_saving = self.status.get_untracked() == SaveStatus::Saving;
        if is_saving {
            return;
        }
        let snapshot = self.draft.get_untracked();
        self.pending.set(Some(snapshot));
        self.status.set(SaveStatus::Saving);
    }
}

fn finish_saving<V: SettingsValues>(
    saved: RwSignal<V>,
    pending: RwSignal<Option<V>>,
    status: RwSignal<SaveStatus>,
    on_saved: Callback<V>,
) {
    let snapshot = pending.get_untracked();
    if let Some(values) = snapshot {
        saved.set(values.clone());
        on_saved.run(values);
    }
    status.set(SaveStatus::Saved);
}

/// Keeps the saved values and the draft apart. Saving stands in for a request with a fixed
/// delay, then holds the Saved state long enough to be read. The shell hears each save, so a
/// page opened again starts from what was saved.
pub fn use_settings_draft<V: SettingsValues>(
    initial_values: V,
    on_saved: Callback<V>,
) -> SettingsDraft<V> {
    let saved = RwSignal::new(initial_values.clone());
    let draft = RwSignal::new(initial_values);
    let pending = RwSignal::new(None::<V>);
    let status = RwSignal::new(SaveStatus::Idle);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_saving = status.get() == SaveStatus::Saving;
        if !is_saving {
            return;
        }
        let finish = move || finish_saving(saved, pending, status, on_saved);
        let timer = start_timeout(finish, SAVE_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let is_saved = status.get() == SaveStatus::Saved;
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
    #[prop(into)] line: Signal<String>,
    #[prop(into)] bar: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col overflow-y-auto">
            <div class="mx-auto flex w-full max-w-4xl flex-1 flex-col gap-6 px-4 py-8 md:gap-8 md:px-6 md:py-10">
                <header class="flex flex-col gap-1">
                    <h1 class="text-2xl font-semibold text-balance sm:text-3xl">{title}</h1>
                    <p class="text-muted-foreground text-[13px] text-pretty">{move || line.get()}</p>
                </header>
                {children()}
            </div>
            {bar.run()}
        </div>
    }
}

/// A section of the rail: its tab, and whether it holds unsaved changes.
#[derive(Clone, Copy)]
pub struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    pub has_changes: Signal<bool>,
}

#[component]
fn UnsavedDot(is_shown: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || dot_variants_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    view! {
        <Show when=move || presence.is_mounted()>
            <span
                class="bg-primary ml-auto size-1.5 shrink-0 rounded-full"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <span class="sr-only">"Unsaved changes"</span>
            </span>
        </Show>
    }
}

fn tab_of(item: NavItem) -> impl IntoView + use<> {
    let glyph = (item.icon)(IconProps::builder().build());
    view! {
        <TabsTabPrimitive value=item.id class=TAB>
            {glyph}
            {item.label}
            <UnsavedDot is_shown=item.has_changes />
        </TabsTabPrimitive>
    }
}

/// Sections as tabs: a rail beside the column on wide screens, a row above it on phones. One
/// highlight travels between them.
#[component]
pub fn SectionTabs(
    label: &'static str,
    items: Vec<NavItem>,
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] on_value_change: Callback<&'static str>,
    children: Children,
) -> impl IntoView {
    let ids: Vec<&'static str> = items.iter().map(|item| item.id).collect();
    let change_value = move |next: String| {
        let found = ids.iter().find(|id| **id == next);
        if let Some(id) = found {
            on_value_change.run(*id);
        }
    };
    let tab_value = Signal::derive(move || value.get().to_string());
    // Drawn inside the tabs, so each tab reads their context; built once, so the highlight and
    // the focus stay while the dots change.
    let tabs = move || {
        let tabs = items.iter().map(|item| tab_of(*item));
        tabs.collect_view()
    };
    view! {
        <TabsPrimitive
            value=tab_value
            on_value_change=change_value
            orientation=Orientation::Vertical
            class=TABS
        >
            <TabsListPrimitive attr:aria-label=label class=TAB_LIST>
                {tabs}
                <TabsIndicatorPrimitive class=TAB_INDICATOR />
            </TabsListPrimitive>
            {children()}
        </TabsPrimitive>
    }
}

fn panel_key_of(key: &&'static str) -> &'static str {
    key
}

/// The panel's one row: entering on mount once the person has switched sections, at rest on the
/// section shown at first.
fn panel_list_of(should_enter: bool) -> PresenceList<&'static str, &'static str> {
    let items = Signal::stored(vec![PANEL_KEY]);
    if should_enter {
        return use_entering_presence_list(items, panel_key_of, PresenceMode::Sync);
    }
    use_presence_list(items, panel_key_of, PresenceMode::Sync)
}

#[component]
fn PanelRow(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div class="flex flex-col gap-8" style=move || presence.style() node_ref=presence.node()>
            {content()}
        </div>
    }
}

/// What the panel draws each time its tab opens it.
#[component]
fn PanelBody(
    animates_in: Signal<bool>,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let should_enter = animates_in.get_untracked();
    let list = panel_list_of(should_enter);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <PanelRow presence=row.presence motion=motion content=content.clone() />
        </For>
    }
}

/// A section's panel. `animates_in` is false on the section shown at first, so nothing moves
/// on load.
#[component]
pub fn SectionPanel(
    value: &'static str,
    #[prop(into)] animates_in: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || panel_variants_of(should_reduce_motion.get()));
    view! {
        <TabsPanelPrimitive value=value class=PANEL>
            <PanelBody animates_in=animates_in motion=motion content=children.clone() />
        </TabsPanelPrimitive>
    }
}

#[component]
pub fn SettingsSection(
    title: &'static str,
    line: &'static str,
    children: Children,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex items-end justify-between gap-3">
                <div class="flex flex-col gap-0.5">
                    <h2 id=heading_id class="text-sm font-medium">
                        {title}
                    </h2>
                    <p class="text-muted-foreground text-xs">{line}</p>
                </div>
            </div>
            <div class=SETTINGS_SURFACE>{children()}</div>
        </section>
    }
}

/// The row's label: a `<label>` for a control it names, a paragraph otherwise.
fn row_label_of(
    label: &'static str,
    label_id: Option<String>,
    html_for: Option<String>,
) -> AnyView {
    if let Some(target) = html_for {
        return view! {
            <label id=label_id for=target class=ROW_LABEL>
                {label}
            </label>
        }
        .into_any();
    }
    view! {
        <p id=label_id class=ROW_LABEL>
            {label}
        </p>
    }
    .into_any()
}

#[component]
pub fn SettingsRow(
    label: &'static str,
    #[prop(into)] line: ViewFn,
    #[prop(optional, into)] label_id: Option<String>,
    #[prop(optional, into)] line_id: Option<String>,
    #[prop(optional, into)] html_for: Option<String>,
    children: Children,
) -> impl IntoView {
    let label_view = row_label_of(label, label_id, html_for);
    view! {
        <div class="flex min-h-14 flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
            <div class="flex min-w-0 flex-col gap-0.5">
                {label_view}
                <p id=line_id class="text-muted-foreground text-xs">
                    {line.run()}
                </p>
            </div>
            <div class="flex shrink-0 flex-col sm:items-end">{children()}</div>
        </div>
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

fn save_glyph_of(status: SaveStatus) -> AnyView {
    if status == SaveStatus::Saving {
        return view! { <LoaderCircleIcon class="animate-spin" /> }.into_any();
    }
    view! { <CheckIcon /> }.into_any()
}

fn status_key_of(status: &SaveStatus) -> SaveStatus {
    *status
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

#[component]
fn GlyphRow(
    status: SaveStatus,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {save_glyph_of(status)}
        </span>
    }
}

#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// The label becomes its next state and the pill resizes to it: Save changes, Saving, Saved.
#[component]
fn SaveButton(status: Signal<SaveStatus>, on_save: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label = Signal::derive(move || save_label_of(status.get()));
    let glyphs = Signal::derive(move || save_glyphs_of(status.get()));
    let is_busy = Signal::derive(move || status.get() != SaveStatus::Idle);
    let glyph_list = use_presence_list(glyphs, status_key_of, PresenceMode::PopLayout);
    let label_list = use_swap(label, label_key_of);
    let save = move |_: ev::MouseEvent| on_save.run(());
    view! {
        <Button
            size=ButtonSize::Sm
            disabled=is_busy
            focusable_when_disabled=true
            on_click=save
            class="data-disabled:opacity-100"
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-1.5"
            >
                <For each=move || glyph_list.rows() key=|row| row.key let:row>
                    <GlyphRow status=row.item presence=row.presence motion=motion />
                </For>
                <For each=move || label_list.rows() key=|row| row.key let:row>
                    <LabelRow label=row.item presence=row.presence motion=motion />
                </For>
            </AnimatedSize>
        </Button>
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
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] status: Signal<SaveStatus>,
    #[prop(into)] change_count: Signal<usize>,
    #[prop(into)] message: Signal<Option<String>>,
    on_discard: Callback<()>,
    on_save: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || bar_variants_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    let text = Signal::derive(move || {
        let default_text = bar_message_of(status.get(), change_count.get());
        let custom = message.get();
        custom.unwrap_or(default_text)
    });
    let is_busy = Signal::derive(move || status.get() != SaveStatus::Idle);
    let discard = move |_: ev::MouseEvent| on_discard.run(());
    view! {
        <div class="pointer-events-none sticky bottom-0 z-20 flex justify-center px-4 pb-4">
            <Show when=move || presence.is_mounted()>
                <div
                    role="region"
                    aria-label="Unsaved changes"
                    class=BAR
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    <p role="status" class="min-w-0 flex-1 truncate text-[13px] tabular-nums">
                        {move || text.get()}
                    </p>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_busy
                        on_click=discard
                    >
                        "Discard"
                    </Button>
                    <SaveButton status=status on_save=on_save />
                </div>
            </Show>
        </div>
    }
}

/// One value of a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
}

#[component]
fn Thumb(group: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let thumb = use_travel(group, transition);
    view! { <span aria-hidden="true" node_ref=thumb.node() class=THUMB></span> }
}

fn segment_of(
    option: &'static ChoiceOption,
    value: Signal<&'static str>,
    thumb: TravelGroup,
    travel: Signal<Transition>,
) -> impl IntoView + use<> {
    let is_picked = move || value.get() == option.value;
    let thumb_view = move || is_picked().then(|| view! { <Thumb group=thumb transition=travel /> });
    view! {
        <RadioPrimitive value=option.value class=SEGMENT>
            {thumb_view}
            <span class="relative">{option.label}</span>
        </RadioPrimitive>
    }
}

/// A setting with two to four values as one segmented radio group. The thumb slides to the
/// picked value.
#[component]
fn SegmentedChoice(
    options: &'static [ChoiceOption],
    value: Signal<&'static str>,
    labelled_by: String,
    described_by: String,
    disabled: Signal<bool>,
    on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || thumb_travel_of(should_reduce_motion.get()));
    let thumb = use_travel_group();
    let change_value = move |next: String| {
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    let group_value = Signal::derive(move || value.get().to_string());
    // Drawn inside the group, so each radio reads its context.
    let segments = move || {
        let segments = options
            .iter()
            .map(|option| segment_of(option, value, thumb, travel));
        segments.collect_view()
    };
    view! {
        <RadioGroupPrimitive
            value=group_value
            on_value_change=change_value
            disabled=disabled
            attr:aria-labelledby=labelled_by
            attr:aria-describedby=described_by
            class=SEGMENTED
        >
            {segments}
        </RadioGroupPrimitive>
    }
}

/// The error shown, or the last one while it folds away.
fn kept_error_of(current: Option<String>, last: Option<&String>) -> String {
    if let Some(text) = current {
        return text;
    }
    let Some(kept) = last else {
        return String::new();
    };
    kept.clone()
}

/// A field error that grows in under its control and folds away once the person types again.
#[component]
pub fn ErrorPresence(id: String, #[prop(into)] error: Signal<Option<String>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || error_variants_of(should_reduce_motion.get()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let presence = use_presence(has_error, motion);
    let shown_error = Memo::new(move |last: Option<&String>| {
        let current = error.get();
        kept_error_of(current, last)
    });
    let id = StoredValue::new(id);
    view! {
        <Show when=move || presence.is_mounted()>
            <p
                id=id.get_value()
                class=ERROR
                style=move || presence.style()
                node_ref=presence.node()
            >
                <span class="block pt-1.5">{move || shown_error.get()}</span>
            </p>
        </Show>
    }
}

#[component]
pub fn TextRow(
    input_id: String,
    label: &'static str,
    #[prop(into)] line: Signal<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(into, optional)] error: Signal<Option<String>>,
    auto_complete: &'static str,
    #[prop(optional)] r#type: Option<&'static str>,
    #[prop(optional)] input_mode: Option<&'static str>,
    #[prop(optional)] placeholder: Option<&'static str>,
    #[prop(optional)] max_length: Option<u32>,
    #[prop(into)] on_value_change: Callback<String>,
) -> impl IntoView {
    let error_id = use_id();
    let presence_id = error_id.clone();
    let label_for = input_id.clone();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = Signal::derive(move || described_by_of(has_error.get(), &error_id));
    let is_invalid = move || has_error.get().to_string();
    let max_length_text = max_length.map(|length| length.to_string());
    view! {
        <SettingsRow label=label line=move || line.get() html_for=label_for>
            <Input
                id=input_id
                value=value
                on_value_change=on_value_change
                aria_describedby=described_by
                class="w-full sm:w-64"
                attr:aria-invalid=is_invalid
                attr:r#type=r#type
                attr:autocomplete=auto_complete
                attr:inputmode=input_mode
                attr:placeholder=placeholder
                attr:maxlength=max_length_text
            />
            <ErrorPresence id=presence_id error=error />
        </SettingsRow>
    }
}

#[component]
pub fn SwitchRow(
    label: &'static str,
    #[prop(into)] line: ViewFn,
    #[prop(into)] checked: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] on_checked_change: Callback<bool>,
) -> impl IntoView {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    view! {
        <SettingsRow label=label line=line label_id=label_id line_id=line_id>
            <Switch
                checked=checked
                disabled=disabled
                on_checked_change=on_checked_change
                attr:aria-labelledby=labelled_by
                attr:aria-describedby=described_by
            />
        </SettingsRow>
    }
}

fn select_labels_of(options: &'static [ChoiceOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

fn select_item_of(option: &'static ChoiceOption) -> impl IntoView + use<> {
    view! { <SelectItem value=option.value>{option.label}</SelectItem> }
}

#[component]
pub fn SelectRow(
    label: &'static str,
    line: &'static str,
    #[prop(into)] value: Signal<&'static str>,
    options: &'static [ChoiceOption],
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let label_id = use_id();
    let labelled_by = label_id.clone();
    let picked = Signal::derive(move || Some(value.get().to_string()));
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    // The list draws its items again each time it opens.
    let items = move || {
        let items = options.iter().map(select_item_of);
        items.collect_view()
    };
    view! {
        <SettingsRow label=label line=move || line label_id=label_id>
            <Select items=select_labels_of(options) value=picked on_value_change=change_value>
                <SelectTrigger attr:aria-labelledby=labelled_by class="w-full sm:w-64">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align=Align::End>{items}</SelectContent>
            </Select>
        </SettingsRow>
    }
}

#[component]
pub fn ChoiceRow(
    label: &'static str,
    #[prop(into)] line: ViewFn,
    #[prop(into)] value: Signal<&'static str>,
    options: &'static [ChoiceOption],
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    view! {
        <SettingsRow label=label line=line label_id=label_id line_id=line_id>
            <SegmentedChoice
                options=options
                value=value
                labelled_by=labelled_by
                described_by=described_by
                disabled=disabled
                on_value_change=on_value_change
            />
        </SettingsRow>
    }
}
