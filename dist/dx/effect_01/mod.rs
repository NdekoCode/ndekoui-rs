use dioxus::prelude::*;
use ndekoui_dioxus::aria_interactions::use_focus_ring;
use ndekoui_dioxus::cn;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use self::parts::rounded::hundredths_of;
use self::parts::use_hover::use_hover;

const DEFAULT_SPREAD_DEG: f64 = 20.0;

const DEFAULT_GAP_PX: f64 = 10.0;

const STAGGER_MS: usize = 35;

/// Every card turns around the same point: under the middle of the stack,
/// a little less than one card height below it.
const PIVOT: &str = "50% 190%";

/// At rest the cards behind the front one lean a little to either side,
/// so the stack reads as a pile of cards.
const REST_LEAN_DEG: f64 = 2.0;

const TOUCH: &str = "touch";

const MOUSE: &str = "mouse";

const STACK: &str = "focus-visible:ring-ring focus-visible:ring-offset-background grid w-fit rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-offset-4";

const CARD_SLOT: &str =
    "col-start-1 row-start-1 transition-transform duration-500 ease-(--ease-out-strong)";

#[derive(Clone, Copy)]
struct FanPlace {
    angle: f64,
    offset: f64,
}

fn alternating_sign_of(index: usize) -> f64 {
    let is_even = index.is_multiple_of(2);
    if is_even {
        return 1.0;
    }
    -1.0
}

fn rest_angle_of(index: usize) -> f64 {
    if index == 0 {
        return 0.0;
    }
    let sign = alternating_sign_of(index);
    let root = (index as f64).sqrt();
    let fading = 1.0 / root;
    sign * REST_LEAN_DEG * fading
}

/// The front card ends at the right end of the fan, each card behind it one
/// step to its left.
fn fan_place_of(index: usize, count: usize, spread: f64, gap: f64) -> FanPlace {
    let has_one_card_at_most = count < 2;
    if has_one_card_at_most {
        return FanPlace {
            angle: 0.0,
            offset: 0.0,
        };
    }
    let steps = (count - 1) as f64;
    let slot = steps - index as f64;
    let share = slot / steps - 0.5;
    let from_middle = slot - steps / 2.0;
    FanPlace {
        angle: share * spread,
        offset: from_middle * gap,
    }
}

/// The front card leads on the way out and the back card on the way in, so
/// the cards never cross.
fn delay_of(index: usize, count: usize, is_fanned_out: bool) -> usize {
    if is_fanned_out {
        return index * STAGGER_MS;
    }
    let from_back = count - 1 - index;
    from_back * STAGGER_MS
}

fn place_of(index: usize, count: usize, is_fanned_out: bool, spread: f64, gap: f64) -> FanPlace {
    if is_fanned_out {
        return fan_place_of(index, count, spread, gap);
    }
    FanPlace {
        angle: rest_angle_of(index),
        offset: 0.0,
    }
}

fn pose_style_of(index: usize, count: usize, is_fanned_out: bool, spread: f64, gap: f64) -> String {
    let place = place_of(index, count, is_fanned_out, spread, gap);
    let offset = hundredths_of(place.offset);
    let angle = hundredths_of(place.angle);
    let delay = delay_of(index, count, is_fanned_out);
    let z_index = count - index;
    format!(
        "transform:translateX({offset}px) rotate({angle}deg);transform-origin:{PIVOT};transition-delay:{delay}ms;z-index:{z_index}"
    )
}

