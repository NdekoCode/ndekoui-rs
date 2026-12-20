#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_dioxus::{Orientation, cn, use_id, use_prefers_reduced_motion};

const ROOT: &str = "grid gap-4";

const LIST: &str = "flex gap-1 data-[orientation=vertical]:flex-col";

const THUMBNAILS: &str = "flex flex-wrap gap-2 p-1";

const LIST_INDICATOR: &str = "bg-card hairline-ring ring-foreground/10 dark:bg-foreground/[0.06] dark:ring-foreground/15 z-0 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.08)]";

const THUMBNAILS_INDICATOR: &str = "outline-primary z-20 rounded-lg outline-2 outline-offset-2";

const INDICATOR_MOTION: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) transition-[translate,width,height] duration-250 ease-(--ease-out-strong)";

const TAB: &str = "relative z-10 cursor-pointer text-left outline-none select-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

const LIST_TAB: &str = "text-muted-foreground hover:text-foreground data-active:text-foreground flex flex-col gap-0.5 rounded-lg px-3 py-2.5 transition-colors duration-150";

const THUMBNAILS_TAB: &str = "size-14 overflow-hidden rounded-lg opacity-60 transition-opacity duration-150 hover:opacity-100 data-active:opacity-100";

const TITLE: &str = "text-sm font-medium text-balance";

const DESCRIPTION: &str = "text-muted-foreground text-[13px] leading-relaxed";

const FRAME: &str = "bg-foreground/[0.04] relative isolate aspect-[3/2] overflow-hidden rounded-xl";

const PANEL: &str = "focus-visible:outline-ring absolute inset-0 focus-visible:outline-2 focus-visible:-outline-offset-2";

const IMAGE: &str = "size-full object-cover";

const FADE_IN: &str = "opacity 200ms var(--ease-out-strong)";

const CLIP_IN: &str = "clip-path 320ms var(--ease-in-out-strong)";

const HIDE_AFTER_FADE: &str = "opacity 0s linear 200ms";

const HIDE_AFTER_CLIP: &str = "clip-path 0s linear 320ms";

const NO_CLIP: &str = "none";

const SHOWN_CLIP: &str = "inset(0 0 0 0)";

/// `data-index` until the page has the panels.
const NO_INDEX: &str = "-1";

/// How the tabs are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTabsListVariant {
    /// Rows with a title and a description.
    #[default]
    List,
    /// Small pictures.
    Thumbnails,
}

impl ImageTabsListVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Thumbnails => "thumbnails",
        }
    }

    fn list_class(self) -> &'static str {
        match self {
            Self::List => LIST,
            Self::Thumbnails => THUMBNAILS,
        }
    }

    fn indicator_class(self) -> &'static str {
        match self {
            Self::List => LIST_INDICATOR,
            Self::Thumbnails => THUMBNAILS_INDICATOR,
        }
    }

    fn tab_class(self) -> &'static str {
        match self {
            Self::List => LIST_TAB,
            Self::Thumbnails => THUMBNAILS_TAB,
        }
    }
}

/// How a picture takes the place of the last one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTabsTransition {
    #[default]
    Fade,
    /// The new picture is uncovered from the side of its tab.
    Clip,
}

/// The tabs' state, for a part of the caller's own.
#[derive(Clone, Copy, PartialEq)]
pub struct ImageTabsContext {
    /// The chosen value.
    pub value: ReadSignal<String>,
    /// The value chosen before it.
    pub previous_value: ReadSignal<Option<String>>,
    /// Which way the tabs lie.
    pub orientation: ReadSignal<Orientation>,
}

/// A tab or a panel of the tabs.
#[derive(Clone, PartialEq)]
struct PartEntry {
    value: String,
    id: String,
}

/// The tabs and panels, in order, which name each other in the page.
#[derive(Clone, Copy)]
struct ImageTabsParts {
    tabs: CopyValue<Vec<PartEntry>>,
    panels: CopyValue<Vec<PartEntry>>,
    /// Counts the parts that have mounted: none has on the server.
    mounted: Signal<usize>,
}

/// The value on show and the one before it.
#[derive(Clone, Copy)]
struct Shown {
    value: Signal<String>,
    previous: Signal<Option<String>>,
}

