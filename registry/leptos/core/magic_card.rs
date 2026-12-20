use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{DomRect, PointerEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{SpringOptions, listen, observe_screen, use_spring_follow};
use ndekoui_leptos::use_prefers_reduced_motion;

/// The colour of the card's lights.
#[allow(dead_code, reason = "an app uses only some of the tints")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MagicCardTint {
    #[default]
    Primary,
    Neutral,
}

impl MagicCardTint {
    /// The colour of the light on the border.
    fn rim(self) -> &'static str {
        match self {
            Self::Primary => "color-mix(in oklab, var(--primary) 75%, transparent)",
            Self::Neutral => "color-mix(in oklab, var(--foreground) 40%, transparent)",
        }
    }

    /// The colour of the light inside.
    fn wash(self) -> &'static str {
        match self {
            Self::Primary => "color-mix(in oklab, var(--primary) 6%, transparent)",
            Self::Neutral => "color-mix(in oklab, var(--foreground) 3%, transparent)",
        }
    }
}

const ANGLE_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(320.0),
    damping: Some(40.0),
    ..SpringOptions::NONE
};

const STRENGTH_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(260.0),
    damping: Some(36.0),
    ..SpringOptions::NONE
};

const WASH_RADIUS: u32 = 280;

const WASH_IN: &str = "opacity:1;transition:opacity 300ms cubic-bezier(0.23, 1, 0.32, 1)";

const WASH_OUT: &str = "opacity:0;transition:opacity 150ms cubic-bezier(0.23, 1, 0.32, 1)";

const RIM_SHAPE: &str = "inset:calc(var(--hairline, 1px) * -1);padding:1px;mask:linear-gradient(black, black) content-box exclude, linear-gradient(black, black);-webkit-mask:linear-gradient(black, black) content-box xor, linear-gradient(black, black)";

const CARD_CLASS: &str = "relative isolate rounded-xl bg-card text-card-foreground hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// How far the pointer is from the box: 0 inside it.
fn distance_outside(rect: &DomRect, x: f64, y: f64) -> f64 {
    let before_left = rect.left() - x;
    let past_right = x - rect.right();
    let above_top = rect.top() - y;
    let below_bottom = y - rect.bottom();
    let horizontal = before_left.max(past_right).max(0.0);
    let vertical = above_top.max(below_bottom).max(0.0);
    horizontal.hypot(vertical)
}

/// The angle of the pointer round the box's centre. Conic gradients start
/// at the top and turn clockwise, so it is measured the same way.
fn pointer_angle_of(rect: &DomRect, x: f64, y: f64) -> f64 {
    let centre_x = rect.left() + rect.width() / 2.0;
    let centre_y = rect.top() + rect.height() / 2.0;
    let delta_x = x - centre_x;
    let delta_y = y - centre_y;
    let radians = delta_y.atan2(delta_x);
    radians.to_degrees() + 90.0
}

/// The turn nearest `previous` that points where `target` does, so the
/// light never goes the long way round.
fn continuous_angle_of(target: f64, previous: f64) -> f64 {
    let difference = target - previous;
    let turns = (difference / 360.0).round();
    let wrapped = difference - turns * 360.0;
    previous + wrapped
}

/// The wash's opacity: without a transition until the pointer first comes
/// in, as the server draws it.
fn wash_look_of(is_inside: Option<bool>) -> &'static str {
    match is_inside {
        None => "opacity:0",
        Some(true) => WASH_IN,
        Some(false) => WASH_OUT,
    }
}

