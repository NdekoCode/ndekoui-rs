use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::motion::{SpringOptions, Transition};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::seeded::hash_of;
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

use self::parts::people::MEI;
use self::parts::pressed_shape::pressed_shape_of;
use self::parts::sample_note::SampleNote;
use self::parts::ticket::{TearDirection, TearLine, ticket_mask_of, ticket_outline_filter};
use self::parts::use_card_demo::use_card_demo;
use self::parts::use_peek::{focus_is_visible, use_hover};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassDetails {
    pub event: &'static str,
    pub venue: &'static str,
    /// The day, the hour and the seat as they read: "Thu 3 Dec", "09:30",
    /// "C 14".
    pub date: &'static str,
    pub doors: &'static str,
    pub seat: &'static str,
    pub holder: &'static str,
    /// The number printed on the stub. The pattern above it is drawn from
    /// it and is never a working code.
    pub reference: &'static str,
}

/// A whole lean, from one edge of the face to the other, in degrees.
const TILT_SPAN_DEG: f64 = 14.0;

const PERSPECTIVE_PX: f64 = 900.0;

const TILT_SPRING: Transition = Transition::Spring(SpringOptions::physical(220.0, 28.0, 0.6));

const PATTERN_CELL_COUNT: u32 = 81;

/// Two cells in five are inked, with no corner squares: it reads as a code
/// and scans as nothing.
const INKED_OUT_OF_FIVE: u32 = 2;

/// Under 21rem the pass stands upright with its stub underneath: the notch
/// that sat at the top of the tear moves to its other end, through the
/// custom properties the two pieces set.
const MAIN_NOTCHES: [&str; 2] = ["var(--main-notch)", "right bottom"];

const STUB_NOTCHES: [&str; 2] = ["left top", "var(--stub-notch)"];

const UPRIGHT: &str = "@max-[21rem]:basis-full";

const MAIN: &str = "relative flex min-w-0 flex-1 flex-col gap-3 overflow-hidden rounded-s-xl p-4 [--main-notch:right_top] @max-[21rem]:rounded-es-none @max-[21rem]:rounded-se-xl @max-[21rem]:[--main-notch:left_bottom] @max-[21rem]:basis-full";

const FIELDS: &str =
    "grid grid-cols-3 gap-2 @max-[21rem]:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_minmax(0,1fr)]";

const PAPER: &str = "bg-[color-mix(in_oklab,var(--primary)_9%,var(--card))]";

/// The paper is tinted, and the muted text colour was measured on a plain
/// card: quiet text here is the foreground, lightened.
const QUIET_INK: &str = "text-foreground/70";

const PASS: &str = "group/pass @container relative flex w-full cursor-pointer flex-wrap text-start outline-none transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] focus-visible:ring-ring focus-visible:ring-offset-background rounded-xl focus-visible:ring-2 focus-visible:ring-offset-4";

const STUB: &str = "relative flex w-24 shrink-0 origin-top-left flex-col items-center justify-center gap-2 rounded-e-xl px-3 py-4 [--stub-notch:left_bottom] @max-[21rem]:w-full @max-[21rem]:flex-row @max-[21rem]:gap-3 @max-[21rem]:py-3 @max-[21rem]:rounded-se-none @max-[21rem]:rounded-es-xl @max-[21rem]:[--stub-notch:right_top] transition-[translate,rotate,opacity] duration-300 ease-(--ease-out-strong)";

const TORN: &str = "translate-x-2 translate-y-1.5 rotate-[5deg] opacity-80 @max-[21rem]:translate-x-0 @max-[21rem]:translate-y-2 @max-[21rem]:rotate-[3deg]";

const SHEEN: &str = "pointer-events-none absolute inset-y-0 start-0 w-1/3 -skew-x-12 [--sheen:rgb(255_255_255/0.75)] dark:[--sheen:rgb(255_255_255/0.12)] translate-x-[330%] transition-transform duration-700 ease-(--ease-in-out-strong) starting:translate-x-[-120%]";

const SHEEN_LIGHT: &str =
    "background-image:linear-gradient(90deg, transparent, var(--sheen), transparent)";

const TOUCH: &str = "touch";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// Where the scripts take the mark of the pass.
const MARK_SLOT: &str = "__MARK__";

