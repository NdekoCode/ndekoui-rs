use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{Element, FocusEvent, KeyboardEvent, PointerEvent};
use ndekoui_leptos::motion::register_property;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// A place in the lens's box, in pixels from its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LensPosition {
    pub x: f64,
    pub y: f64,
}

const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const SHOW_MS: u32 = 180;

const HIDE_MS: u32 = 120;

const GLIDE_MS: u32 = 160;

const RESTING_SCALE: f64 = 0.9;

const KEY_STEP: f64 = 12.0;

const LARGE_KEY_STEP: f64 = 48.0;

/// The typed properties the lens moves on, set on its root.
const LENS_X: &str = "--ndekoui-lens-x";
const LENS_Y: &str = "--ndekoui-lens-y";
const LENS_SCALE: &str = "--ndekoui-lens-scale";
const LENS_OPENNESS: &str = "--ndekoui-lens-openness";

const ROOT_CLASS: &str = "focus-visible:outline-ring relative cursor-zoom-in touch-pan-y overflow-hidden rounded-xl outline-none focus-visible:outline-2 focus-visible:outline-offset-2";

const RING_CLASS: &str = "hairline-ring ring-card/80 pointer-events-none absolute top-0 left-0 rounded-full shadow-[0_8px_24px_-6px_rgb(0_0_0/0.3)]";

/// The way an arrow key moves the lens.
fn direction_of(key: &str) -> Option<(f64, f64)> {
    match key {
        "ArrowLeft" => Some((-1.0, 0.0)),
        "ArrowRight" => Some((1.0, 0.0)),
        "ArrowUp" => Some((0.0, -1.0)),
        "ArrowDown" => Some((0.0, 1.0)),
        _ => None,
    }
}

fn step_of(is_large: bool) -> f64 {
    if is_large {
        return LARGE_KEY_STEP;
    }
    KEY_STEP
}

fn scale_of(is_shown: bool) -> f64 {
    if is_shown {
        return 1.0;
    }
    RESTING_SCALE
}

fn fade_ms_of(is_shown: bool) -> u32 {
    if is_shown {
        return SHOW_MS;
    }
    HIDE_MS
}

fn glide_ms_of(is_gliding: bool) -> u32 {
    if is_gliding {
        return GLIDE_MS;
    }
    0
}

/// The transform of the ring on the server, each part at rest left out as
/// motion does.
fn first_ring_transform_of(x: f64, y: f64, scale: f64) -> String {
    let mut parts = Vec::new();
    if x != 0.0 {
        parts.push(format!("translateX({x}px)"));
    }
    if y != 0.0 {
        parts.push(format!("translateY({y}px)"));
    }
    if scale != 1.0 {
        parts.push(format!("scale({scale})"));
    }
    if parts.is_empty() {
        return "none".to_string();
    }
    parts.join(" ")
}

/// Where the lens is right now along one axis, in the middle of a glide
/// too.
fn current_of(root: &Element, property: &str) -> f64 {
    let style = window().get_computed_style(root);
    let Some(style) = style.ok().flatten() else {
        return 0.0;
    };
    let text = style.get_property_value(property);
    let text = text.unwrap_or_default();
    let number = text.trim().trim_end_matches("px");
    number.parse().unwrap_or(0.0)
}