/// A card whose border lights up on the side the mouse comes from, as soon
/// as it is near, and whose inside lights up under it. Under reduced motion
/// the lights stay right with the mouse, without the springs.
#[component]
pub fn MagicCard(
    /// The colour of the lights.
    #[prop(optional)]
    tint: MagicCardTint,
    /// How near the mouse must come for the border to light up, in pixels.
    #[prop(default = 120.0)]
    proximity: f64,
    /// Half of the angle the border's light covers, in degrees.
    #[prop(default = 70.0)]
    spread: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let card = NodeRef::<Div>::new();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let angle = use_spring_follow(0.0, ANGLE_SPRING);
    let strength = use_spring_follow(0.0, STRENGTH_SPRING);
    // Where the springs are heading.
    let raw_angle = StoredValue::new(0.0_f64);
    let raw_strength = StoredValue::new(0.0_f64);
    let place = RwSignal::new((0.0_f64, 0.0_f64));
    let is_inside = RwSignal::new(None::<bool>);
    let is_near = RwSignal::new(false);
    let pointer = StoredValue::new((0.0_f64, 0.0_f64));
    let has_frame = StoredValue::new(false);
    let set_strength = move |next: f64| {
        raw_strength.set_value(next);
        if prefers_reduced_motion.get_untracked() {
            strength.jump(next);
            return;
        }
        strength.aim(next);
    };
    let set_inside = move |next: bool| {
        let was_inside = is_inside.get_untracked().unwrap_or(false);
        if next != was_inside {
            is_inside.set(Some(next));
        }
    };
    let update = move || {
        // The card may have gone since the frame was asked for.
        let Some(is_still_near) = is_near.try_get_untracked() else {
            return;
        };
        has_frame.set_value(false);
        let Some(card) = card.get_untracked() else {
            return;
        };
        if !is_still_near {
            return;
        }
        let (pointer_x, pointer_y) = pointer.get_value();
        let rect = card.get_bounding_client_rect();
        let distance = distance_outside(&rect, pointer_x, pointer_y);
        let nearness = 1.0 - distance / proximity;
        let start_angle = pointer_angle_of(&rect, pointer_x, pointer_y) - spread;
        let next_angle = continuous_angle_of(start_angle, raw_angle.get_value());
        let was_dark = raw_strength.get_value() == 0.0;
        let should_jump = was_dark || prefers_reduced_motion.get_untracked();
        raw_angle.set_value(next_angle);
        if should_jump {
            angle.jump(next_angle);
        } else {
            angle.aim(next_angle);
        }
        set_strength(nearness.clamp(0.0, 1.0));
        place.set((pointer_x - rect.left(), pointer_y - rect.top()));
        set_inside(distance == 0.0);
    };
    let fade = move || {
        set_strength(0.0);
        set_inside(false);
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(card) = card.get() else {
            return;
        };
        observe_screen(&card, proximity, move |next| {
            if next != is_near.get_untracked() {
                is_near.set(next);
            }
        });
    });
    // The page is listened to only while the card is on screen or about to
    // be.
    Effect::new(move |_| {
        if !is_near.get() {
            fade();
            return;
        }
        listen(&window(), "pointermove", move |event: PointerEvent| {
            if event.pointer_type() != "mouse" {
                return;
            }
            let x = f64::from(event.client_x());
            let y = f64::from(event.client_y());
            pointer.set_value((x, y));
            if has_frame.get_value() {
                return;
            }
            has_frame.set_value(true);
            request_animation_frame(update);
        });
        if let Some(page) = document().document_element() {
            listen(&page, "pointerleave", move |_: PointerEvent| fade());
        }
    });
    let wash_style = move || {
        let (x, y) = place.get();
        let color = tint.wash();
        let look = wash_look_of(is_inside.get());
        format!(
            "background:radial-gradient({WASH_RADIUS}px circle at {x}px {y}px, {color}, transparent);{look}"
        )
    };
    let rim_style = move || {
        let from = angle.get();
        let opacity = strength.get();
        let color = tint.rim();
        let spread_end = spread * 2.0;
        format!(
            "{RIM_SHAPE};background:conic-gradient(from {from}deg at 50% 50%, transparent 0deg, {color} {spread}deg, transparent {spread_end}deg);opacity:{opacity}"
        )
    };
    let card_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CARD_CLASS, &caller_class])
    };

    view! {
        <div node_ref=card class=card_class>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 rounded-[inherit]"
                style=wash_style
            ></span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute rounded-[inherit]"
                style=rim_style
            ></span>
            <div class="relative">{children()}</div>
        </div>
    }
}