impl Shown {
    fn show(self, next: String) {
        let mut value = self.value;
        let last = value.peek().clone();
        let is_same = last == next;
        if is_same {
            return;
        }
        let mut previous = self.previous;
        previous.set(Some(last));
        value.set(next);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelState {
    Active,
    Previous,
    Idle,
}

impl PanelState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Previous => "previous",
            Self::Idle => "idle",
        }
    }

    fn stack_order(self) -> u8 {
        match self {
            Self::Active => 2,
            Self::Previous => 1,
            Self::Idle => 0,
        }
    }
}

/// The state of the `ImageTabs` around the caller. It panics outside one.
pub fn use_image_tabs() -> ImageTabsContext {
    use_context::<ImageTabsContext>()
}

/// Shares `value` with the parts below, as it is at each render.
fn use_shared<T: Clone + PartialEq + 'static>(value: T) -> Signal<T> {
    let mut shared = use_context_provider(|| Signal::new(value.clone()));
    let is_same = *shared.peek() == value;
    if !is_same {
        shared.set(value);
    }
    shared
}

fn index_in(entries: &[PartEntry], value: &str) -> Option<usize> {
    entries.iter().position(|entry| entry.value == value)
}

fn id_in(entries: &[PartEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

/// Lists a part for as long as its component lives, and gives its id.
fn use_listed(
    parts: ImageTabsParts,
    mut entries: CopyValue<Vec<PartEntry>>,
    value: &str,
) -> String {
    let id = use_id();
    let entry = use_hook(|| {
        let entry = PartEntry {
            value: value.to_string(),
            id: id.clone(),
        };
        entries.write().push(entry.clone());
        entry
    });
    let mut mounted = parts.mounted;
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let count = *mounted.peek();
        mounted.set(count + 1);
    });
    use_drop(move || entries.write().retain(|listed| *listed != entry));
    id
}

/// Which way the choice last moved, as Base UI names it.
fn direction_of(from: Option<usize>, to: Option<usize>, orientation: Orientation) -> &'static str {
    let (Some(from), Some(to)) = (from, to) else {
        return "none";
    };
    let is_forward = to > from;
    match (orientation, is_forward) {
        (Orientation::Vertical, true) => "down",
        (Orientation::Vertical, false) => "up",
        (Orientation::Horizontal, true) => "right",
        (Orientation::Horizontal, false) => "left",
    }
}

fn panel_state_of(value: &str, active: &str, previous: Option<&str>) -> PanelState {
    if value == active {
        return PanelState::Active;
    }
    if previous == Some(value) {
        return PanelState::Previous;
    }
    PanelState::Idle
}

/// Whether the panel comes after the chosen one. The panels are listed in
/// order, so a chosen panel not listed yet comes later.
fn is_after(own: Option<usize>, active: Option<usize>) -> bool {
    let Some(active) = active else {
        return false;
    };
    own.is_some_and(|own| own >= active)
}

fn hidden_clip_of(is_after: bool, orientation: Orientation) -> &'static str {
    match (orientation, is_after) {
        (Orientation::Vertical, true) => "inset(100% 0 0 0)",
        (Orientation::Vertical, false) => "inset(0 0 100% 0)",
        (Orientation::Horizontal, true) => "inset(0 0 0 100%)",
        (Orientation::Horizontal, false) => "inset(0 100% 0 0)",
    }
}

fn panel_style(opacity: u8, clip_path: &str, state: PanelState, transition: &str) -> String {
    let z_index = state.stack_order();
    format!("opacity:{opacity};clip-path:{clip_path};z-index:{z_index};transition:{transition}")
}

fn fade_style_of(state: PanelState) -> String {
    if state == PanelState::Idle {
        return panel_style(0, NO_CLIP, state, HIDE_AFTER_FADE);
    }
    panel_style(1, NO_CLIP, state, FADE_IN)
}

fn clip_style_of(state: PanelState, is_after: bool, orientation: Orientation) -> String {
    if state == PanelState::Idle {
        let clip_path = hidden_clip_of(is_after, orientation);
        return panel_style(1, clip_path, state, HIDE_AFTER_CLIP);
    }
    panel_style(1, SHOWN_CLIP, state, CLIP_IN)
}

