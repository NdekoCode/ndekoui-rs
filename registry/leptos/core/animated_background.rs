#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, Presence, PresenceMotion, Target, Transition, TravelGroup,
    use_presence, use_travel, use_travel_group,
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

/// What the group shares with its items.
#[derive(Clone, Copy)]
struct BackgroundContext {
    active: RwSignal<Option<String>>,
    on_value_change: Option<Callback<Option<String>>>,
    class: MaybeProp<String>,
    transition: Option<Transition>,
    enable_hover: bool,
    has_default: bool,
    travel: TravelGroup,
    /// Counts the times the background has faded away: the next one then
    /// shows in its place instead of travelling from the last one.
    generation: StoredValue<u64>,
    /// Whether the page draws the background, leaving or not.
    is_drawn: StoredValue<bool>,
    /// Whether the next background shows at full strength from the start.
    enters_opaque: RwSignal<bool>,
}

impl BackgroundContext {
    fn choose(self, id: Option<String>) {
        let is_drawn = self.is_drawn.get_value();
        let enters_opaque = is_drawn || self.has_default;
        self.enters_opaque.set(enters_opaque);
        self.active.set(id.clone());
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(id);
        }
    }

    /// Notes that the background left without another one taking over.
    fn note_left(self) {
        let active = self.active.try_get_untracked();
        let has_next = active.flatten().is_some();
        if has_next {
            return;
        }
        let _ = self.is_drawn.try_update_value(|is_drawn| *is_drawn = false);
        let _ = self
            .generation
            .try_update_value(|generation| *generation += 1);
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
    #[prop(into, optional)]
    default_value: MaybeProp<String>,
    /// Runs with the id of the item that takes the background, or `None`
    /// when the pointer leaves.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Option<String>>>,
    /// Classes for the background.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How the background travels and fades.
    #[prop(into, optional)]
    transition: Option<Transition>,
    /// Moves the background under the pointer instead of on click.
    #[prop(optional)]
    enable_hover: bool,
    /// The `AnimatedBackgroundItem`s.
    children: Children,
) -> impl IntoView {
    let first = default_value.get_untracked();
    let has_default = first.is_some();
    let active = RwSignal::new(first);
    let context = BackgroundContext {
        active,
        on_value_change,
        class,
        transition,
        enable_hover,
        has_default,
        travel: use_travel_group(),
        generation: StoredValue::new(0),
        is_drawn: StoredValue::new(false),
        enters_opaque: RwSignal::new(has_default),
    };
    // Runs only when the caller gives another default.
    Effect::watch(
        move || default_value.get(),
        move |next, _, _| {
            let given = next.clone();
            if given.is_some() {
                active.set(given);
            }
        },
        false,
    );
    view! { <Provider value=context>{children()}</Provider> }
}

/// The background, drawn in the item that holds it.
#[component]
fn Background(context: BackgroundContext, presence: Presence) -> impl IntoView {
    let generation = context.generation.get_value();
    let group = context.travel.part(&generation.to_string());
    let transition = context.transition.unwrap_or(DEFAULT_TRAVEL);
    let travel = use_travel(group, transition);
    context.is_drawn.set_value(true);
    on_cleanup(move || context.note_left());
    let class = move || {
        let caller_class = context.class.get().unwrap_or_default();
        cn(&[BACKGROUND, &caller_class])
    };
    view! {
        <div
            node_ref=BothNodes(presence.node(), travel.node())
            class=class
            style=move || presence.style()
        ></div>
    }
}

/// A choice of an `AnimatedBackground`. Other attributes reach its element
/// through `attr:`.
#[component]
pub fn AnimatedBackgroundItem(
    /// The id the group knows the item by, written as `data-id`.
    #[prop(into)]
    id: String,
    /// The element the item draws.
    #[prop(optional)]
    r#as: AnimatedBackgroundItemAs,
    /// Classes for the item, which reads `data-checked`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// What the item shows above the background.
    children: Children,
) -> impl IntoView {
    let context = expect_context::<BackgroundContext>();
    let own_id = StoredValue::new(id.clone());
    let is_active = Memo::new(move |_| {
        let own = own_id.get_value();
        context.active.with(|active| active.as_ref() == Some(&own))
    });
    let motion = Signal::derive(move || {
        let enters_opaque = context.enters_opaque.get();
        fade_of(context.transition, enters_opaque)
    });
    let presence = use_presence(is_active, motion);
    // The background of an item leaves at once when another item takes it.
    let is_drawn = Memo::new(move |_| {
        let is_mounted = presence.is_mounted();
        let has_choice = context.active.with(Option::is_some);
        let is_taken = has_choice && !is_active.get();
        is_mounted && !is_taken
    });
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ITEM, &caller_class])
    };
    let checked = move || is_active.get().to_string();
    let choose = move || context.choose(Some(own_id.get_value()));
    let click = move |_| {
        if !context.enable_hover {
            choose();
        }
    };
    let enter = move |_| {
        if context.enable_hover {
            choose();
        }
    };
    let leave = move |_| {
        if context.enable_hover {
            context.choose(None);
        }
    };
    let content = view! {
        <Show when=move || is_drawn.get()>
            <Background context=context presence=presence />
        </Show>
        <div class="z-10">{children()}</div>
    };
    match r#as {
        AnimatedBackgroundItemAs::Div => view! {
            <div
                data-id=id
                class=classes
                data-checked=checked
                on:click=click
                on:mouseenter=enter
                on:mouseleave=leave
            >
                {content}
            </div>
        }
        .into_any(),
        AnimatedBackgroundItemAs::Button => view! {
            <button
                data-id=id
                class=classes
                data-checked=checked
                on:click=click
                on:mouseenter=enter
                on:mouseleave=leave
            >
                {content}
            </button>
        }
        .into_any(),
    }
}
