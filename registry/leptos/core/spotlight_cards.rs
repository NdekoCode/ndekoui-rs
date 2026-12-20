use leptos::html::A;
use leptos::prelude::*;
use leptos::web_sys::PointerEvent;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_leptos::use_prefers_reduced_motion;

/// The colour of the light.
#[allow(dead_code, reason = "an app uses only some of the tints")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpotlightTint {
    Neutral,
    #[default]
    Primary,
}

impl SpotlightTint {
    /// The colour of the light on a card's border.
    fn edge(self) -> &'static str {
        match self {
            Self::Neutral => "color-mix(in oklab, var(--foreground) 32%, transparent)",
            Self::Primary => "color-mix(in oklab, var(--primary) 60%, transparent)",
        }
    }

    /// The colour of the light inside a card.
    fn fill(self) -> &'static str {
        match self {
            Self::Neutral => "color-mix(in oklab, var(--foreground) 3%, transparent)",
            Self::Primary => "color-mix(in oklab, var(--primary) 5%, transparent)",
        }
    }
}

/// The light the cards of a group share: where it is in the window.
#[derive(Clone, Copy)]
struct SpotlightContext {
    x: SpringValue,
    y: SpringValue,
    tint: SpotlightTint,
}

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(600.0),
    damping: Some(50.0),
    ..SpringOptions::NONE
};

const EDGE_RADIUS: u32 = 220;

const FILL_RADIUS: u32 = 320;

const GROUP_CLASS: &str = "group/spotlight grid gap-3";

const LIGHT_LAYER: &str = "pointer-events-none absolute rounded-[inherit] opacity-0 transition-opacity duration-150 ease-(--ease-out-strong) group-data-[lit=true]/spotlight:opacity-100 group-data-[lit=true]/spotlight:duration-300";

const EDGE_SHAPE: &str = "inset:calc(var(--hairline) * -1);padding:var(--hairline);mask:linear-gradient(black, black) content-box exclude, linear-gradient(black, black);-webkit-mask:linear-gradient(black, black) content-box xor, linear-gradient(black, black)";

const CARD_CLASS: &str = "group/card relative isolate block rounded-xl bg-card text-card-foreground hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] cursor-pointer outline-none transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

fn light_of(radius: u32, place: (f64, f64), color: &str) -> String {
    let (x, y) = place;
    format!("radial-gradient({radius}px circle at {x}px {y}px, {color}, transparent)")
}

/// A grid of cards under one light: it follows the mouse on a spring and
/// shows on the cards around it, first on their borders. Under reduced
/// motion the light stays right under the mouse.
#[component]
pub fn SpotlightCards(
    /// The colour of the light.
    #[prop(optional)]
    tint: SpotlightTint,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let is_lit = RwSignal::new(false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, FOLLOW_SPRING);
    let y = use_spring_follow(0.0, FOLLOW_SPRING);
    provide_context(SpotlightContext { x, y, tint });
    let follow = move |event: PointerEvent| {
        if event.pointer_type() != "mouse" {
            return;
        }
        let pointer_x = f64::from(event.client_x());
        let pointer_y = f64::from(event.client_y());
        let was_lit = is_lit.get_untracked();
        let should_glide = was_lit && !prefers_reduced_motion.get_untracked();
        if should_glide {
            x.aim(pointer_x);
            y.aim(pointer_y);
            return;
        }
        // The light comes on under the mouse, not where it last went out.
        x.jump(pointer_x);
        y.jump(pointer_y);
        is_lit.set(true);
    };
    let group_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[GROUP_CLASS, &caller_class])
    };

    view! {
        <div
            data-lit=move || is_lit.get().to_string()
            class=group_class
            on:pointermove=follow
            on:pointerleave=move |_| is_lit.set(false)
        >
            {children()}
        </div>
    }
}

/// One card of a `SpotlightCards` group: a link that the group's light
/// shows on.
#[component]
pub fn SpotlightCard(
    /// Where the card leads.
    #[prop(into, optional)]
    href: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let SpotlightContext { x, y, tint } = expect_context::<SpotlightContext>();
    let card = NodeRef::<A>::new();
    // Where the light is from the card's corner, read as the light moves.
    let place = move || {
        let pointer_x = x.get();
        let pointer_y = y.get();
        let Some(card) = card.get_untracked() else {
            return (pointer_x, pointer_y);
        };
        let rect = card.get_bounding_client_rect();
        (pointer_x - rect.left(), pointer_y - rect.top())
    };
    let fill_style = move || {
        let light = light_of(FILL_RADIUS, place(), tint.fill());
        format!("background:{light}")
    };
    let edge_style = move || {
        let light = light_of(EDGE_RADIUS, place(), tint.edge());
        format!("{EDGE_SHAPE};background:{light}")
    };
    let card_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CARD_CLASS, &caller_class])
    };
    let fill_class = cn(&[LIGHT_LAYER, "inset-0"]);

    view! {
        <a node_ref=card class=card_class href=move || href.get()>
            <span aria-hidden="true" class=fill_class style=fill_style></span>
            <span aria-hidden="true" class=LIGHT_LAYER style=edge_style></span>
            <div class="relative flex h-full flex-col">{children()}</div>
        </a>
    }
}
