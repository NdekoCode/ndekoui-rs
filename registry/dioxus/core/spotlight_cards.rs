use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{SpringOptions, SpringValue, use_page_script, use_spring_follow};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
#[derive(Clone, Copy, PartialEq)]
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

/// Says where the card is in the window each time the pointer moves over the
/// group.
const PLACE: &str = r#"
const group = element.closest('[data-lit]');
if (!group) {
  return;
}
listen(group, 'pointermove', () => {
  const rect = element.getBoundingClientRect();
  dioxus.send([rect.left, rect.top]);
});
"#;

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
    #[props(default)]
    tint: SpotlightTint,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut is_lit = use_signal(|| false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, FOLLOW_SPRING);
    let y = use_spring_follow(0.0, FOLLOW_SPRING);
    use_context_provider(|| SpotlightContext { x, y, tint });
    let follow = move |event: PointerEvent| {
        if event.pointer_type() != "mouse" {
            return;
        }
        let pointer = event.client_coordinates();
        let was_lit = *is_lit.peek();
        let should_glide = was_lit && !*prefers_reduced_motion.peek();
        if should_glide {
            x.aim(pointer.x);
            y.aim(pointer.y);
            return;
        }
        // The light comes on under the mouse, not where it last went out.
        x.jump(pointer.x);
        y.jump(pointer.y);
        is_lit.set(true);
    };
    let caller_class = class.unwrap_or_default();
    let group_class = cn(&[GROUP_CLASS, &caller_class]);

    rsx! {
        div {
            "data-lit": "{is_lit}",
            class: group_class,
            onpointermove: follow,
            onpointerleave: move |_| is_lit.set(false),
            {children}
        }
    }
}

/// One card of a `SpotlightCards` group: a link that the group's light
/// shows on.
#[component]
pub fn SpotlightCard(
    /// Where the card leads.
    #[props(into)]
    href: Option<String>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let SpotlightContext { x, y, tint } = use_context::<SpotlightContext>();
    let mut corner = use_signal(|| (0.0_f64, 0.0_f64));
    let page = use_page_script(PLACE, move |place: (f64, f64)| {
        if *corner.peek() != place {
            corner.set(place);
        }
    });
    let (left, top) = corner();
    let place = (x.get() - left, y.get() - top);
    let fill = light_of(FILL_RADIUS, place, tint.fill());
    let edge = light_of(EDGE_RADIUS, place, tint.edge());
    let caller_class = class.unwrap_or_default();
    let card_class = cn(&[CARD_CLASS, &caller_class]);
    let fill_class = cn(&[LIGHT_LAYER, "inset-0"]);

    rsx! {
        a {
            class: card_class,
            href,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            span {
                "aria-hidden": "true",
                class: fill_class,
                style: "background:{fill}",
            }
            span {
                "aria-hidden": "true",
                class: LIGHT_LAYER,
                style: "{EDGE_SHAPE};background:{edge}",
            }
            div { class: "relative flex h-full flex-col", {children} }
        }
    }
}