/// A stack of cards that fans out under the pointer or the keyboard focus
/// and closes again when they leave. A finger cannot hover, so a tap opens
/// the fan and the next tap closes it. Fanned, the outer cards stand past
/// the sides of the stack: with the default spread, leave about two thirds
/// of a card of room on each side.
#[component]
fn FanStack(
    /// The cards, the front one first.
    cards: Vec<Element>,
    /// What the stack holds, read out when the keyboard reaches it: "Four
    /// wallpapers".
    #[props(into)]
    label: String,
    /// The angle between the two outermost cards once fanned out, in degrees.
    #[props(default = DEFAULT_SPREAD_DEG)]
    spread: f64,
    /// The distance between two neighbouring cards once fanned out, in pixels.
    #[props(default = DEFAULT_GAP_PX)]
    gap: f64,
    /// Fans the cards out with no pointer on them, for a demonstration.
    #[props(default)]
    is_fanned: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let count = cards.len();
    let hover = use_hover();
    let ring = use_focus_ring();
    let mut is_focused = use_signal(|| false);
    let mut is_tapped = use_signal(|| false);
    let mut last_pointer = use_signal(|| String::from(MOUSE));
    let is_hovered = hover.is_hovered();
    let focused = is_focused();
    let tapped = is_tapped();
    let is_fanned_out = is_fanned || is_hovered || focused || tapped;
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[STACK, &caller_classes]);

    rsx! {
        div {
            role: "group",
            "aria-label": label,
            tabindex: "0",
            onpointerdown: move |event: PointerEvent| last_pointer.set(event.pointer_type()),
            onclick: move |_| {
                let is_touch = last_pointer() == TOUCH;
                if is_touch {
                    let tapped = is_tapped();
                    is_tapped.set(!tapped);
                }
            },
            onfocusin: move |_| {
                ring.focus();
                let is_keyboard_focus = ring.is_focus_visible();
                if is_keyboard_focus {
                    is_focused.set(true);
                }
            },
            // The stack's own cards take no focus, so a focus that leaves
            // the stack never stays inside it.
            onfocusout: move |_| {
                ring.blur();
                is_focused.set(false);
                is_tapped.set(false);
            },
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            class: classes,
            for (index, card) in cards.into_iter().enumerate() {
                div {
                    key: "{index}",
                    style: pose_style_of(index, count, is_fanned_out, spread, gap),
                    class: CARD_SLOT,
                    {card}
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Wallpaper {
    name: &'static str,
    detail: &'static str,
    picture: &'static str,
}

const WALLPAPERS: [Wallpaper; 4] = [
    Wallpaper {
        name: "Dawn",
        detail: "Indigo hills",
        picture: "/images/scenes/scene-01.svg",
    },
    Wallpaper {
        name: "Lagoon",
        detail: "Teal valley",
        picture: "/images/scenes/scene-02.svg",
    },
    Wallpaper {
        name: "Ember",
        detail: "Clay ridge",
        picture: "/images/scenes/scene-03.svg",
    },
    Wallpaper {
        name: "Nightfall",
        detail: "Moonlit ridge",
        picture: "/images/scenes/scene-07.svg",
    },
];

/// One wallpaper: its picture over its name and what it shows.
#[component]
fn WallpaperCard(wallpaper: Wallpaper) -> Element {
    let picture = format!("background-image:url({})", wallpaper.picture);
    rsx! {
        figure { class: "bg-card hairline-ring ring-border flex w-32 flex-col gap-2 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            span {
                "aria-hidden": "true",
                style: picture,
                class: "block aspect-[4/5] rounded-[calc(var(--radius-xl)-0.375rem)] bg-cover bg-center",
            }
            figcaption { class: "flex min-w-0 flex-col px-1 pb-0.5",
                span { class: "truncate text-[13px] font-medium", {wallpaper.name} }
                span { class: "text-muted-foreground truncate text-xs", {wallpaper.detail} }
            }
        }
    }
}

/// A stack of four wallpapers that fans out on its own, then under the
/// pointer, the keyboard focus or a tap.
#[component]
pub fn Effect01() -> Element {
    let mut is_fanned = use_signal(|| false);
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(1200.0, move || is_fanned.set(true)),
        AutoplayStep::new(2400.0, move || is_fanned.set(false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .on_reset(move || is_fanned.set(false))
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    // A pointer on the piece only pauses the demonstration, so its fan
    // holds; once a person took over, the fan it left closes.
    use_effect(move || {
        let is_autoplaying = autoplay.is_autoplaying();
        let is_hovered = hover.is_hovered();
        let fanned = is_fanned();
        let is_demo_stopped = !is_autoplaying && !is_hovered;
        if is_demo_stopped && fanned {
            is_fanned.set(false);
        }
    });
    let cards: Vec<Element> = WALLPAPERS
        .iter()
        .map(|wallpaper| {
            rsx! {
                WallpaperCard { wallpaper: *wallpaper }
            }
        })
        .collect();

    rsx! {
        div {
            class: "flex w-full justify-center py-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            FanStack { cards, label: "Four wallpapers", is_fanned: is_fanned() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
