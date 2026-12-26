#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, Presence, PresenceMotion, Target, Transition, TravelGroup,
    use_presence, use_travel, use_travel_group,
};

const DEFAULT_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedBackgroundItemAs {
    #[default]
    Div,
    Button,
}

#[derive(Clone, Copy)]
struct BackgroundContext {
    active: RwSignal<Option<String>>,
    on_value_change: Option<Callback<Option<String>>>,
    class: MaybeProp<String>,
    transition: Option<Transition>,
    enable_hover: bool,
    has_default: bool,
    travel: TravelGroup,
    generation: StoredValue<u64>,
    is_drawn: StoredValue<bool>,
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

#[component]
pub fn AnimatedBackground(
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] transition: Option<Transition>,
    #[prop(optional)] enable_hover: bool,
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

#[component]
pub fn AnimatedBackgroundItem(
    #[prop(into)] id: String,
    #[prop(optional)] r#as: AnimatedBackgroundItemAs,
    #[prop(into, optional)] class: MaybeProp<String>,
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
