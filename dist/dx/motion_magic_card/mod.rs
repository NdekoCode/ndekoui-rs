use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{SpringOptions, use_page_script, use_spring_follow};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// Says where the card and the mouse are, once a frame at most, while the
/// card is on screen or about to be, and nothing once the mouse has left
/// the page or the card has left the screen.
const FOLLOW: &str = r#"
let isNear = false;
let frame = 0;
let pointerX = 0;
let pointerY = 0;
function update() {
  frame = 0;
  if (!isNear) {
    return;
  }
  const { left, top, width, height } = element.getBoundingClientRect();
  dioxus.send([left, top, width, height, pointerX, pointerY]);
}
function follow(event) {
  if (!isNear || event.pointerType !== 'mouse') {
    return;
  }
  pointerX = event.clientX;
  pointerY = event.clientY;
  if (!frame) {
    frame = requestAnimationFrame(update);
  }
}
function fade() {
  dioxus.send(null);
}
const observer = new IntersectionObserver(
  (entries) => {
    isNear = entries.at(-1).isIntersecting;
    if (!isNear) {
      fade();
    }
  },
  { rootMargin: '__PROXIMITY__px' }
);
observer.observe(element);
onClose(() => observer.disconnect());
onClose(() => cancelAnimationFrame(frame));
listen(window, 'pointermove', follow);
listen(document.documentElement, 'pointerleave', fade);
"#;

/// The box of the card, then the place of the mouse, in the window.
type Report = Option<(f64, f64, f64, f64, f64, f64)>;

/// The box of the card in the window.
struct CardRect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// How far the pointer is from the box: 0 inside it.
fn distance_outside(rect: &CardRect, x: f64, y: f64) -> f64 {
    let before_left = rect.left - x;
    let past_right = x - (rect.left + rect.width);
    let above_top = rect.top - y;
    let below_bottom = y - (rect.top + rect.height);
    let horizontal = before_left.max(past_right).max(0.0);
    let vertical = above_top.max(below_bottom).max(0.0);
    horizontal.hypot(vertical)
}

/// The angle of the pointer round the box's centre. Conic gradients start
/// at the top and turn clockwise, so it is measured the same way.
fn pointer_angle_of(rect: &CardRect, x: f64, y: f64) -> f64 {
    let centre_x = rect.left + rect.width / 2.0;
    let centre_y = rect.top + rect.height / 2.0;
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
    #[props(default)]
    tint: MagicCardTint,
    /// How near the mouse must come for the border to light up, in pixels.
    #[props(default = 120.0)]
    proximity: f64,
    /// Half of the angle the border's light covers, in degrees.
    #[props(default = 70.0)]
    spread: f64,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let angle = use_spring_follow(0.0, ANGLE_SPRING);
    let strength = use_spring_follow(0.0, STRENGTH_SPRING);
    // Where the springs are heading.
    let mut raw_angle = use_hook(|| CopyValue::new(0.0_f64));
    let mut raw_strength = use_hook(|| CopyValue::new(0.0_f64));
    let mut place = use_signal(|| (0.0_f64, 0.0_f64));
    let mut is_inside = use_signal(|| None::<bool>);
    let mut set_strength = move |next: f64| {
        raw_strength.set(next);
        if *prefers_reduced_motion.peek() {
            strength.jump(next);
            return;
        }
        strength.aim(next);
    };
    let mut set_inside = move |next: bool| {
        let known = *is_inside.peek();
        let was_inside = known.unwrap_or(false);
        if next != was_inside {
            is_inside.set(Some(next));
        }
    };
    let source = FOLLOW.replace("__PROXIMITY__", &proximity.to_string());
    let page = use_page_script(&source, move |report: Report| {
        let Some((left, top, width, height, pointer_x, pointer_y)) = report else {
            set_strength(0.0);
            set_inside(false);
            return;
        };
        let rect = CardRect {
            left,
            top,
            width,
            height,
        };
        let distance = distance_outside(&rect, pointer_x, pointer_y);
        let nearness = 1.0 - distance / proximity;
        let start_angle = pointer_angle_of(&rect, pointer_x, pointer_y) - spread;
        let previous_angle = *raw_angle.peek();
        let next_angle = continuous_angle_of(start_angle, previous_angle);
        let was_dark = *raw_strength.peek() == 0.0;
        let should_jump = was_dark || *prefers_reduced_motion.peek();
        raw_angle.set(next_angle);
        if should_jump {
            angle.jump(next_angle);
        } else {
            angle.aim(next_angle);
        }
        set_strength(nearness.clamp(0.0, 1.0));
        place.set((pointer_x - left, pointer_y - top));
        set_inside(distance == 0.0);
    });
    let (x, y) = place();
    let wash = tint.wash();
    let wash_look = wash_look_of(is_inside());
    let rim = tint.rim();
    let from = angle.get();
    let opacity = strength.get();
    let spread_end = spread * 2.0;
    let caller_class = class.unwrap_or_default();
    let card_class = cn(&[CARD_CLASS, &caller_class]);

    rsx! {
        div {
            class: card_class,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            span {
                "aria-hidden": "true",
                class: "pointer-events-none absolute inset-0 rounded-[inherit]",
                style: "background:radial-gradient({WASH_RADIUS}px circle at {x}px {y}px, {wash}, transparent);{wash_look}",
            }
            span {
                "aria-hidden": "true",
                class: "pointer-events-none absolute rounded-[inherit]",
                style: "{RIM_SHAPE};background:conic-gradient(from {from}deg at 50% 50%, transparent 0deg, {rim} {spread}deg, transparent {spread_end}deg);opacity:{opacity}",
            }
            div { class: "relative", {children} }
        }
    }
}