/// Glides the pass to a lean on the tilt spring, from wherever it stands
/// now: the new animation starts from what the earlier ones show.
const LEAN: &str = r#"
const [transform, duration, easing] = await dioxus.recv();
const pass = document.querySelector(`[data-ndekoui-pass="__MARK__"]`);
if (!pass) {
  return;
}
pass.animate([{ transform }], { duration, easing, fill: "forwards" });
"#;

/// Sends where the pointer stands on the face of the pass, from its
/// centre, each time it moves: -0.5 is the left or top edge, 0.5 the right
/// or bottom one. A finger does not lean the pass.
const FOLLOW_POINTER: &str = r#"
await new Promise(requestAnimationFrame);
const pass = document.querySelector(`[data-ndekoui-pass="__MARK__"]`);
if (!pass) {
  return;
}
pass.addEventListener("pointermove", (event) => {
  if (event.pointerType === "touch") {
    return;
  }
  const face = pass.getBoundingClientRect();
  const hasNoWidth = face.width === 0;
  const hasNoHeight = face.height === 0;
  if (hasNoWidth || hasNoHeight) {
    return;
  }
  const fromLeft = event.clientX - face.left;
  const fromTop = event.clientY - face.top;
  const shareAcross = fromLeft / face.width;
  const shareDown = fromTop / face.height;
  const acrossFromCentre = shareAcross - 0.5;
  const downFromCentre = shareDown - 0.5;
  dioxus.send([acrossFromCentre, downFromCentre]);
});
await new Promise(() => {});
"#;

/// The number of the next pass, for its mark.
static NEXT_PASS: AtomicU64 = AtomicU64::new(0);

fn clamp_to_face(position: f64) -> f64 {
    position.clamp(-0.5, 0.5)
}

fn is_inked(reference: &str, cell: u32) -> bool {
    let key = format!("{reference}-{cell}");
    let seed = hash_of(&key);
    let draw = seed % 5;
    draw < INKED_OUT_OF_FIVE
}

fn ink_of(is_on: bool) -> &'static str {
    if is_on {
        return "bg-foreground/85";
    }
    ""
}

fn cell_class_of(reference: &str, cell: u32) -> String {
    let is_on = is_inked(reference, cell);
    let ink = ink_of(is_on);
    cn(&["rounded-[1px]", ink])
}

fn torn_of(is_used: bool) -> &'static str {
    if is_used {
        return TORN;
    }
    ""
}

/// The pass leaning towards a point of its face, as motion writes it.
fn tilt_transform_of(across: f64, down: f64) -> String {
    let rotate_y = across * TILT_SPAN_DEG;
    let rotate_x = -down * TILT_SPAN_DEG;
    format!("perspective({PERSPECTIVE_PX}px) rotateX({rotate_x}deg) rotateY({rotate_y}deg)")
}

/// The light passes once per shine: each one is a new element, keyed by
/// the count, so its entry plays again. None before the first.
fn sheen_key_of(shine_count: u32) -> Option<u32> {
    let has_shone = shine_count > 0;
    has_shone.then_some(shine_count)
}

fn next_pass_number() -> u64 {
    NEXT_PASS.fetch_add(1, Ordering::Relaxed)
}

/// Leans the pass or sends the light across from outside, for a
/// demonstration, as the pass's own pointer does. Write `mark()` as the
/// pass's `data-ndekoui-pass` and hand it its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct PassCardHandle {
    number: u64,
    is_mounted: Signal<bool>,
    shine_count: Signal<u32>,
    should_reduce_motion: ReadSignal<bool>,
}

impl PassCardHandle {
    /// The value of the pass's `data-ndekoui-pass` attribute. It comes once
    /// the pass has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        let value = number.to_string();
        Some(value)
    }

    /// Give it the pass's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Leans the pass towards a point of its face: -0.5 is the left or top
    /// edge, 0.5 the right or bottom one.
    pub fn tilt_to(&self, across: f64, down: f64) {
        let should_reduce_motion = *self.should_reduce_motion.peek();
        if should_reduce_motion {
            return;
        }
        let bounded_across = clamp_to_face(across);
        let bounded_down = clamp_to_face(down);
        self.lean(bounded_across, bounded_down);
    }

    /// The pass settles back flat.
    pub fn rest(&self) {
        self.lean(0.0, 0.0);
    }

    /// Sends the band of light across the pass once.
    pub fn shine(&self) {
        let mut shine_count = self.shine_count;
        *shine_count.write() += 1;
    }

    fn lean(&self, across: f64, down: f64) {
        let has_mounted = *self.is_mounted.peek();
        if !has_mounted {
            return;
        }
        let mark = self.number.to_string();
        let script = LEAN.replace(MARK_SLOT, &mark);
        let transform = tilt_transform_of(across, down);
        let timing = TILT_SPRING.css_timing();
        let duration = TILT_SPRING.milliseconds();
        let leaning = document::eval(&script);
        let _ = leaning.send((transform, duration, timing.easing));
    }
}

