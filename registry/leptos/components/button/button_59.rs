use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{CheckIcon, Icon, IconProps, UserRoundPlusIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Where the press landed inside the button, or its middle for a key
/// press, which reports no click count.
fn press_origin_of(event: &ev::MouseEvent) -> FillOrigin {
    let is_keyboard_click = event.detail() == 0;
    if is_keyboard_click {
        return centre();
    }
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return centre();
    };
    let bounds = element.get_bounding_client_rect();
    let x = f64::from(event.client_x()) - bounds.left();
    let y = f64::from(event.client_y()) - bounds.top();
    FillOrigin {
        x: format!("{x}px"),
        y: format!("{y}px"),
    }
}

/// The label and its icon, swapped with a blur as the state changes, over
/// an invisible copy of the widest label that keeps the width.
#[component]
fn FollowContent(is_following: Signal<bool>, variants: Signal<PresenceMotion>) -> impl IntoView {
    let swap = use_swap(is_following, |is_following: &bool| *is_following);
    view! {
        <span class="grid">
            <span aria-hidden="true" class=KEPT_WIDTH>
                <CheckIcon />
                "Following"
            </span>
            <For each=move || swap.rows() key=|row| row.key let:row>
                <SwapContent is_following=row.item presence=row.presence motion=variants />
            </For>
        </span>
    }
}

/// One state's label, entering and leaving its place.
#[component]
fn SwapContent(
    is_following: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content = content_of(is_following);
    let glyph = (content.icon)(IconProps::builder().build());
    view! {
        <span class=CONTENT style=move || presence.style() node_ref=presence.node()>
            {glyph}
            {content.label}
        </span>
    }
}

/// A follow button whose fill grows from the point of the press.
#[component]
pub fn Button59() -> impl IntoView {
    let is_following = RwSignal::new(false);
    let origin = RwSignal::new(centre());
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let following = Signal::derive(move || is_following.get());
    let fill_class = move || {
        let transition = fill_transition_of(is_following.get(), should_reduce_motion.get());
        cn(&[FILL_LAYER, transition])
    };
    let fill_style = move || {
        let pressed_at = origin.get();
        fill_style_of(is_following.get(), &pressed_at, should_reduce_motion.get())
    };
    let pressed = move || is_following.get().to_string();
    let toggle_follow = move |event: ev::MouseEvent| {
        let pressed_at = press_origin_of(&event);
        origin.set(pressed_at);
        is_following.update(|current| *current = !*current);
    };
    view! {
        <Button
            variant=ButtonVariant::Outline
            attr:aria-label="Follow Mira Okafor"
            attr:aria-pressed=pressed
            on_click=toggle_follow
        >
            <FollowContent is_following=following variants=swap_variants />
            <span aria-hidden="true" class=fill_class style=fill_style>
                <FollowContent is_following=following variants=swap_variants />
            </span>
        </Button>
    }
}
