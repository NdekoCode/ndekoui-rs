use gpui::{ClickEvent, Role};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_gpui::prelude::*;

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisclosureVariants {
    pub expanded: Target,
    pub collapsed: Target,
}

impl Default for DisclosureVariants {
    fn default() -> Self {
        Self {
            expanded: Target::NONE,
            collapsed: Target::NONE,
        }
    }
}

#[derive(Clone)]
struct DisclosureContext {
    is_open: Signal<bool>,
    on_open_change: Option<EventHandler<bool>>,
    motion: PresenceMotion,
}

impl DisclosureContext {
    fn toggle(&self) {
        let next = !*self.is_open.peek();
        self.is_open.set(next);
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change.call(next);
        }
    }
}

fn content_look(look: Target, height: Length, opacity: f64) -> Target {
    Target {
        height: look.height.or(Some(height)),
        opacity: look.opacity.or(Some(opacity)),
        ..look
    }
}

fn content_motion(
    variants: DisclosureVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let expanded = content_look(variants.expanded, Length::Auto, 1.0);
    let collapsed = content_look(variants.collapsed, Length::Px(0.0), 0.0);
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

pub struct Disclosure {
    key: Key,
    open: bool,
    on_open_change: Option<EventHandler<bool>>,
    look: Look,
    variants: DisclosureVariants,
    transition: Transition,
    children: Vec<AnyElement>,
}

component!(Disclosure);
ndekoui_gpui::default_new!(Disclosure);

impl Disclosure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            open: false,
            on_open_change: None,
            look: Look::new(),
            variants: DisclosureVariants::default(),
            transition: DEFAULT_TRANSITION,
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_open_change(mut self, handler: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(handler));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn variants(mut self, variants: DisclosureVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }
}

impl ParentElement for Disclosure {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let is_open = use_signal(window, cx, || open);
        let last_asked = use_hook(window, cx, || CopyValue::new(open));
        let is_newly_asked = last_asked.get() != open;
        if is_newly_asked {
            last_asked.set(open);
            is_open.set(open);
        }
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let context = DisclosureContext {
            is_open,
            on_open_change: self.on_open_change,
            motion: content_motion(self.variants, self.transition, should_reduce_motion),
        };
        provide(context, div().look(self.look).children(self.children))
    }
}

pub struct DisclosureTrigger {
    key: Key,
    look: Look,
    on_click: Option<EventHandler<ClickEvent>>,
    children: Vec<AnyElement>,
}

component!(DisclosureTrigger);
ndekoui_gpui::default_new!(DisclosureTrigger);

impl DisclosureTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Takes the place of the opening for a press of the mouse. The keys still open.
    pub fn on_click(mut self, handler: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(handler));
        self
    }
}

impl ParentElement for DisclosureTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DisclosureTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<DisclosureContext>(window, cx);
        let is_open = context.is_open.get();
        let on_click = self.on_click;
        let press = move |event: &ClickEvent, _: &mut Window, _: &mut App| {
            let is_from_keyboard = matches!(event, ClickEvent::Keyboard(_));
            let own_action = on_click.as_ref().filter(|_| !is_from_keyboard);
            if let Some(on_click) = own_action {
                on_click.call(event.clone());
                return;
            }
            context.toggle();
        };
        div()
            .id("trigger")
            .role(Role::Button)
            .aria_expanded(is_open)
            .tab_index(0)
            .cursor_pointer()
            .on_click(press)
            .look(self.look)
            .data("aria-expanded", is_open)
            .children(self.children)
    }
}

pub struct DisclosureContent {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DisclosureContent);
ndekoui_gpui::default_new!(DisclosureContent);

impl DisclosureContent {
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

impl ParentElement for DisclosureContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DisclosureContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<DisclosureContext>(window, cx);
        let is_open = context.is_open.get();
        let presence = use_presence(window, cx, is_open, context.motion);
        let look = Look::new().overflow_hidden();
        let root = div().look(cn([look, self.look]));
        if !presence.is_mounted() {
            return root;
        }
        let content = div()
            .look(presence.look())
            .children(self.children)
            .carried(presence);
        root.child(content)
    }
}
