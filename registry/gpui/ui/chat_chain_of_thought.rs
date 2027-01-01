#![allow(dead_code, reason = "a project uses only some of the parts")]

use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

const TRIGGER_GROUP: &str = "trigger";

const LINE_INSET: f32 = 7.5;

/// Whether the step is the last of its chain, which ends the line.
#[derive(Clone, Copy)]
struct IsLastStep(bool);

fn is_last_step(window: &mut Window, cx: &mut App) -> bool {
    let place = try_use_context::<IsLastStep>(window, cx);
    place.is_some_and(|place| place.0)
}

fn chevron_look() -> Look {
    Look::new()
        .size(px(14.0))
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .group_data(TRIGGER_GROUP, "panel-open", |look| look.rotate(180.0))
}

fn swapped_chevron_look() -> Look {
    let look = chevron_look().absolute().opacity(0.0);
    look.group_hover(TRIGGER_GROUP, |look| look.opacity(1.0))
}

fn trigger_look() -> Look {
    let ink = theme().foreground;
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .group(TRIGGER_GROUP)
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.text_color(ink))
        .focus_visible(move |look| look.ring(px(3.0), halo))
}

fn icon_slot_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
}

fn icon_look_of(is_swapping_icon: bool) -> Look {
    let look = Look::new()
        .flex()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .svg_look(|look| look.size_4());
    if is_swapping_icon {
        return look.group_hover(TRIGGER_GROUP, |look| look.opacity(0.0));
    }
    look
}

pub struct ChainOfThought {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ChainOfThought);
ndekoui_gpui::default_new!(ChainOfThought);

impl ChainOfThought {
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

impl ParentElement for ChainOfThought {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChainOfThought {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let last = self.children.len().saturating_sub(1);
        let listed = self.children.into_iter().enumerate();
        let steps = listed.map(|(index, step)| provide(IsLastStep(index == last), step));
        let look = Look::new().flex().flex_col();
        div().look(cn([look, self.look])).children(steps)
    }
}

pub struct ChainOfThoughtStep {
    key: Key,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<Callback<bool>>,
    disabled: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ChainOfThoughtStep);
ndekoui_gpui::default_new!(ChainOfThoughtStep);

impl ChainOfThoughtStep {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: impl Into<Option<bool>>) -> Self {
        self.open = open.into();
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ChainOfThoughtStep {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChainOfThoughtStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_last = is_last_step(window, cx);
        let line = div().ml(px(LINE_INSET)).h_4().w(px(1.0)).bg(theme().border);
        Collapsible::new()
            .default_open(self.default_open)
            .disabled(self.disabled)
            .look(self.look)
            .when_some(self.open, |step, open| step.open(open))
            .when_some(self.on_open_change, |step, on_open_change| {
                step.on_open_change(move |open| on_open_change.call(open))
            })
            .children(self.children)
            .when(!is_last, |step| step.child(line))
    }
}

pub struct ChainOfThoughtTrigger {
    key: Key,
    look: Look,
    left_icon: Option<AnyElement>,
    swap_icon_on_hover: bool,
    disabled: Option<bool>,
    children: Vec<AnyElement>,
}

component!(ChainOfThoughtTrigger);
ndekoui_gpui::default_new!(ChainOfThoughtTrigger);

impl ChainOfThoughtTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            left_icon: None,
            swap_icon_on_hover: true,
            disabled: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn left_icon(mut self, left_icon: impl IntoElement) -> Self {
        self.left_icon = Some(left_icon.into_any_element());
        self
    }

    pub fn swap_icon_on_hover(mut self, swap_icon_on_hover: bool) -> Self {
        self.swap_icon_on_hover = swap_icon_on_hover;
        self
    }

    pub fn disabled(mut self, disabled: impl Into<Option<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
}

impl ParentElement for ChainOfThoughtTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChainOfThoughtTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let has_left_icon = self.left_icon.is_some();
        let has_no_left_icon = !has_left_icon;
        let is_swapping_icon = has_left_icon && self.swap_icon_on_hover;
        let icon = self
            .left_icon
            .map(|icon| div().look(icon_look_of(is_swapping_icon)).child(icon));
        let swapped_chevron =
            is_swapping_icon.then(|| ChevronDownIcon::new().look(swapped_chevron_look()));
        let dot = has_no_left_icon.then(|| {
            div()
                .size(px(6.0))
                .rounded_full()
                .bg(theme().muted_foreground.opacity(0.6))
        });
        let chevron = has_no_left_icon.then(|| ChevronDownIcon::new().look(chevron_look()));
        let slot = div()
            .look(icon_slot_look())
            .children(icon)
            .children(swapped_chevron)
            .children(dot);
        let label = div().min_w_0().children(self.children);
        CollapsibleTrigger::new()
            .when_some(self.disabled, |trigger, disabled| {
                trigger.disabled(disabled)
            })
            .look(cn([trigger_look(), self.look]))
            .child(slot)
            .child(label)
            .children(chevron)
    }
}

pub struct ChainOfThoughtContent {
    key: Key,
    keep_mounted: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ChainOfThoughtContent);
ndekoui_gpui::default_new!(ChainOfThoughtContent);

impl ChainOfThoughtContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            keep_mounted: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ChainOfThoughtContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChainOfThoughtContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_last = is_last_step(window, cx);
        let line = div()
            .ml(px(LINE_INSET))
            .w(px(1.0))
            .flex_shrink_0()
            .when(!is_last, |line| line.bg(theme().border));
        let items = div()
            .mt_2()
            .flex()
            .min_w_0()
            .flex_1()
            .flex_col()
            .gap_2()
            .children(self.children);
        let content = div().flex().gap_3().child(line).child(items);
        CollapsibleContent::new()
            .keep_mounted(self.keep_mounted)
            .look(self.look)
            .child(content)
    }
}

pub struct ChainOfThoughtItem {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ChainOfThoughtItem);
ndekoui_gpui::default_new!(ChainOfThoughtItem);

impl ChainOfThoughtItem {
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

impl ParentElement for ChainOfThoughtItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChainOfThoughtItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_size(px(13.0))
            .line_height(relative(1.625))
            .text_color(theme().muted_foreground);
        div().look(cn([look, self.look])).children(self.children)
    }
}
