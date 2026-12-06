use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, Icon, IconProps, UserRoundPlusIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonVariant};

/// Where the fill grows from, as CSS lengths.
#[derive(Clone, PartialEq)]
struct FillOrigin {
    x: String,
    y: String,
}

/// What the button shows for one state.
struct FollowLabel {
    icon: Icon,
    label: &'static str,
}

const FILL_LAYER: &str = "bg-primary text-primary-foreground pointer-events-none absolute inset-0 flex items-center justify-center rounded-[inherit] px-3.5";

const FILL_GROWS: &str = "transition-[clip-path] duration-300 ease-(--ease-out-strong)";

const FILL_SHRINKS: &str = "transition-[clip-path] duration-150 ease-(--ease-out-strong)";

const FILL_FADES: &str = "transition-opacity duration-150";

const CONTENT: &str = "col-start-1 row-start-1 flex items-center justify-center gap-2";

const KEPT_WIDTH: &str = "col-start-1 row-start-1 flex items-center justify-center gap-2 invisible";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FOLLOWING: FollowLabel = FollowLabel {
    icon: CheckIcon,
    label: "Following",
};

const FOLLOW: FollowLabel = FollowLabel {
    icon: UserRoundPlusIcon,
    label: "Follow",
};

/// The middle of the button, where a key press grows the fill from.
fn centre() -> FillOrigin {
    FillOrigin {
        x: "50%".to_string(),
        y: "50%".to_string(),
    }
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn content_of(is_following: bool) -> &'static FollowLabel {
    if is_following {
        return &FOLLOWING;
    }
    &FOLLOW
}

fn clip_radius_of(is_following: bool) -> &'static str {
    if is_following {
        return "150%";
    }
    "0%"
}

fn fill_transition_of(is_following: bool, should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FILL_FADES;
    }
    if is_following {
        return FILL_GROWS;
    }
    FILL_SHRINKS
}

fn fill_style_of(is_following: bool, origin: &FillOrigin, should_reduce_motion: bool) -> String {
    if should_reduce_motion {
        let opacity = u8::from(is_following);
        return format!("opacity:{opacity}");
    }
    let radius = clip_radius_of(is_following);
    format!("clip-path:circle({radius} at {} {})", origin.x, origin.y)
}

/// Where the press landed inside the button, measured at its
/// `pointerdown`, or its middle for a key press. A click from a key lands
/// at the page's corner, since the event carries no click count here.
fn press_origin_of(event: &MouseEvent, corner: Option<(f64, f64)>) -> FillOrigin {
    let point = event.client_coordinates();
    let is_keyboard_click = point.x == 0.0 && point.y == 0.0;
    if is_keyboard_click {
        return centre();
    }
    let Some((left, top)) = corner else {
        return centre();
    };
    let x = point.x - left;
    let y = point.y - top;
    FillOrigin {
        x: format!("{x}px"),
        y: format!("{y}px"),
    }
}

/// The label and its icon, swapped with a blur as the state changes, over
/// an invisible copy of the widest label that keeps the width.
#[component]
fn FollowContent(is_following: bool, variants: PresenceMotion) -> Element {
    let swap = use_swap(&is_following, |is_following: &bool| *is_following);
    let swap_rows = swap.rows();
    rsx! {
        span { class: "grid",
            span { "aria-hidden": "true", class: KEPT_WIDTH,
                CheckIcon {}
                "Following"
            }
            for row in swap_rows {
                SwapContent {
                    key: "{row.key}",
                    is_following: row.item,
                    presence: row.presence,
                    motion: variants,
                }
            }
        }
    }
}

/// One state's label, entering and leaving its place.
#[component]
fn SwapContent(is_following: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = content_of(is_following);
    let glyph = (content.icon)(IconProps::default());
    rsx! {
        span {
            class: CONTENT,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph}
            "{content.label}"
        }
    }
}

/// A follow button whose fill grows from the point of the press.
#[component]
pub fn Button59() -> Element {
    let mut is_following = use_signal(|| false);
    let mut origin = use_signal(centre);
    let mut button = use_signal(|| None::<Rc<MountedData>>);
    let press_corner = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let transition = fill_transition_of(is_following(), should_reduce_motion());
    let fill_class = cn(&[FILL_LAYER, transition]);
    let fill_style = fill_style_of(is_following(), &origin(), should_reduce_motion());
    let pressed = is_following().to_string();
    let measure_press = move |_event: PointerEvent| {
        let mounted = button.peek().clone();
        let Some(mounted) = mounted else {
            return;
        };
        spawn(async move {
            let rect = mounted.get_client_rect().await;
            let corner = rect.ok().map(|rect| (rect.origin.x, rect.origin.y));
            let mut press_corner = press_corner;
            press_corner.set(corner);
        });
    };
    let toggle_follow = move |event: MouseEvent| {
        let mut press_corner = press_corner;
        let corner = press_corner.take();
        let pressed_at = press_origin_of(&event, corner);
        origin.set(pressed_at);
        is_following.toggle();
    };
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            aria_label: "Follow Mira Okafor",
            aria_pressed: "{pressed}",
            onclick: toggle_follow,
            onpointerdown: measure_press,
            onmounted: move |event: MountedEvent| button.set(Some(event.data())),
            FollowContent { is_following: is_following(), variants: swap_variants }
            span { "aria-hidden": "true", class: fill_class, style: fill_style,
                FollowContent { is_following: is_following(), variants: swap_variants }
            }
        }
    }
}
