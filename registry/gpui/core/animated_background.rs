#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::ClickEvent;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;

const DEFAULT_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const ITEM_ID: &str = "item";

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedBackgroundItemAs {
    #[default]
    Div,
    Button,
}

#[derive(Clone)]
struct BackgroundContext {
    active: Signal<Option<SharedString>>,
    on_value_change: Option<EventHandler<Option<SharedString>>>,
    look: Look,
    transition: Option<Transition>,
    enable_hover: bool,
    has_default: bool,
    travel: TravelGroup,
    generation: CopyValue<u64>,
    is_drawn: CopyValue<bool>,
    enters_opaque: Signal<bool>,
}

impl BackgroundContext {
    fn choose(&self, id: Option<SharedString>) {
        let is_drawn = *self.is_drawn.peek();
        self.enters_opaque.set(is_drawn || self.has_default);
        self.active.set(id.clone());
        if let Some(on_value_change) = &self.on_value_change {
            on_value_change.call(id);
        }
    }

    fn note_left(&self) {
        let has_next = self.active.peek().is_some();
        if has_next {
            return;
        }
        self.is_drawn.set(false);
        let next = *self.generation.peek() + 1;
        self.generation.set(next);
    }
}

fn initial_look_of(enters_opaque: bool) -> Target {
    if enters_opaque {
        return OPAQUE;
    }
    FADED
}

fn fade_of(transition: Option<Transition>, enters_opaque: bool) -> PresenceMotion {
    let fade = transition.unwrap_or(DEFAULT_FADE);
    PresenceMotion {
        initial: initial_look_of(enters_opaque),
        animate: OPAQUE,
        exit: FADED,
        transition: fade,
        delay: 0.0,
        exit_transition: fade,
        exit_delay: 0.0,
    }
}

/// `look` is the look of the background that travels. The items stand in a row; for another layout, hand one
/// child that holds them.
pub struct AnimatedBackground {
    key: Key,
    default_value: Option<SharedString>,
    on_value_change: Option<EventHandler<Option<SharedString>>>,
    look: Look,
    transition: Option<Transition>,
    enable_hover: bool,
    children: Vec<AnyElement>,
}

component!(AnimatedBackground);
ndekoui_gpui::default_new!(AnimatedBackground);

impl AnimatedBackground {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            default_value: None,
            on_value_change: None,
            look: Look::new(),
            transition: None,
            enable_hover: false,
            children: Vec::new(),
        }
    }

    pub fn default_value(mut self, default_value: impl Into<SharedString>) -> Self {
        self.default_value = Some(default_value.into());
        self
    }

    pub fn on_value_change(mut self, handler: impl Fn(Option<SharedString>) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(handler));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn enable_hover(mut self, enable_hover: bool) -> Self {
        self.enable_hover = enable_hover;
        self
    }
}

impl ParentElement for AnimatedBackground {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AnimatedBackground {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let has_default = default_value.is_some();
        let first_active = default_value.clone();
        let active = use_signal(window, cx, || first_active);
        let first_default = default_value.clone();
        let last_default = use_hook(window, cx, || CopyValue::new(first_default));
        let has_new_default = *last_default.peek() != default_value;
        if has_new_default {
            last_default.set(default_value.clone());
        }
        if has_new_default && has_default {
            active.set(default_value);
        }
        let context = BackgroundContext {
            active,
            on_value_change: self.on_value_change,
            look: self.look,
            transition: self.transition,
            enable_hover: self.enable_hover,
            has_default,
            travel: use_travel_group(window, cx),
            generation: use_hook(window, cx, || CopyValue::new(0_u64)),
            is_drawn: use_hook(window, cx, || CopyValue::new(false)),
            enters_opaque: use_signal(window, cx, || has_default),
        };
        let row = div().flex().children(self.children);
        provide(context, row)
    }
}

struct Background {
    key: Key,
    look: Look,
}

component!(Background);

impl RenderOnce for Background {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<BackgroundContext>(window, cx);
        let drawn = context.clone();
        let group = use_hook(window, cx, || {
            drawn.is_drawn.set(true);
            let generation = *drawn.generation.peek();
            drawn.travel.part(&generation.to_string())
        });
        let left = context.clone();
        use_drop(window, cx, move || left.note_left());
        let transition = context.transition.unwrap_or(DEFAULT_TRAVEL);
        let travel = use_travel(window, cx, group, transition);
        let place = Look::new().absolute().inset_0();
        div()
            .look(cn([place, context.look, self.look, travel.look()]))
            .carried(travel)
    }
}

pub struct AnimatedBackgroundItem {
    key: Key,
    id: SharedString,
    r#as: AnimatedBackgroundItemAs,
    aria_label: Option<SharedString>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(AnimatedBackgroundItem);
ndekoui_gpui::default_new!(AnimatedBackgroundItem);

impl AnimatedBackgroundItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: SharedString::default(),
            r#as: AnimatedBackgroundItemAs::default(),
            aria_label: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    pub fn r#as(mut self, element: AnimatedBackgroundItemAs) -> Self {
        self.r#as = element;
        self
    }

    #[allow(dead_code, reason = "an app names only the items without a text")]
    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for AnimatedBackgroundItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AnimatedBackgroundItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<BackgroundContext>(window, cx);
        let id = self.id;
        let active = context.active.get();
        let is_active = active.as_ref() == Some(&id);
        let enable_hover = context.enable_hover;
        let enters_opaque = context.enters_opaque.get();
        let fade = fade_of(context.transition, enters_opaque);
        let presence = use_presence(window, cx, is_active, fade);
        let is_taken = active.is_some() && !is_active;
        let is_drawn = presence.is_mounted() && !is_taken;
        let background = is_drawn.then(|| Background {
            key: Key::here(),
            look: presence.look(),
        });
        let clicked = context.clone();
        let clicked_id = id.clone();
        let click = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
            if !enable_hover {
                clicked.choose(Some(clicked_id.clone()));
            }
        };
        let hover = move |is_hovered: &bool, _: &mut Window, _: &mut App| {
            if !enable_hover {
                return;
            }
            let chosen = is_hovered.then(|| id.clone());
            context.choose(chosen);
        };
        let look = Look::new().relative().flex().w_fit();
        let body = div()
            .id(ITEM_ID)
            .look(cn([look, self.look]))
            .data("checked=true", is_active)
            .on_hover(hover)
            .children(background)
            .child(div().relative().children(self.children))
            .child(presence.probe());
        match self.r#as {
            AnimatedBackgroundItemAs::Div => body
                .when_some(self.aria_label, |item, label| item.aria_label(label))
                .on_click(click)
                .into_any_element(),
            AnimatedBackgroundItemAs::Button => gpui_base::Button::new("button")
                .when_some(self.aria_label, |item, label| item.aria_label(label))
                .on_click(click)
                .child(body)
                .into_any_element(),
        }
    }
}
