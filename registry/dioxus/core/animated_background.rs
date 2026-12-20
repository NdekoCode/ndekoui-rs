#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel,
    use_travel_group,
};

/// How motion moves a `layoutId` when no transition is given.
const DEFAULT_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

/// How motion fades when no transition is given.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const ITEM: &str = "relative inline-flex";

const BACKGROUND: &str = "absolute inset-0";

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// The element an item draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedBackgroundItemAs {
    #[default]
    Div,
    Button,
}

/// What the caller asks of the background.
#[derive(Clone, PartialEq)]
struct Settings {
    class: String,
    transition: Option<Transition>,
    enable_hover: bool,
}

/// What the group shares with its items.
#[derive(Clone, Copy)]
struct BackgroundContext {
    active: Signal<Option<String>>,
    on_value_change: CopyValue<Option<EventHandler<Option<String>>>>,
    settings: Signal<Settings>,
    /// The default the caller gave last.
    default_value: CopyValue<Option<String>>,
    travel: TravelGroup,
    /// Counts the times the background has faded away: the next one then
    /// shows in its place instead of travelling from the last one.
    generation: CopyValue<u64>,
    /// Whether the page draws the background, leaving or not.
    is_drawn: CopyValue<bool>,
    /// Whether the next background shows at full strength from the start.
    enters_opaque: Signal<bool>,
}

impl BackgroundContext {
    fn choose(self, id: Option<String>) {
        let is_drawn = *self.is_drawn.peek();
        let has_default = self.default_value.with_peek(Option::is_some);
        let mut enters_opaque = self.enters_opaque;
        enters_opaque.set(is_drawn || has_default);
        let mut active = self.active;
        active.set(id.clone());
        let on_value_change = *self.on_value_change.peek();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(id);
        }
    }

    /// Takes what the caller gives this render. A new default moves the
    /// background to its item.
    fn follow(self, settings: Settings, default_value: Option<String>) {
        let mut kept = self.settings;
        let has_new_settings = *kept.peek() != settings;
        if has_new_settings {
            kept.set(settings);
        }
        let mut last_default = self.default_value;
        let is_same = *last_default.peek() == default_value;
        if is_same {
            return;
        }
        last_default.set(default_value.clone());
        if default_value.is_some() {
            let mut active = self.active;
            active.set(default_value);
        }
    }

    /// Notes that the background left without another one taking over.
    fn note_left(self) {
        let has_next = self.active.with_peek(Option::is_some);
        if has_next {
            return;
        }
        let mut is_drawn = self.is_drawn;
        is_drawn.set(false);
        let mut generation = self.generation;
        let next = *generation.peek() + 1;
        generation.set(next);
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

/// One background shared by a group of items: it travels to the item the
/// user clicks, or points at with `enable_hover`. Each choice is an
/// `AnimatedBackgroundItem`. Under reduced motion the background changes
/// place at once and still fades.
#[component]
pub fn AnimatedBackground(
    /// The id of the item that holds the background first. A new value
    /// moves the background to its item.
    #[props(into)]
    default_value: Option<String>,
    /// Runs with the id of the item that takes the background, or `None`
    /// when the pointer leaves.
    on_value_change: Option<EventHandler<Option<String>>>,
    /// Classes for the background.
    #[props(into)]
    class: Option<String>,
    /// How the background travels and fades.
    transition: Option<Transition>,
    /// Moves the background under the pointer instead of on click.
    #[props(default)]
    enable_hover: bool,
    /// The `AnimatedBackgroundItem`s.
    children: Element,
) -> Element {
    let travel = use_travel_group();
    let settings = Settings {
        class: class.unwrap_or_default(),
        transition,
        enable_hover,
    };
    let context = use_context_provider(|| BackgroundContext {
        active: Signal::new(default_value.clone()),
        on_value_change: CopyValue::new(None),
        settings: Signal::new(settings.clone()),
        default_value: CopyValue::new(default_value.clone()),
        travel,
        generation: CopyValue::new(0),
        is_drawn: CopyValue::new(false),
        enters_opaque: Signal::new(default_value.is_some()),
    });
    let mut latest_handler = context.on_value_change;
    latest_handler.set(on_value_change);
    context.follow(settings, default_value);
    children
}

/// The background, drawn in the item that holds it.
#[component]
fn Background(
    style: String,
    presence_mark: Option<String>,
    on_presence_mounted: Callback<MountedEvent>,
) -> Element {
    let context = use_context::<BackgroundContext>();
    let group = use_hook(|| {
        let mut is_drawn = context.is_drawn;
        is_drawn.set(true);
        let generation = *context.generation.peek();
        context.travel.part(&generation.to_string())
    });
    use_drop(move || context.note_left());
    let settings = context.settings.read();
    let transition = settings.transition.unwrap_or(DEFAULT_TRAVEL);
    let class = cn(&[BACKGROUND, &settings.class]);
    drop(settings);
    let travel = use_travel(group, transition);
    rsx! {
        div {
            class,
            style,
            "data-ndekoui-travel": travel.mark(),
            "data-ndekoui-presence": presence_mark,
            onmounted: move |event: MountedEvent| {
                travel.on_mounted(event.clone());
                on_presence_mounted.call(event);
            },
        }
    }
}

/// A choice of an `AnimatedBackground`. Other attributes reach its element.
#[component]
pub fn AnimatedBackgroundItem(
    /// The id the group knows the item by, written as `data-id`.
    #[props(into)]
    id: String,
    /// The element the item draws.
    #[props(default)]
    r#as: AnimatedBackgroundItemAs,
    /// Classes for the item, which reads `data-checked`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    /// What the item shows above the background.
    children: Element,
) -> Element {
    let context = use_context::<BackgroundContext>();
    let active = (context.active)();
    let is_active = active.as_ref() == Some(&id);
    let settings = context.settings.read();
    let transition = settings.transition;
    let enable_hover = settings.enable_hover;
    drop(settings);
    let enters_opaque = (context.enters_opaque)();
    let presence = use_presence(is_active, fade_of(transition, enters_opaque));
    // The background of an item leaves at once when another item takes it.
    let is_taken = active.is_some() && !is_active;
    let is_drawn = presence.is_mounted() && !is_taken;
    let on_presence_mounted = use_callback(move |event| presence.on_mounted(event));
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[ITEM, &caller_class]);
    let chosen_id = id.clone();
    let choose = use_callback(move |()| context.choose(Some(chosen_id.clone())));
    let click = move |_: MouseEvent| {
        if !enable_hover {
            choose.call(());
        }
    };
    let enter = move |_: MouseEvent| {
        if enable_hover {
            choose.call(());
        }
    };
    let leave = move |_: MouseEvent| {
        if enable_hover {
            context.choose(None);
        }
    };
    let content = rsx! {
        if is_drawn {
            Background {
                style: presence.style(),
                presence_mark: presence.mark(),
                on_presence_mounted,
            }
        }
        div { class: "z-10", {children} }
    };
    match r#as {
        AnimatedBackgroundItemAs::Div => rsx! {
            div {
                "data-id": id,
                class: classes,
                "data-checked": "{is_active}",
                onclick: click,
                onmouseenter: enter,
                onmouseleave: leave,
                ..attributes,
                {content}
            }
        },
        AnimatedBackgroundItemAs::Button => rsx! {
            button {
                "data-id": id,
                class: classes,
                "data-checked": "{is_active}",
                onclick: click,
                onmouseenter: enter,
                onmouseleave: leave,
                ..attributes,
                {content}
            }
        },
    }
}