/// A magnifier over its content, under the pointer or moved with the arrow
/// keys, and hidden with Escape. Under reduced motion it only fades.
#[component]
pub fn Lens(
    children: ChildrenFn,
    /// How many times larger the content shows.
    #[prop(default = 2.0)]
    zoom: f64,
    /// The width of the lens, in pixels.
    #[prop(default = 160.0)]
    size: f64,
    /// Where the lens starts: by default, at the centre.
    #[prop(optional)]
    default_position: Option<LensPosition>,
    /// Keeps the lens shown when nothing points at it.
    #[prop(optional)]
    always_visible: bool,
    /// The accessible name of the magnifier.
    #[prop(into, default = "Magnifier".to_string())]
    label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let hint_id = use_id();
    let described_by = hint_id.clone();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let radius = size / 2.0;
    let first_position = default_position.unwrap_or_default();
    let position = RwSignal::new(first_position);
    let is_gliding = RwSignal::new(false);
    let is_shown = RwSignal::new(always_visible);
    let is_mounted = RwSignal::new(false);
    // The first values land at once: only later ones move.
    let has_transitions = RwSignal::new(false);
    let is_pointer_inside = StoredValue::new(false);
    let is_keyboard_active = StoredValue::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(root) = root.get() else {
            return;
        };
        register_property(LENS_X, "<length>", true, "0px");
        register_property(LENS_Y, "<length>", true, "0px");
        register_property(LENS_SCALE, "<number>", true, "1");
        register_property(LENS_OPENNESS, "<number>", true, "0");
        if default_position.is_none() {
            position.set(LensPosition {
                x: f64::from(root.client_width()) / 2.0,
                y: f64::from(root.client_height()) / 2.0,
            });
        }
        is_mounted.set(true);
        request_animation_frame(move || {
            let _ = has_transitions.try_set(true);
        });
    });
    let follow_pointer = move |event: &PointerEvent| {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let rect = root.get_bounding_client_rect();
        is_gliding.set(false);
        position.set(LensPosition {
            x: f64::from(event.client_x()) - rect.left(),
            y: f64::from(event.client_y()) - rect.top(),
        });
    };
    let show_for_pointer = move |event: PointerEvent| {
        follow_pointer(&event);
        is_pointer_inside.set_value(true);
        is_shown.set(true);
    };
    let enter = move |event: PointerEvent| {
        if event.pointer_type() == "touch" {
            return;
        }
        show_for_pointer(event);
    };
    let leave = move |_: PointerEvent| {
        is_pointer_inside.set_value(false);
        let stays_shown = is_keyboard_active.get_value() || always_visible;
        if !stays_shown {
            is_shown.set(false);
        }
    };
    let show_for_keyboard = move |_: FocusEvent| {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let is_keyboard_focus = root.matches(":focus-visible").unwrap_or(false);
        if !is_keyboard_focus {
            return;
        }
        is_keyboard_active.set_value(true);
        is_shown.set(true);
    };
    let hide_for_keyboard = move || {
        is_keyboard_active.set_value(false);
        let stays_shown = is_pointer_inside.get_value() || always_visible;
        if !stays_shown {
            is_shown.set(false);
        }
    };
    let move_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            hide_for_keyboard();
            return;
        }
        let Some((direction_x, direction_y)) = direction_of(&key) else {
            return;
        };
        let Some(root) = root.get_untracked() else {
            return;
        };
        event.prevent_default();
        let step = step_of(event.shift_key());
        let moved_x = current_of(&root, LENS_X) + direction_x * step;
        let moved_y = current_of(&root, LENS_Y) + direction_y * step;
        let max_x = f64::from(root.client_width());
        let max_y = f64::from(root.client_height());
        is_gliding.set(!prefers_reduced_motion.get_untracked());
        position.set(LensPosition {
            x: moved_x.clamp(0.0, max_x),
            y: moved_y.clamp(0.0, max_y),
        });
        if !is_keyboard_active.get_value() {
            is_keyboard_active.set_value(true);
            is_shown.set(true);
        }
    };
    // The server draws the lens at rest: the properties come with the page.
    let root_style = move || {
        if !is_mounted.get() {
            return None;
        }
        let LensPosition { x, y } = position.get();
        let shows = is_shown.get();
        let openness = u8::from(shows);
        let has_full_size = shows || prefers_reduced_motion.get();
        let scale = scale_of(has_full_size);
        let fade_ms = fade_ms_of(shows);
        let glide_ms = glide_ms_of(is_gliding.get());
        let place = format!("{LENS_X}:{x}px;{LENS_Y}:{y}px");
        let look = format!("{LENS_SCALE}:{scale};{LENS_OPENNESS}:{openness}");
        if !has_transitions.get() {
            return Some(format!("{place};{look}"));
        }
        let glide = format!(
            "{LENS_X} {glide_ms}ms {EASE_OUT_STRONG},{LENS_Y} {glide_ms}ms {EASE_OUT_STRONG}"
        );
        let fade = format!(
            "{LENS_SCALE} {fade_ms}ms {EASE_OUT_STRONG},{LENS_OPENNESS} {fade_ms}ms {EASE_OUT_STRONG}"
        );
        Some(format!("{place};{look};transition:{glide},{fade}"))
    };
    let glass_style = move || {
        if is_mounted.get() {
            return format!(
                "clip-path:circle(calc(var({LENS_SCALE}) * {radius}px) at var({LENS_X}) var({LENS_Y}));opacity:var({LENS_OPENNESS})"
            );
        }
        let LensPosition { x, y } = first_position;
        let shown_radius = radius * scale_of(always_visible);
        let openness = u8::from(always_visible);
        format!("clip-path:circle({shown_radius}px at {x}px {y}px);opacity:{openness}")
    };
    let zoom_style = move || {
        if is_mounted.get() {
            return format!("transform-origin:var({LENS_X}) var({LENS_Y});transform:scale({zoom})");
        }
        let LensPosition { x, y } = first_position;
        format!("transform-origin:{x}px {y}px;transform:scale({zoom})")
    };
    let ring_style = move || {
        let frame = format!("width:{size}px;height:{size}px");
        if is_mounted.get() {
            return format!(
                "{frame};opacity:var({LENS_OPENNESS});transform:translateX(calc(var({LENS_X}) - {radius}px)) translateY(calc(var({LENS_Y}) - {radius}px)) scale(var({LENS_SCALE}))"
            );
        }
        let ring_x = first_position.x - radius;
        let ring_y = first_position.y - radius;
        let openness = u8::from(always_visible);
        let scale = scale_of(always_visible);
        let transform = first_ring_transform_of(ring_x, ring_y, scale);
        format!("{frame};opacity:{openness};transform:{transform}")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };

    view! {
        <div
            node_ref=root
            role="group"
            aria-roledescription="magnifier"
            aria-label=label
            aria-describedby=described_by
            tabindex="0"
            class=root_class
            style=root_style
            on:pointerenter=enter
            on:pointermove=move |event| follow_pointer(&event)
            on:pointerleave=leave
            on:pointerdown=show_for_pointer
            on:focusin=show_for_keyboard
            on:focusout=move |_| hide_for_keyboard()
            on:keydown=move_with_keys
        >
            {children()}
            <div
                aria-hidden="true"
                inert=true
                class="pointer-events-none absolute inset-0"
                style=glass_style
            >
                <div class="size-full" style=zoom_style>
                    {children()}
                </div>
            </div>
            <div aria-hidden="true" class=RING_CLASS style=ring_style></div>
            <span id=hint_id class="sr-only">
                "Use the arrow keys to move the magnifier, and Escape to hide it"
            </span>
        </div>
    }
}
