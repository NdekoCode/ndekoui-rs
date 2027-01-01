#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::Role;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::prelude::*;

const TIMELINE_GROUP: &str = "timeline";

const ITEM_GROUP: &str = "timeline-item";

const COMPLETED: &str = "completed";

const HEADING_LEVEL: usize = 3;

fn root_look(is_across: bool) -> Look {
    let look = Look::new().group(TIMELINE_GROUP).flex();
    if is_across {
        return look.w_full().flex_row();
    }
    look.flex_col()
}

fn item_look(is_across: bool, is_last: bool) -> Look {
    let look = Look::new()
        .group(ITEM_GROUP)
        .relative()
        .flex()
        .flex_1()
        .flex_col()
        .gap(px(2.0));
    let look = match is_across {
        true => look.mt_8(),
        false => look.ml_8(),
    };
    if is_last {
        return look;
    }
    match is_across {
        true => look.pr_8(),
        false => look.pb_12(),
    }
}

fn indicator_look(is_across: bool, is_completed: bool) -> Look {
    let look = Look::new()
        .absolute()
        .size_4()
        .rounded_full()
        .border_2()
        .border_color(theme().foreground.opacity(0.15))
        .bg(theme().card)
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong);
    let look = match is_across {
        true => look.top(px(-24.0)).left_0().translate_y(relative(-0.5)),
        false => look.top_0().left(px(-24.0)).translate_x(relative(-0.5)),
    };
    if is_completed {
        return look.border_color(theme().primary).transition_duration(300);
    }
    look
}

fn empty_dot_look(is_completed: bool) -> Look {
    let look = Look::new();
    if is_completed {
        return look.bg(theme().primary).scale(1.0);
    }
    look.scale(0.75)
}

fn separator_look(is_across: bool) -> Look {
    let look = Look::new()
        .absolute()
        .self_start()
        .rounded_full()
        .bg(theme().foreground.opacity(0.1))
        .transition(Moves::COLORS, 300, Curve::Default);
    match is_across {
        true => look
            .top(px(-24.0))
            .h(px(2.0))
            .w_calc(1.0, px(-20.0))
            .translate_x(px(18.0))
            .translate_y(relative(-0.5)),
        false => look
            .left(px(-24.0))
            .h_calc(1.0, px(-20.0))
            .w(px(2.0))
            .translate_x(relative(-0.5))
            .translate_y(px(18.0)),
    }
}

/// Over the look of the item: a state wins over a plain background.
fn reached_look(leads_to_completed: bool) -> Look {
    let look = Look::new();
    if leads_to_completed {
        return look.bg(theme().primary);
    }
    look
}

fn is_completed_at(step: u32, active_step: u32) -> bool {
    step <= active_step
}

#[derive(Clone)]
pub struct TimelineContext {
    pub active_step: u32,
    pub set_active_step: Callback<u32>,
    orientation: Orientation,
}

pub fn use_timeline(window: &mut Window, cx: &mut App) -> TimelineContext {
    let context = try_use_context::<TimelineContext>(window, cx);
    context.expect("use_timeline must be used within a Timeline")
}

fn is_across(window: &mut Window, cx: &mut App) -> bool {
    use_timeline(window, cx).orientation == Orientation::Horizontal
}

/// Whether the item is the last child of its timeline.
#[derive(Clone, Copy)]
struct IsLastItem(bool);

#[derive(Clone, Copy, Default)]
struct ItemState {
    is_last: bool,
    is_completed: bool,
    leads_to_completed: bool,
}

fn use_item_state(window: &mut Window, cx: &mut App) -> ItemState {
    try_use_context::<ItemState>(window, cx).unwrap_or_default()
}

pub struct Timeline {
    key: Key,
    default_value: u32,
    value: Option<u32>,
    on_value_change: Option<Callback<u32>>,
    orientation: Orientation,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(Timeline);
ndekoui_gpui::default_new!(Timeline);
ndekoui_gpui::attributes!(Timeline);

impl Timeline {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            default_value: 1,
            value: None,
            on_value_change: None,
            orientation: Orientation::Vertical,
            look: Look::new(),
            attributes: Attributes::new("timeline"),
            children: Vec::new(),
        }
    }

    pub fn default_value(mut self, default_value: u32) -> Self {
        self.default_value = default_value;
        self
    }

    pub fn value(mut self, value: impl Into<Option<u32>>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(u32) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Timeline {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let internal_step = use_signal(window, cx, || default_value);
        let is_controlled = self.value.is_some();
        let on_value_change = self.on_value_change;
        let set_active_step = Callback::new(move |step: u32| {
            if !is_controlled {
                internal_step.set(step);
            }
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(step);
            }
        });
        let orientation = self.orientation;
        let context = TimelineContext {
            active_step: self.value.unwrap_or(internal_step.get()),
            set_active_step,
            orientation,
        };
        let is_across = orientation == Orientation::Horizontal;
        let last = self.children.len().saturating_sub(1);
        let listed = self.children.into_iter().enumerate();
        let items = listed.map(|(index, item)| provide(IsLastItem(index == last), item));
        let timeline = self
            .attributes
            .draw(cn([root_look(is_across), self.look]))
            .data("orientation=horizontal", is_across)
            .data("orientation=vertical", !is_across)
            .children(items);
        provide(context, timeline)
    }
}