/// A handle for a pass, to hand to `PassCard`. Call it on every render.
fn use_pass_card_handle() -> PassCardHandle {
    let number = use_hook(next_pass_number);
    let is_mounted = use_signal(|| false);
    let shine_count = use_signal(|| 0);
    let should_reduce_motion = use_prefers_reduced_motion();
    PassCardHandle {
        number,
        is_mounted,
        shine_count,
        should_reduce_motion,
    }
}

/// Leans the pass as the pointer moves over it, until the pass goes away.
async fn follow_pointer(handle: PassCardHandle) {
    let mark = handle.number.to_string();
    let script = FOLLOW_POINTER.replace(MARK_SLOT, &mark);
    let mut following = document::eval(&script);
    while let Ok((across, down)) = following.recv::<(f64, f64)>().await {
        handle.tilt_to(across, down);
    }
}

#[component]
fn CodePattern(reference: &'static str) -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            class: "grid size-[3.25rem] grid-cols-9 gap-px",
            for cell in 0..PATTERN_CELL_COUNT {
                span { key: "{cell}", class: cell_class_of(reference, cell) }
            }
        }
    }
}

#[component]
fn PassField(label: &'static str, value: &'static str) -> Element {
    let label_class = cn(&["text-xs", QUIET_INK]);
    rsx! {
        span { class: "flex min-w-0 flex-col",
            span { class: label_class, "{label}" }
            span { class: "truncate text-[13px] font-medium tabular-nums", "{value}" }
        }
    }
}

#[component]
fn StatusChip(is_used: bool) -> Element {
    let swap_key = is_used.to_string();
    rsx! {
        Swap { swap_key,
            if is_used {
                Badge { variant: BadgeVariant::Success,
                    CheckIcon {}
                    "Checked in"
                }
            }
            if !is_used {
                Badge { variant: BadgeVariant::Outline, "Valid" }
            }
        }
    }
}

/// An event pass with a stub that tears away when the holder checks in. It
/// leans towards the pointer and catches a band of light as it arrives.
#[component]
fn PassCard(
    pass: PassDetails,
    /// Whether the holder is checked in: the stub tears away from the pass.
    is_used: bool,
    on_used_change: EventHandler<bool>,
    /// Says the pass is made up. Leave it out for a real one.
    #[props(into)]
    note: Option<String>,
    /// Leans the pass or sends the light across from outside, for a
    /// demonstration.
    handle: Option<PassCardHandle>,
    /// Shows the pass held down, for a demonstration that presses it.
    #[props(default)]
    is_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let own_handle = use_pass_card_handle();
    let handle = handle.unwrap_or(own_handle);
    let is_mounted = handle.is_mounted;
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            spawn(follow_pointer(handle));
        }
    });
    let outline = ticket_outline_filter();
    let pass_style = format!("filter:{outline};transform:perspective({PERSPECTIVE_PX}px)");
    let label = format!(
        "Pass for {}, {}. Mark as checked in",
        pass.event, pass.holder
    );
    let shine_count = handle.shine_count;
    let sheen_key = sheen_key_of(shine_count());
    let pressed_shape = pressed_shape_of(is_pressed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[PASS, pressed_shape, &caller_classes]);
    let main_style = ticket_mask_of(&MAIN_NOTCHES, false);
    let stub_style = ticket_mask_of(&STUB_NOTCHES, false);
    let main_class = cn(&[MAIN, PAPER]);
    let torn = torn_of(is_used);
    let stub_class = cn(&[STUB, PAPER, torn]);
    let venue_class = cn(&["min-w-0 text-xs", QUIET_INK]);
    let note_class = cn(&["ms-auto shrink-0", QUIET_INK]);
    let tear_holder_class = cn(&["relative", UPRIGHT]);
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_used}",
            "aria-label": label,
            style: pass_style,
            "data-ndekoui-pass": handle.mark(),
            onmounted: move |event| handle.on_mounted(event),
            onclick: move |_| on_used_change.call(!is_used),
            onpointerenter: move |event| {
                let pointer_type = event.data().pointer_type();
                let is_touch = pointer_type == TOUCH;
                if !is_touch {
                    handle.shine();
                }
            },
            onpointerleave: move |_| handle.rest(),
            onfocus: move |_| {
                spawn(async move {
                    let is_keyboard_focus = focus_is_visible().await;
                    if is_keyboard_focus {
                        handle.shine();
                    }
                });
            },
            class: classes,
            span { style: main_style, class: main_class,
                span { class: "flex items-center justify-between gap-2",
                    span { class: venue_class, "{pass.venue}" }
                    StatusChip { is_used }
                }
                span { class: "text-lg leading-6 font-semibold text-balance", "{pass.event}" }
                span { class: FIELDS,
                    PassField { label: "Date", value: pass.date }
                    PassField { label: "Doors", value: pass.doors }
                    PassField { label: "Seat", value: pass.seat }
                }
                span { class: "flex items-center gap-2",
                    Avatar { seed: pass.holder, class: "size-6" }
                    span { class: "min-w-0 truncate text-[13px]", "{pass.holder}" }
                    if let Some(text) = note {
                        SampleNote { text, class: note_class }
                    }
                }
                for count in sheen_key {
                    span {
                        key: "{count}",
                        "aria-hidden": "true",
                        style: SHEEN_LIGHT,
                        class: SHEEN,
                    }
                }
            }
            span { "aria-hidden": "true", class: tear_holder_class,
                TearLine {
                    direction: TearDirection::Column,
                    class: "absolute inset-y-3 start-0 @max-[21rem]:hidden",
                }
                TearLine {
                    direction: TearDirection::Row,
                    class: "absolute inset-x-3 top-0 hidden @max-[21rem]:block",
                }
            }
            span { style: stub_style, class: stub_class,
                CodePattern { reference: pass.reference }
                span { class: "font-mono text-xs tabular-nums", "{pass.reference}" }
            }
        }
    }
}