fn transition_of(transition: ImageTabsTransition, reduces_motion: bool) -> ImageTabsTransition {
    if reduces_motion {
        return ImageTabsTransition::Fade;
    }
    transition
}

fn mark_of(is_set: bool) -> Option<&'static str> {
    is_set.then_some("")
}

fn panel_tab_index(is_open: bool) -> &'static str {
    if is_open {
        return "0";
    }
    "-1"
}

/// Tabs that change the picture beside them. The pictures fade into each
/// other, or uncover each other from the side of their tab.
#[component]
pub fn ImageTabs(
    /// Classes for the grid that holds the tabs and the frame.
    #[props(into)]
    class: Option<String>,
    /// The value chosen first.
    #[props(into)]
    default_value: String,
    /// The chosen value, when the caller holds it.
    #[props(into)]
    value: Option<String>,
    /// Runs with the new value each time the user chooses a tab.
    on_value_change: Option<EventHandler<String>>,
    /// Which way the tabs lie.
    #[props(default = Orientation::Vertical)]
    orientation: Orientation,
    /// An `ImageTabsList` and an `ImageTabsFrame`.
    children: Element,
) -> Element {
    let is_held_by_caller = value.is_some();
    let first = value.clone().unwrap_or(default_value);
    let shown = use_hook(|| Shown {
        value: Signal::new(first),
        previous: Signal::new(None),
    });
    if let Some(held) = value {
        shown.show(held);
    }
    let shared_orientation = use_shared(orientation);
    use_context_provider(|| ImageTabsContext {
        value: shown.value.into(),
        previous_value: shown.previous.into(),
        orientation: shared_orientation.into(),
    });
    use_context_provider(|| ImageTabsParts {
        tabs: CopyValue::new(Vec::new()),
        panels: CopyValue::new(Vec::new()),
        mounted: Signal::new(0),
    });
    let choose = move |next: String| {
        if !is_held_by_caller {
            shown.show(next.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next);
        }
    };
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_class]);
    let chosen = (shown.value)();
    rsx! {
        TabsPrimitive {
            value: chosen,
            on_value_change: choose,
            orientation,
            class: classes,
            {children}
        }
    }
}

/// The tabs, with the indicator that slides to the chosen one.
#[component]
pub fn ImageTabsList(
    /// Classes for the list.
    #[props(into)]
    class: Option<String>,
    /// How the tabs are drawn.
    #[props(default)]
    variant: ImageTabsListVariant,
    /// Whether a tab is chosen as soon as it gets the focus.
    #[props(default = true)]
    activate_on_focus: bool,
    /// The name of the list for screen readers.
    #[props(into)]
    aria_label: Option<String>,
    /// The `ImageTabsTab`s.
    children: Element,
) -> Element {
    use_shared(variant);
    let caller_class = class.unwrap_or_default();
    let classes = cn(&["relative", variant.list_class(), &caller_class]);
    let indicator_class = cn(&[INDICATOR_MOTION, variant.indicator_class()]);
    rsx! {
        TabsListPrimitive {
            "data-variant": variant.as_str(),
            activate_on_focus,
            aria_label,
            class: classes,
            {children}
            TabsIndicatorPrimitive { class: indicator_class }
        }
    }
}

/// What ties a tab to its panel.
pub struct TabLink {
    /// The id of the tab.
    pub id: String,
    /// The id of its panel, for `aria-controls`. None on the server.
    pub controls: Option<String>,
}

/// Lists the calling tab under `value`, so its panel names it.
pub fn use_tab_link(value: &str) -> TabLink {
    let parts = use_context::<ImageTabsParts>();
    let id = use_listed(parts, parts.tabs, value);
    let has_mounted = (parts.mounted)() > 0;
    let panel_id = id_in(&parts.panels.peek(), value);
    let controls = panel_id.filter(|_| has_mounted);
    TabLink { id, controls }
}