pub struct TimelineContent {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineContent);
ndekoui_gpui::default_new!(TimelineContent);
ndekoui_gpui::attributes!(TimelineContent);

impl TimelineContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-content"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_size(px(13.0))
            .text_color(theme().muted_foreground);
        self.attributes
            .draw(cn([look, self.look]))
            .children(self.children)
    }
}

pub struct TimelineDate {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineDate);
ndekoui_gpui::default_new!(TimelineDate);
ndekoui_gpui::attributes!(TimelineDate);

impl TimelineDate {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-date"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineDate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl TimelineDate {
    /// The date for machines, which only a web page keeps.
    pub fn datetime(self, _datetime: impl Into<SharedString>) -> Self {
        self
    }
}

impl RenderOnce for TimelineDate {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut look = Look::new()
            .block()
            .mb_1()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme().muted_foreground)
            .tabular();
        if !is_across(window, cx) {
            look = look.max_sm(|look| look.h_4());
        }
        self.attributes
            .draw(cn([look, self.look]))
            .children(self.children)
    }
}

pub struct TimelineHeader {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineHeader);
ndekoui_gpui::default_new!(TimelineHeader);
ndekoui_gpui::attributes!(TimelineHeader);

impl TimelineHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-header"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.draw(self.look).children(self.children)
    }
}

pub struct TimelineIndicator {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineIndicator);
ndekoui_gpui::default_new!(TimelineIndicator);
ndekoui_gpui::attributes!(TimelineIndicator);

impl TimelineIndicator {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-indicator"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineIndicator {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_item_state(window, cx);
        let is_across = is_across(window, cx);
        let is_empty_dot = self.children.is_empty();
        let mut look = indicator_look(is_across, item.is_completed);
        if is_empty_dot {
            look = cn([look, empty_dot_look(item.is_completed)]);
        }
        self.attributes
            .draw(cn([look, self.look]))
            .children(self.children)
    }
}

pub struct TimelineItem {
    key: Key,
    step: u32,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineItem);
ndekoui_gpui::default_new!(TimelineItem);
ndekoui_gpui::attributes!(TimelineItem);

impl TimelineItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step: 1,
            look: Look::new(),
            attributes: Attributes::new("timeline-item"),
            children: Vec::new(),
        }
    }

    pub fn step(mut self, step: u32) -> Self {
        self.step = step;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeline = use_timeline(window, cx);
        let is_across = timeline.orientation == Orientation::Horizontal;
        let place = try_use_context::<IsLastItem>(window, cx);
        let is_last = place.is_some_and(|place| place.0);
        let is_completed = is_completed_at(self.step, timeline.active_step);
        let leads_to_completed = is_completed_at(self.step + 1, timeline.active_step);
        let state = ItemState {
            is_last,
            is_completed,
            leads_to_completed,
        };
        let item = self
            .attributes
            .draw(cn([item_look(is_across, is_last), self.look]))
            .data(COMPLETED, is_completed)
            .data("last", is_last)
            .children(self.children);
        provide(state, item)
    }
}

pub struct TimelineSeparator {
    key: Key,
    look: Look,
    attributes: Attributes,
}

component!(TimelineSeparator);
ndekoui_gpui::default_new!(TimelineSeparator);
ndekoui_gpui::attributes!(TimelineSeparator);

impl TimelineSeparator {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-separator"),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TimelineSeparator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_item_state(window, cx);
        if item.is_last {
            return div().into_any_element();
        }
        let look = separator_look(is_across(window, cx));
        let reached = reached_look(item.leads_to_completed);
        self.attributes
            .draw(cn([look, self.look, reached]))
            .into_any_element()
    }
}

pub struct TimelineTitle {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TimelineTitle);
ndekoui_gpui::default_new!(TimelineTitle);
ndekoui_gpui::attributes!(TimelineTitle);

impl TimelineTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("timeline-title"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme().foreground);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Heading);
        attributes
            .draw(cn([look, self.look]))
            .aria_level(HEADING_LEVEL)
            .children(self.children)
    }
}
