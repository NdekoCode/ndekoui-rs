use gpui::Role;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_gpui::prelude::*;

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// An unnamed `group` of the web.
const TRIGGER_GROUP: &str = "group";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccordionVariants {
    pub expanded: Target,
    pub collapsed: Target,
}

impl Default for AccordionVariants {
    fn default() -> Self {
        Self {
            expanded: Target::NONE,
            collapsed: Target::NONE,
        }
    }
}

#[derive(Clone)]
struct AccordionContext {
    expanded: Option<String>,
    own_expanded: Signal<Option<String>>,
    is_controlled: bool,
    on_value_change: Option<EventHandler<Option<String>>>,
    motion: PresenceMotion,
}

impl AccordionContext {
    fn is_expanded(&self, value: &str) -> bool {
        self.expanded.as_deref() == Some(value)
    }

    fn toggle(&self, value: &str) {
        let is_open = self.is_expanded(value);
        let next = (!is_open).then(|| value.to_string());
        if !self.is_controlled {
            self.own_expanded.set(next.clone());
        }
        if let Some(on_value_change) = &self.on_value_change {
            on_value_change.call(next);
        }
    }
}

#[derive(Clone)]
struct ItemValue(SharedString);

fn panel_look(look: Target, height: Length, opacity: f64) -> Target {
    Target {
        height: look.height.or(Some(height)),
        opacity: look.opacity.or(Some(opacity)),
        ..look
    }
}

fn panel_motion(
    variants: AccordionVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let expanded = panel_look(variants.expanded, Length::Auto, 1.0);
    let collapsed = panel_look(variants.collapsed, Length::Px(0.0), 0.0);
    let motion = PresenceMotion {
        initial: collapsed,
        animate: expanded,
        exit: collapsed,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

pub struct Accordion {
    key: Key,
    look: Look,
    transition: Transition,
    variants: AccordionVariants,
    expanded_value: Option<Option<String>>,
    on_value_change: Option<EventHandler<Option<String>>>,
    children: Vec<AnyElement>,
}

component!(Accordion);
ndekoui_gpui::default_new!(Accordion);

impl Accordion {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            transition: DEFAULT_TRANSITION,
            variants: AccordionVariants::default(),
            expanded_value: None,
            on_value_change: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }

    pub fn variants(mut self, variants: AccordionVariants) -> Self {
        self.variants = variants;
        self
    }

    /// The open item, or none. The caller then keeps it, from `on_value_change`.
    pub fn expanded_value(mut self, expanded_value: Option<String>) -> Self {
        self.expanded_value = Some(expanded_value);
        self
    }

    pub fn on_value_change(mut self, handler: impl Fn(Option<String>) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(handler));
        self
    }
}

impl ParentElement for Accordion {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_expanded = use_signal(window, cx, || None);
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let is_controlled = self.expanded_value.is_some();
        let own_value = own_expanded.get();
        let context = AccordionContext {
            expanded: self.expanded_value.unwrap_or(own_value),
            own_expanded,
            is_controlled,
            on_value_change: self.on_value_change,
            motion: panel_motion(self.variants, self.transition, should_reduce_motion),
        };
        let look = Look::new().relative();
        let root = div().look(cn([look, self.look])).children(self.children);
        provide(context, root)
    }
}

pub struct AccordionItem {
    key: Key,
    value: SharedString,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AccordionItem);
ndekoui_gpui::default_new!(AccordionItem);

impl AccordionItem {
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

impl ParentElement for AccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AccordionItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<AccordionContext>(window, cx);
        let is_expanded = context.is_expanded(&self.value);
        let look = Look::new().overflow_hidden();
        let item = div()
            .look(cn([look, self.look]))
            .data("expanded", is_expanded)
            .data("closed", !is_expanded)
            .children(self.children);
        provide(ItemValue(self.value), item)
    }
}

pub struct AccordionTrigger {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AccordionTrigger);
ndekoui_gpui::default_new!(AccordionTrigger);

impl AccordionTrigger {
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

impl ParentElement for AccordionTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AccordionTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<AccordionContext>(window, cx);
        let ItemValue(value) = use_context::<ItemValue>(window, cx);
        let is_expanded = context.is_expanded(&value);
        div()
            .id("trigger")
            .role(Role::Button)
            .aria_expanded(is_expanded)
            .tab_index(0)
            .cursor_pointer()
            .on_click(move |_, _, _| context.toggle(&value))
            .look(self.look)
            .group(TRIGGER_GROUP)
            .data("aria-expanded", is_expanded)
            .data("expanded", is_expanded)
            .data("closed", !is_expanded)
            .children(self.children)
    }
}

pub struct AccordionContent {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AccordionContent);
ndekoui_gpui::default_new!(AccordionContent);

impl AccordionContent {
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

impl ParentElement for AccordionContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AccordionContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<AccordionContext>(window, cx);
        let ItemValue(value) = use_context::<ItemValue>(window, cx);
        let is_expanded = context.is_expanded(&value);
        let presence = use_presence(window, cx, is_expanded, context.motion);
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        div()
            .look(cn([self.look, presence.look()]))
            .children(self.children)
            .carried(presence)
            .into_any_element()
    }
}