/// A tab that shows the picture of the same `value`.
#[component]
pub fn ImageTabsTab(
    /// The value the tab chooses.
    #[props(into)]
    value: String,
    /// Classes for the tab.
    #[props(into)]
    class: Option<String>,
    /// The name of the tab for screen readers, for a tab without text.
    #[props(into)]
    aria_label: Option<String>,
    /// Whether the tab ignores the user.
    #[props(default)]
    disabled: bool,
    /// What the tab shows.
    children: Element,
) -> Element {
    let variant = use_context::<Signal<ImageTabsListVariant>>();
    let TabLink { id, controls } = use_tab_link(&value);
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[TAB, variant().tab_class(), &caller_class]);
    rsx! {
        TabsTabPrimitive {
            value,
            id,
            disabled,
            class: classes,
            aria_label,
            aria_controls: controls,
            {children}
        }
    }
}

/// The title of a tab.
#[component]
pub fn ImageTabsTitle(
    /// Classes for the title.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_class]);
    rsx! {
        span { class: classes, {children} }
    }
}

/// The line under the title of a tab.
#[component]
pub fn ImageTabsDescription(
    /// Classes for the description.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_class]);
    rsx! {
        span { class: classes, {children} }
    }
}

/// The box the pictures share, one over the other.
#[component]
pub fn ImageTabsFrame(
    /// Classes for the frame.
    #[props(into)]
    class: Option<String>,
    /// How a picture takes the place of the last one. Under reduced motion
    /// it always fades.
    #[props(default)]
    transition: ImageTabsTransition,
    /// The `ImageTabsImage`s, or `ImageTabsPanel`s.
    children: Element,
) -> Element {
    let reduces_motion = use_prefers_reduced_motion();
    use_shared(transition_of(transition, reduces_motion()));
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[FRAME, &caller_class]);
    rsx! {
        div { class: classes, {children} }
    }
}

/// What the frame shows while the tab of the same `value` is chosen. It
/// stays in the page, out of reach, while another one is.
#[component]
pub fn ImageTabsPanel(
    /// The value of the tab that shows the panel.
    #[props(into)]
    value: String,
    /// Classes for the panel.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let context = use_image_tabs();
    let parts = use_context::<ImageTabsParts>();
    let transition = use_context::<Signal<ImageTabsTransition>>();
    let id = use_listed(parts, parts.panels, &value);
    let has_mounted = (parts.mounted)() > 0;
    let active = (context.value)();
    let previous = (context.previous_value)();
    let orientation = (context.orientation)();
    let state = panel_state_of(&value, &active, previous.as_deref());
    let is_open = state == PanelState::Active;
    let panels = parts.panels.peek();
    let index = index_in(&panels, &value);
    let active_index = index_in(&panels, &active);
    drop(panels);
    let style = match transition() {
        ImageTabsTransition::Fade => fade_style_of(state),
        ImageTabsTransition::Clip => {
            let is_after = is_after(index, active_index);
            clip_style_of(state, is_after, orientation)
        }
    };
    let tabs = parts.tabs.peek();
    let from = index_in(&tabs, &previous.unwrap_or_default());
    let to = index_in(&tabs, &active);
    let tab_id = id_in(&tabs, &value);
    drop(tabs);
    let direction = direction_of(from, to, orientation);
    let labelled_by = tab_id.filter(|_| has_mounted);
    let listed = index.filter(|_| has_mounted);
    let data_index = listed.map_or(NO_INDEX.to_string(), |index| index.to_string());
    let closed_mark = mark_of(!is_open);
    // Dioxus drops an empty `inert`, and browsers read `false` as inert too.
    let inert = (!is_open).then_some(true);
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[PANEL, &caller_class]);
    rsx! {
        div {
            "data-orientation": orientation.as_str(),
            "data-activation-direction": direction,
            id,
            role: "tabpanel",
            tabindex: panel_tab_index(is_open),
            "aria-labelledby": labelled_by,
            "data-hidden": closed_mark,
            inert,
            "data-index": data_index,
            "data-state": state.as_str(),
            style,
            class: classes,
            {children}
        }
    }
}

/// The picture the tab of the same `value` shows.
#[component]
pub fn ImageTabsImage(
    /// The value of the tab that shows the picture.
    #[props(into)]
    value: String,
    /// Where the picture is.
    #[props(into)]
    src: String,
    /// What the picture shows, in words.
    #[props(into)]
    alt: String,
    /// Classes for the picture.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[IMAGE, &caller_class]);
    rsx! {
        ImageTabsPanel { value,
            img {
                src,
                alt,
                draggable: "false",
                "decoding": "async",
                class: classes,
            }
        }
    }
}
