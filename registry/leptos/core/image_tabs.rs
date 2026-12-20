#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_leptos::{Orientation, cn, use_id, use_prefers_reduced_motion};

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
#[derive(Clone, Copy)]
pub struct ImageTabsContext {
    /// The chosen value.
    pub value: Signal<String>,
    /// The value chosen before it.
    pub previous_value: Signal<Option<String>>,
    /// Which way the tabs lie.
    pub orientation: Signal<Orientation>,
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
    tabs: RwSignal<Vec<PartEntry>>,
    panels: RwSignal<Vec<PartEntry>>,
    has_mounted: RwSignal<bool>,
}

/// The value on show and the one before it.
#[derive(Clone, PartialEq)]
struct Shown {
    value: String,
    previous: Option<String>,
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
    expect_context::<ImageTabsContext>()
}

fn index_in(entries: &[PartEntry], value: &str) -> Option<usize> {
    entries.iter().position(|entry| entry.value == value)
}

fn id_in(entries: &[PartEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

/// Lists a part for as long as its component lives.
fn list_part(entries: RwSignal<Vec<PartEntry>>, value: &str, id: &str) {
    let entry = PartEntry {
        value: value.to_string(),
        id: id.to_string(),
    };
    let leaving = entry.clone();
    entries.update(|entries| entries.push(entry));
    on_cleanup(move || {
        let _ = entries.try_update(|entries| entries.retain(|entry| *entry != leaving));
    });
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
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The value chosen first.
    #[prop(into)]
    default_value: String,
    /// The chosen value, when the caller holds it.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Runs with the new value each time the user chooses a tab.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// Which way the tabs lie.
    #[prop(into, default = Signal::stored(Orientation::Vertical))]
    orientation: Signal<Orientation>,
    /// An `ImageTabsList` and an `ImageTabsFrame`.
    children: Children,
) -> impl IntoView {
    let internal = RwSignal::new(default_value);
    let shown = Memo::new(move |last: Option<&Shown>| {
        let held = value.get();
        let chosen = held.unwrap_or_else(|| internal.get());
        let Some(last) = last else {
            return Shown {
                value: chosen,
                previous: None,
            };
        };
        let is_same = last.value == chosen;
        if is_same {
            return last.clone();
        }
        Shown {
            value: chosen,
            previous: Some(last.value.clone()),
        }
    });
    let context = ImageTabsContext {
        value: Signal::derive(move || shown.with(|shown| shown.value.clone())),
        previous_value: Signal::derive(move || shown.with(|shown| shown.previous.clone())),
        orientation,
    };
    let parts = ImageTabsParts {
        tabs: RwSignal::new(Vec::new()),
        panels: RwSignal::new(Vec::new()),
        has_mounted: RwSignal::new(false),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| parts.has_mounted.set(true));
    let choose = Callback::new(move |next: String| {
        internal.set(next.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT, &caller_class])
    });
    let chosen = Signal::derive(move || Some(context.value.get()));
    view! {
        <TabsPrimitive value=chosen on_value_change=choose orientation=orientation class=classes>
            <Provider value=context>
                <Provider value=parts>{children()}</Provider>
            </Provider>
        </TabsPrimitive>
    }
}

/// The tabs, with the indicator that slides to the chosen one.
#[component]
pub fn ImageTabsList(
    /// Classes for the list.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How the tabs are drawn.
    #[prop(optional)]
    variant: ImageTabsListVariant,
    /// Whether a tab is chosen as soon as it gets the focus.
    #[prop(into, default = Signal::stored(true))]
    activate_on_focus: Signal<bool>,
    /// The name of the list for screen readers.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// The `ImageTabsTab`s.
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", variant.list_class(), &caller_class])
    });
    let indicator_class = cn(&[INDICATOR_MOTION, variant.indicator_class()]);
    view! {
        <TabsListPrimitive
            attr:data-variant=variant.as_str()
            activate_on_focus=activate_on_focus
            attr:aria-label=move || aria_label.get()
            class=classes
        >
            <Provider value=variant>{children()}</Provider>
            <TabsIndicatorPrimitive class=indicator_class />
        </TabsListPrimitive>
    }
}

/// What ties a tab to its panel.
pub struct TabLink {
    /// The id of the tab.
    pub id: String,
    /// The id of its panel, for `aria-controls`. None on the server.
    pub controls: Signal<Option<String>>,
}

/// Lists the calling tab under `value`, so its panel names it.
pub fn use_tab_link(value: &str) -> TabLink {
    let parts = expect_context::<ImageTabsParts>();
    let id = use_id();
    list_part(parts.tabs, value, &id);
    let panel_value = value.to_string();
    let controls = Signal::derive(move || {
        let has_mounted = parts.has_mounted.get();
        if !has_mounted {
            return None;
        }
        parts.panels.with(|panels| id_in(panels, &panel_value))
    });
    TabLink { id, controls }
}

