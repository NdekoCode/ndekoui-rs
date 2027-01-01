#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::collections::HashMap;

use gpui::{Axis, Bounds, BoxShadow, FontWeight, ObjectFit, Pixels, Role, black};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

const INDICATOR_TRAVEL: Transition =
    Transition::tween(0.25, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FADE_IN: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CLIP_IN: Transition = Transition::tween(0.32, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTabsListVariant {
    #[default]
    List,
    Thumbnails,
}

impl ImageTabsListVariant {
    fn list_look(self) -> Look {
        match self {
            Self::List => Look::new()
                .flex()
                .gap_1()
                .when_data("orientation=vertical", |look| look.flex_col()),
            Self::Thumbnails => Look::new().flex().flex_wrap().gap_2().p_1(),
        }
    }

    fn indicator_look(self) -> Look {
        let ink = theme().foreground;
        match self {
            Self::List => {
                let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08));
                Look::new()
                    .rounded(theme().radius_lg)
                    .bg(theme().card)
                    .ring(theme().hairline, ink.opacity(0.1))
                    .shadow_css(&[fall.blur_radius(px(2.0))])
                    .dark(move |look| {
                        look.bg(ink.opacity(0.06))
                            .ring(theme().hairline, ink.opacity(0.15))
                    })
            }
            Self::Thumbnails => Look::new()
                .rounded(theme().radius_lg)
                .outline(px(2.0), theme().primary)
                .outline_offset(px(2.0)),
        }
    }

    fn tab_look(self) -> Look {
        match self {
            Self::List => Look::new()
                .flex()
                .flex_col()
                .gap_0p5()
                .rounded(theme().radius_lg)
                .px_3()
                .py_2p5()
                .text_color(theme().muted_foreground)
                .transition(Moves::COLORS, 150, Curve::Default)
                .hover(|look| look.text_color(theme().foreground))
                .when_data("active", |look| look.text_color(theme().foreground)),
            Self::Thumbnails => Look::new()
                .size(px(56.0))
                .overflow_hidden()
                .rounded(theme().radius_lg)
                .opacity(0.6)
                .transition(Moves::OPACITY, 150, Curve::Default)
                .hover(|look| look.opacity(1.0))
                .when_data("active", |look| look.opacity(1.0)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTabsTransition {
    #[default]
    Fade,
    Clip,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ImageTabsContext {
    pub value: ReadSignal<String>,
    pub previous_value: ReadSignal<Option<String>>,
    pub orientation: Orientation,
}

#[derive(Clone, PartialEq)]
struct PartEntry {
    value: String,
    id: String,
}

type TabBoxes = HashMap<String, Bounds<Pixels>>;

#[derive(Clone, Copy)]
struct ImageTabsParts {
    tabs: CopyValue<Vec<PartEntry>>,
    panels: CopyValue<Vec<PartEntry>>,
    boxes: CopyValue<TabBoxes>,
}

#[derive(Clone, Copy)]
struct Shown {
    value: Signal<String>,
    previous: Signal<Option<String>>,
}

impl Shown {
    fn show(self, next: String) {
        let last = self.value.peek().clone();
        let is_same = last == next;
        if is_same {
            return;
        }
        self.previous.set(Some(last));
        self.value.set(next);
    }
}

#[derive(Clone)]
struct ChooseTab(Callback<String>);

#[derive(Clone, Copy)]
struct ListSettings {
    variant: ImageTabsListVariant,
    activate_on_focus: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelState {
    Active,
    Previous,
    Idle,
}

pub fn use_image_tabs(window: &mut Window, cx: &mut App) -> ImageTabsContext {
    use_context::<ImageTabsContext>(window, cx)
}

fn index_in(entries: &[PartEntry], value: &str) -> Option<usize> {
    entries.iter().position(|entry| entry.value == value)
}

fn id_in(entries: &[PartEntry], value: &str) -> Option<String> {
    let entry = entries.iter().find(|entry| entry.value == value)?;
    Some(entry.id.clone())
}

fn use_listed(
    window: &mut Window,
    cx: &mut App,
    entries: CopyValue<Vec<PartEntry>>,
    value: &str,
) -> String {
    let id = use_id(window, cx);
    let entry = PartEntry {
        value: value.to_string(),
        id: id.clone(),
    };
    let listed = entry.clone();
    use_hook(window, cx, || entries.write().push(listed));
    use_drop(window, cx, move || {
        if let Ok(mut entries) = entries.try_write() {
            entries.retain(|listed| *listed != entry);
        }
    });
    id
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

fn axis_of(orientation: Orientation) -> Axis {
    match orientation {
        Orientation::Horizontal => Axis::Horizontal,
        Orientation::Vertical => Axis::Vertical,
    }
}

pub struct ImageTabs {
    key: Key,
    look: Look,
    default_value: SharedString,
    value: Option<SharedString>,
    on_value_change: Option<EventHandler<String>>,
    orientation: Orientation,
    children: Vec<AnyElement>,
}

component!(ImageTabs);
ndekoui_gpui::default_new!(ImageTabs);

impl ImageTabs {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            default_value: SharedString::default(),
            value: None,
            on_value_change: None,
            orientation: Orientation::Vertical,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn default_value(mut self, default_value: impl Into<SharedString>) -> Self {
        self.default_value = default_value.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn on_value_change(mut self, handler: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(handler));
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl ParentElement for ImageTabs {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_held_by_caller = self.value.is_some();
        let first = self.value.clone().unwrap_or(self.default_value);
        let shown = Shown {
            value: use_signal(window, cx, || first.to_string()),
            previous: use_signal(window, cx, || None),
        };
        if let Some(held) = self.value {
            shown.show(held.to_string());
        }
        let context = ImageTabsContext {
            value: shown.value,
            previous_value: shown.previous,
            orientation: self.orientation,
        };
        let parts = ImageTabsParts {
            tabs: use_hook(window, cx, || CopyValue::new(Vec::new())),
            panels: use_hook(window, cx, || CopyValue::new(Vec::new())),
            boxes: use_hook(window, cx, || CopyValue::new(TabBoxes::new())),
        };
        let on_value_change = self.on_value_change;
        let choose = Callback::new(move |next: String| {
            if !is_held_by_caller {
                shown.show(next.clone());
            }
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next);
            }
        });
        let look = Look::new().grid().gap_4();
        let root = div().look(cn([look, self.look])).children(self.children);
        let root = provide(ChooseTab(choose), root);
        let root = provide(parts, root);
        provide(context, root)
    }
}

pub struct ImageTabsList {
    key: Key,
    look: Look,
    variant: ImageTabsListVariant,
    activate_on_focus: bool,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(ImageTabsList);
ndekoui_gpui::default_new!(ImageTabsList);

impl ImageTabsList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            variant: ImageTabsListVariant::default(),
            activate_on_focus: true,
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn variant(mut self, variant: ImageTabsListVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn activate_on_focus(mut self, activate_on_focus: bool) -> Self {
        self.activate_on_focus = activate_on_focus;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for ImageTabsList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_image_tabs(window, cx);
        let parts = use_context::<ImageTabsParts>(window, cx);
        let list = use_box(window, cx);
        let active = context.value.get();
        let tab_box = parts.boxes.with(|boxes| boxes.get(&active).copied());
        let mut place = None;
        if let (Some(list), Some(tab)) = (list.get(), tab_box) {
            let origin = tab.origin - list.origin;
            place = Some(Bounds::new(origin, tab.size));
        }
        let indicator = place.map(|place| Indicator {
            key: Key::here(),
            place,
            look: self.variant.indicator_look(),
        });
        let is_under_tabs = self.variant == ImageTabsListVariant::List;
        let mut under = None;
        let mut over = None;
        if is_under_tabs {
            under = indicator;
        } else {
            over = indicator;
        }
        let is_vertical = context.orientation == Orientation::Vertical;
        let settings = ListSettings {
            variant: self.variant,
            activate_on_focus: self.activate_on_focus,
        };
        let look = Look::new().relative();
        let content = div()
            .look(cn([look, self.variant.list_look(), self.look]))
            .data("orientation=vertical", is_vertical)
            .child(list.probe())
            .children(under)
            .children(self.children)
            .children(over);
        let tabs = gpui_base::Tabs::new("tabs")
            .axis(axis_of(context.orientation))
            .when_some(self.aria_label, |tabs, label| tabs.aria_label(label))
            .child(content);
        provide(settings, tabs)
    }
}

/// The mark of the chosen tab, which travels to the next one.
struct Indicator {
    key: Key,
    place: Bounds<Pixels>,
    look: Look,
}

component!(Indicator);

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let origin = self.place.origin;
        let size = self.place.size;
        let left = use_moving_value(window, cx, f64::from(origin.x), &INDICATOR_TRAVEL, 0.0);
        let top = use_moving_value(window, cx, f64::from(origin.y), &INDICATOR_TRAVEL, 0.0);
        let width = use_moving_value(window, cx, f64::from(size.width), &INDICATOR_TRAVEL, 0.0);
        let height = use_moving_value(window, cx, f64::from(size.height), &INDICATOR_TRAVEL, 0.0);
        let place = Look::new()
            .absolute()
            .left(px(left as f32))
            .top(px(top as f32))
            .w(px(width as f32))
            .h(px(height as f32));
        div().look(cn([place, self.look]))
    }
}

pub struct TabLink {
    pub id: String,
    pub controls: Option<String>,
}

pub fn use_tab_link(window: &mut Window, cx: &mut App, value: &str) -> TabLink {
    let parts = use_context::<ImageTabsParts>(window, cx);
    let id = use_listed(window, cx, parts.tabs, value);
    let controls = parts.panels.with(|panels| id_in(panels, value));
    TabLink { id, controls }
}

pub struct ImageTabsTab {
    key: Key,
    value: SharedString,
    look: Look,
    aria_label: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
}

component!(ImageTabsTab);
ndekoui_gpui::default_new!(ImageTabsTab);

impl ImageTabsTab {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            look: Look::new(),
            aria_label: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for ImageTabsTab {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsTab {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_image_tabs(window, cx);
        let parts = use_context::<ImageTabsParts>(window, cx);
        let settings = use_context::<ListSettings>(window, cx);
        let ChooseTab(choose) = use_context::<ChooseTab>(window, cx);
        let TabLink { id, .. } = use_tab_link(window, cx, &self.value);
        let value = self.value.to_string();
        let is_active = *context.value.read() == value;
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let is_focused = focus.contains_focused(window, cx);
        let focused_value = value.clone();
        let choose_focused = choose.clone();
        use_reactive_effect(window, cx, is_focused, move |is_focused| {
            let is_shown = *context.value.peek() == focused_value;
            let is_chosen_now = settings.activate_on_focus && is_focused && !is_shown;
            if is_chosen_now {
                choose_focused.call(focused_value.clone());
            }
        });
        let boxed_value = value.clone();
        let probe = gpui::canvas(
            move |bounds, window, _| {
                let last = parts.boxes.write().insert(boxed_value.clone(), bounds);
                let has_changed = last != Some(bounds);
                if has_changed {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        );
        let look = Look::new().relative().w_full().text_left().select_none();
        let content = div()
            .look(cn([look, settings.variant.tab_look(), self.look]))
            .data("active", is_active)
            .children(self.children);
        let focus_ring = BoxShadow::new(px(0.0), px(0.0), theme().ring.opacity(0.25));
        let focus_ring = focus_ring.spread_radius(px(3.0));
        let tab = gpui_base::Tab::new(SharedString::from(id))
            .selected(is_active)
            .disabled(self.disabled)
            .when_some(self.aria_label, |tab, label| tab.accessibility_label(label))
            .when(!self.disabled, |tab| tab.cursor_pointer())
            .line_height(relative(1.5))
            .rounded(theme().radius_lg)
            .focus_visible(move |style| style.shadow(vec![focus_ring]))
            .on_click(move |_, _, _| choose.call(value.clone()))
            .child(content);
        div()
            .relative()
            .track_focus(&focus)
            .child(tab)
            .child(probe.absolute().inset_0())
    }
}

pub struct ImageTabsTitle {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ImageTabsTitle);
ndekoui_gpui::default_new!(ImageTabsTitle);

impl ImageTabsTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ImageTabsTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .balance();
        div().look(cn([look, self.look])).children(self.children)
    }
}

pub struct ImageTabsDescription {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ImageTabsDescription);
ndekoui_gpui::default_new!(ImageTabsDescription);

impl ImageTabsDescription {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ImageTabsDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsDescription {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_size(px(13.0))
            .line_height(relative(1.625))
            .text_color(theme().muted_foreground);
        div().look(cn([look, self.look])).children(self.children)
    }
}

pub struct ImageTabsFrame {
    key: Key,
    look: Look,
    transition: ImageTabsTransition,
    children: Vec<AnyElement>,
}

component!(ImageTabsFrame);
ndekoui_gpui::default_new!(ImageTabsFrame);

impl ImageTabsFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            transition: ImageTabsTransition::default(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: ImageTabsTransition) -> Self {
        self.transition = transition;
        self
    }
}

impl ParentElement for ImageTabsFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut transition = self.transition;
        if prefers_reduced_motion(cx) {
            transition = ImageTabsTransition::Fade;
        }
        let mut own_look = self.look;
        let has_height = own_look.style().size.height.is_some();
        let mut look = Look::new()
            .relative()
            .overflow_hidden()
            .rounded(theme().radius_xl)
            .bg(theme().foreground.opacity(0.04));
        if !has_height {
            look = look.aspect_ratio(3.0 / 2.0);
        }
        let frame = div().look(cn([look, own_look])).children(self.children);
        provide(transition, frame)
    }
}

/// The part of the panel in view, held against one of its sides.
fn clip_of(share: f32, orientation: Orientation, is_from_end: bool) -> Look {
    let hidden = 1.0 - share;
    let look = Look::new();
    match (orientation, is_from_end) {
        (Orientation::Horizontal, true) => look.clip(0.0, 0.0, 0.0, hidden),
        (Orientation::Horizontal, false) => look.clip(0.0, hidden, 0.0, 0.0),
        (Orientation::Vertical, true) => look.clip(hidden, 0.0, 0.0, 0.0),
        (Orientation::Vertical, false) => look.clip(0.0, 0.0, hidden, 0.0),
    }
}

pub struct ImageTabsPanel {
    key: Key,
    value: SharedString,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ImageTabsPanel);
ndekoui_gpui::default_new!(ImageTabsPanel);

impl ImageTabsPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ImageTabsPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageTabsPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_image_tabs(window, cx);
        let parts = use_context::<ImageTabsParts>(window, cx);
        let transition = use_context::<ImageTabsTransition>(window, cx);
        use_listed(window, cx, parts.panels, &self.value);
        let active = context.value.get();
        let previous = context.previous_value.get();
        let state = panel_state_of(&self.value, &active, previous.as_deref());
        let index = parts.panels.with(|panels| index_in(panels, &self.value));
        let active_index = parts.panels.with(|panels| index_in(panels, &active));
        let previous = previous.unwrap_or_default();
        let previous_index = parts.panels.with(|panels| index_in(panels, &previous));
        let is_open = state == PanelState::Active;
        let is_fade = transition == ImageTabsTransition::Fade;
        let mut course = CLIP_IN;
        if is_fade {
            course = FADE_IN;
        }
        let target = f64::from(u8::from(is_open));
        let presence = use_moving_value(window, cx, target, &course, 0.0) as f32;

        // GPUI paints the panels in their order. When the one that leaves stands over the one that
        // comes, it uncovers it: the picture is the same at every moment.
        let is_covered = active_index < previous_index;
        let mut share = presence;
        let mut is_from_end = index > previous_index;
        if state == PanelState::Previous {
            is_from_end = active_index < index;
            if !is_covered {
                share = 1.0;
            }
        }
        if is_open {
            is_from_end = is_from_end || previous_index.is_none();
            if is_covered {
                share = 1.0;
            }
        }
        let is_idle = state == PanelState::Idle;
        let mut shown_look = clip_of(share, context.orientation, is_from_end);
        if is_fade {
            shown_look = Look::new().opacity(share);
        }
        let place = Look::new().absolute().inset_0();
        let focus = theme().ring;
        let panel_look = Look::new()
            .size_full()
            .focus_visible(move |look| look.outline(px(2.0), focus).outline_offset(px(-2.0)));
        let panel = div()
            .id("panel")
            .role(Role::TabPanel)
            .when(is_open, |panel| panel.tab_index(0))
            .look(cn([panel_look, self.look]))
            .data("hidden", !is_open)
            .children(self.children);
        div()
            .when(is_idle, |hidden| hidden.invisible())
            .look(cn([place, shown_look]))
            .child(panel)
    }
}

pub struct ImageTabsImage {
    key: Key,
    value: SharedString,
    src: SharedString,
    alt: SharedString,
    look: Look,
}

component!(ImageTabsImage);
ndekoui_gpui::default_new!(ImageTabsImage);

impl ImageTabsImage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            src: SharedString::default(),
            alt: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = src.into();
        self
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ImageTabsImage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let picture = img(self.src).size_full().object_fit(ObjectFit::Cover);
        let look = Look::new().size_full();
        let image = div()
            .id("image")
            .role(Role::Image)
            .aria_label(self.alt)
            .look(cn([look, self.look]))
            .child(picture);
        ImageTabsPanel::new().value(self.value).child(image)
    }
}
