use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, MouseEvent, Node, PointerEvent};
use ndekoui_leptos::cn;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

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

const FOCUS_VISIBLE: &str = ":focus-visible";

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

fn is_keyboard_focus_of(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let matches = element.matches(FOCUS_VISIBLE);
    matches.unwrap_or(false)
}

fn stays_inside_of(event: &FocusEvent) -> bool {
    let Some(current) = event.current_target() else {
        return false;
    };
    let Ok(host) = current.dyn_into::<Node>() else {
        return false;
    };
    let next = event.related_target();
    let next_node = next.as_ref().and_then(|target| target.dyn_ref::<Node>());
    host.contains(next_node)
}

/// A stack of four wallpapers that fans out on its own, then under the
/// pointer, the keyboard focus or a tap.
#[component]
pub fn Effect01() -> impl IntoView {
    let is_fanned = RwSignal::new(false);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(1200.0, move || is_fanned.set(true)),
        AutoplayStep::new(2400.0, move || is_fanned.set(false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .on_reset(move || is_fanned.set(false))
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    // A pointer on the piece only pauses the demonstration, so its fan
    // holds; once a person took over, the fan it left closes.
    Effect::new(move |_| {
        let autoplaying = is_autoplaying.get();
        let hovered = is_hovered.get();
        let fanned = is_fanned.get();
        let is_demo_stopped = !autoplaying && !hovered;
        if is_demo_stopped && fanned {
            is_fanned.set(false);
        }
    });
    let cards: Vec<AnyView> = WALLPAPERS
        .iter()
        .map(|wallpaper| view! { <WallpaperCard wallpaper=*wallpaper /> }.into_any())
        .collect();

    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full justify-center py-2"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <FanStack cards=cards label="Four wallpapers" is_fanned=is_fanned />
        </div>
    }
}

/// A stack of cards that fans out under the pointer or the keyboard focus
/// and closes again when they leave. A finger cannot hover, so a tap opens
/// the fan and the next tap closes it. Fanned, the outer cards stand past
/// the sides of the stack: with the default spread, leave about two thirds
/// of a card of room on each side.
#[component]
fn FanStack(
    /// The cards, the front one first.
    cards: Vec<AnyView>,
    /// What the stack holds, read out when the keyboard reaches it: "Four
    /// wallpapers".
    #[prop(into)]
    label: String,
    /// The angle between the two outermost cards once fanned out, in degrees.
    #[prop(default = DEFAULT_SPREAD_DEG)]
    spread: f64,
    /// The distance between two neighbouring cards once fanned out, in pixels.
    #[prop(default = DEFAULT_GAP_PX)]
    gap: f64,
    /// Fans the cards out with no pointer on them, for a demonstration.
    #[prop(into, optional)]
    is_fanned: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let count = cards.len();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let is_focused = RwSignal::new(false);
    let is_tapped = RwSignal::new(false);
    let last_pointer = StoredValue::new(String::from(MOUSE));
    let is_fanned_out = Signal::derive(move || {
        let fanned = is_fanned.get();
        let hovered = is_hovered.get();
        let focused = is_focused.get();
        let tapped = is_tapped.get();
        fanned || hovered || focused || tapped
    });
    let remember_pointer = move |event: PointerEvent| {
        let kind = event.pointer_type();
        last_pointer.set_value(kind);
    };
    let toggle_on_tap = move |_: MouseEvent| {
        let is_touch = last_pointer.with_value(|kind| kind == TOUCH);
        if is_touch {
            is_tapped.update(|tapped| *tapped = !*tapped);
        }
    };
    let focus_enters = move |event: FocusEvent| {
        let is_keyboard_focus = is_keyboard_focus_of(&event);
        if is_keyboard_focus {
            is_focused.set(true);
        }
    };
    let focus_leaves = move |event: FocusEvent| {
        let stays_inside = stays_inside_of(&event);
        if stays_inside {
            return;
        }
        is_focused.set(false);
        is_tapped.set(false);
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[STACK, &caller_classes])
    };
    let slots = cards
        .into_iter()
        .enumerate()
        .map(|(index, card)| {
            let style = move || pose_style_of(index, count, is_fanned_out.get(), spread, gap);
            view! {
                <div style=style class=CARD_SLOT>
                    {card}
                </div>
            }
        })
        .collect_view();

    view! {
        <div
            role="group"
            aria-label=label
            tabindex="0"
            on:pointerdown=remember_pointer
            on:click=toggle_on_tap
            on:focusin=focus_enters
            on:focusout=focus_leaves
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
            class=classes
        >
            {slots}
        </div>
    }
}

#[derive(Clone, Copy)]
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
fn WallpaperCard(wallpaper: Wallpaper) -> impl IntoView {
    let picture = format!("background-image:url({})", wallpaper.picture);
    view! {
        <figure class="bg-card hairline-ring ring-border flex w-32 flex-col gap-2 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <span
                aria-hidden="true"
                style=picture
                class="block aspect-[4/5] rounded-[calc(var(--radius-xl)-0.375rem)] bg-cover bg-center"
            ></span>
            <figcaption class="flex min-w-0 flex-col px-1 pb-0.5">
                <span class="truncate text-[13px] font-medium">{wallpaper.name}</span>
                <span class="text-muted-foreground truncate text-xs">{wallpaper.detail}</span>
            </figcaption>
        </figure>
    }
}