/// A tab that shows the picture of the same `value`.
#[component]
pub fn ImageTabsTab(
    /// The value the tab chooses.
    #[prop(into)]
    value: String,
    /// Classes for the tab.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The name of the tab for screen readers, for a tab without text.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// Whether the tab ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// What the tab shows.
    children: Children,
) -> impl IntoView {
    let variant = expect_context::<ImageTabsListVariant>();
    let TabLink { id, controls } = use_tab_link(&value);
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TAB, variant.tab_class(), &caller_class])
    });
    view! {
        <TabsTabPrimitive
            value=value
            id=id
            disabled=disabled
            class=classes
            attr:aria-label=move || aria_label.get()
            attr:aria-controls=move || controls.get()
        >
            {children()}
        </TabsTabPrimitive>
    }
}

/// The title of a tab.
#[component]
pub fn ImageTabsTitle(
    /// Classes for the title.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TITLE, &caller_class])
    };
    view! { <span class=classes>{children()}</span> }
}

/// The line under the title of a tab.
#[component]
pub fn ImageTabsDescription(
    /// Classes for the description.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[DESCRIPTION, &caller_class])
    };
    view! { <span class=classes>{children()}</span> }
}

/// The box the pictures share, one over the other.
#[component]
pub fn ImageTabsFrame(
    /// Classes for the frame.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How a picture takes the place of the last one. Under reduced motion
    /// it always fades.
    #[prop(optional)]
    transition: ImageTabsTransition,
    /// The `ImageTabsImage`s, or `ImageTabsPanel`s.
    children: Children,
) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let active_transition = Signal::derive(move || transition_of(transition, reduces_motion.get()));
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[FRAME, &caller_class])
    };
    view! {
        <div class=classes>
            <Provider value=active_transition>{children()}</Provider>
        </div>
    }
}

/// What the frame shows while the tab of the same `value` is chosen. It
/// stays in the page, out of reach, while another one is.
#[component]
pub fn ImageTabsPanel(
    /// The value of the tab that shows the panel.
    #[prop(into)]
    value: String,
    /// Classes for the panel.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_image_tabs();
    let parts = expect_context::<ImageTabsParts>();
    let transition = expect_context::<Signal<ImageTabsTransition>>();
    let id = use_id();
    list_part(parts.panels, &value, &id);
    let own_value = StoredValue::new(value);
    let state = Memo::new(move |_| {
        let own = own_value.get_value();
        let active = context.value.get();
        let previous = context.previous_value.get();
        panel_state_of(&own, &active, previous.as_deref())
    });
    let is_open = Memo::new(move |_| state.get() == PanelState::Active);
    let index = Memo::new(move |_| {
        let own = own_value.get_value();
        parts.panels.with(|panels| index_in(panels, &own))
    });
    let style = move || {
        let active = context.value.get();
        let active_index = parts.panels.with(|panels| index_in(panels, &active));
        let is_after = is_after(index.get(), active_index);
        match transition.get() {
            ImageTabsTransition::Fade => fade_style_of(state.get()),
            ImageTabsTransition::Clip => {
                clip_style_of(state.get(), is_after, context.orientation.get())
            }
        }
    };
    let direction = move || {
        let active = context.value.get();
        let previous = context.previous_value.get().unwrap_or_default();
        let (from, to) = parts.tabs.with(|tabs| {
            let from = index_in(tabs, &previous);
            let to = index_in(tabs, &active);
            (from, to)
        });
        direction_of(from, to, context.orientation.get())
    };
    let labelled_by = move || {
        let has_mounted = parts.has_mounted.get();
        if !has_mounted {
            return None;
        }
        let own = own_value.get_value();
        parts.tabs.with(|tabs| id_in(tabs, &own))
    };
    let data_index = move || {
        let has_mounted = parts.has_mounted.get();
        let listed = index.get().filter(|_| has_mounted);
        let Some(position) = listed else {
            return NO_INDEX.to_string();
        };
        position.to_string()
    };
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[PANEL, &caller_class])
    };
    view! {
        <div
            data-orientation=move || context.orientation.get().as_str()
            data-activation-direction=direction
            id=id
            role="tabpanel"
            tabindex=move || panel_tab_index(is_open.get())
            aria-labelledby=labelled_by
            data-hidden=move || mark_of(!is_open.get())
            inert=move || !is_open.get()
            data-index=data_index
            data-state=move || state.get().as_str()
            style=style
            class=classes
        >
            {children()}
        </div>
    }
}

/// The picture the tab of the same `value` shows.
#[component]
pub fn ImageTabsImage(
    /// The value of the tab that shows the picture.
    #[prop(into)]
    value: String,
    /// Where the picture is.
    #[prop(into)]
    src: String,
    /// What the picture shows, in words.
    #[prop(into)]
    alt: String,
    /// Classes for the picture.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[IMAGE, &caller_class])
    };
    view! {
        <ImageTabsPanel value=value>
            <img src=src alt=alt draggable="false" decoding="async" class=classes />
        </ImageTabsPanel>
    }
}