const PASS_DETAILS: PassDetails = PassDetails {
    event: "Design Systems Day",
    venue: "Pavilion Hall, Lisbon",
    date: "Thu 3 Dec",
    doors: "09:30",
    seat: "C 14",
    holder: MEI.name,
    reference: "A7K2 0091",
};

fn announcement_of(is_used: bool) -> String {
    if is_used {
        let holder = PASS_DETAILS.holder;
        return format!("{holder} is checked in, the stub is torn");
    }
    "The pass is valid again".to_string()
}

/// An event pass: it leans towards the pointer and catches the light, and
/// a press checks the holder in, which tears the stub away. The
/// demonstration leans it, checks in and undoes it.
#[component]
pub fn Card11() -> Element {
    let mut is_used = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let pass = use_pass_card_handle();
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(1300.0, move || {
                pass.shine();
                pass.tilt_to(-0.36, -0.3);
            }),
            AutoplayStep::new(1000.0, move || pass.tilt_to(0.38, 0.26)),
            AutoplayStep::new(1000.0, move || pass.rest()),
            AutoplayStep::new(900.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_used.set(true)),
            AutoplayStep::new(2200.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_used.set(false)),
        ],
        AutoplayOptions::new()
            .loop_after(1400.0)
            .on_reset(move || {
                is_used.set(false);
                pass.rest();
            })
            .enabled(!is_hovered),
    );
    // A tilt the demonstration leaves when a person takes over settles
    // back: a keyboard has no pointer to undo it.
    use_effect(move || {
        let is_autoplaying = demo.is_autoplaying();
        let is_pointer_on = hover.is_hovered();
        let is_demo_stopped = !is_autoplaying && !is_pointer_on;
        if is_demo_stopped {
            pass.rest();
        }
    });
    // Only a person's press is said: a pointer resting on the pass pauses
    // the demonstration, and that pause must stay silent.
    let check_in_from_pass = move |next_is_used: bool| {
        is_used.set(next_is_used);
        let message = announcement_of(next_is_used);
        announcement.set(message);
    };
    let is_pressed = pressed().is_some();
    rsx! {
        div {
            class: "min-h-[10.75rem] w-full max-w-[26rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            onpointerenter: move |event| hover.starts(&event),
            onpointerleave: move |_| hover.ends(),
            PassCard {
                pass: PASS_DETAILS,
                is_used: is_used(),
                on_used_change: check_in_from_pass,
                note: "Sample pass",
                handle: pass,
                is_pressed,
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
