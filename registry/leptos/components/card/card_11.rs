use leptos::ev::{FocusEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::motion::{SpringOptions, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::lib::seeded::hash_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::people::MEI;
use super::parts::pressed_shape::pressed_shape_of;
use super::parts::sample_note::SampleNote;
use super::parts::ticket::{TearDirection, TearLine, ticket_mask_of, ticket_outline_filter};
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::use_hover;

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

const FOCUS_VISIBLE: &str = ":focus-visible";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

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

fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// The pass glides to its lean on the tilt spring, from wherever it stands
/// now: the new animation starts from what the earlier ones show.
fn lean(element: &HtmlElement, across: f64, down: f64) {
    let transform = tilt_transform_of(across, down);
    let keyframe = Object::new();
    let transform_value = JsValue::from_str(&transform);
    set_value(&keyframe, "transform", &transform_value);
    let keyframes = Array::of1(&keyframe);
    let timing = TILT_SPRING.css_timing();
    let duration = TILT_SPRING.milliseconds();
    let options = Object::new();
    let duration_value = JsValue::from_f64(duration);
    set_value(&options, "duration", &duration_value);
    let easing_value = JsValue::from_str(&timing.easing);
    set_value(&options, "easing", &easing_value);
    let fill_value = JsValue::from_str("forwards");
    set_value(&options, "fill", &fill_value);
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

/// Leans the pass or sends the light across from outside, for a
/// demonstration, as the pass's own pointer does.
#[derive(Clone, Copy)]
pub struct PassCardHandle {
    node: NodeRef<html::Button>,
    shine_count: RwSignal<u32>,
    should_reduce_motion: Signal<bool>,
}

impl PassCardHandle {
    /// Leans the pass towards a point of its face: -0.5 is the left or top
    /// edge, 0.5 the right or bottom one.
    pub fn tilt_to(&self, across: f64, down: f64) {
        let should_reduce_motion = self.should_reduce_motion.get_untracked();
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
        self.shine_count.update(|count| *count += 1);
    }

    fn lean(&self, across: f64, down: f64) {
        let Some(button) = self.node.get_untracked() else {
            return;
        };
        lean(&button, across, down);
    }
}

/// A handle for a pass, to hand to `PassCard`.
fn use_pass_card_handle() -> PassCardHandle {
    let node = NodeRef::new();
    let shine_count = RwSignal::new(0);
    let should_reduce_motion = use_prefers_reduced_motion();
    PassCardHandle {
        node,
        shine_count,
        should_reduce_motion,
    }
}

#[component]
fn CodePattern(reference: &'static str) -> impl IntoView {
    let cells = move || {
        (0..PATTERN_CELL_COUNT)
            .map(|cell| {
                let is_on = is_inked(reference, cell);
                let classes = cn(&["rounded-[1px]", ink_of(is_on)]);
                view! { <span class=classes></span> }
            })
            .collect_view()
    };
    view! {
        <span aria-hidden="true" class="grid size-[3.25rem] grid-cols-9 gap-px">
            {cells}
        </span>
    }
}

#[component]
fn PassField(label: &'static str, value: &'static str) -> impl IntoView {
    let label_class = cn(&["text-xs", QUIET_INK]);
    view! {
        <span class="flex min-w-0 flex-col">
            <span class=label_class>{label}</span>
            <span class="truncate text-[13px] font-medium tabular-nums">{value}</span>
        </span>
    }
}

#[component]
fn StatusChip(#[prop(into)] is_used: Signal<bool>) -> impl IntoView {
    let swap_key = Signal::derive(move || is_used.get().to_string());
    view! {
        <Swap swap_key=swap_key>
            <Show when=move || is_used.get()>
                <Badge variant=BadgeVariant::Success>
                    <CheckIcon />
                    "Checked in"
                </Badge>
            </Show>
            <Show when=move || !is_used.get()>
                <Badge variant=BadgeVariant::Outline>"Valid"</Badge>
            </Show>
        </Swap>
    }
}

/// An event pass with a stub that tears away when the holder checks in. It
/// leans towards the pointer and catches a band of light as it arrives.
#[component]
fn PassCard(
    pass: PassDetails,
    /// Whether the holder is checked in: the stub tears away from the pass.
    #[prop(into)]
    is_used: Signal<bool>,
    #[prop(into)] on_used_change: Callback<bool>,
    /// Says the pass is made up. Leave it out for a real one.
    #[prop(into, optional)]
    note: Option<String>,
    /// Leans the pass or sends the light across from outside, for a
    /// demonstration.
    #[prop(optional)]
    handle: Option<PassCardHandle>,
    /// Shows the pass held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let handle = handle.unwrap_or_else(use_pass_card_handle);
    let outline = ticket_outline_filter();
    let pass_style = format!("filter:{outline};transform:perspective({PERSPECTIVE_PX}px)");
    let label = format!(
        "Pass for {}, {}. Mark as checked in",
        pass.event, pass.holder
    );
    let shine_count = handle.shine_count;
    let shine_under_pointer = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            handle.shine();
        }
    };
    let shine_on_keyboard_focus = move |event: FocusEvent| {
        let Some(target) = event.target() else {
            return;
        };
        let Some(element) = target.dyn_ref::<Element>() else {
            return;
        };
        let matched = element.matches(FOCUS_VISIBLE);
        let is_keyboard_focus = matched.unwrap_or(false);
        if is_keyboard_focus {
            handle.shine();
        }
    };
    let follow_pointer = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        let Some(target) = event.current_target() else {
            return;
        };
        let Some(face_element) = target.dyn_ref::<Element>() else {
            return;
        };
        let face = face_element.get_bounding_client_rect();
        let has_no_width = face.width() == 0.0;
        let has_no_height = face.height() == 0.0;
        if has_no_width || has_no_height {
            return;
        }
        let client_x = f64::from(event.client_x());
        let client_y = f64::from(event.client_y());
        let from_left = client_x - face.left();
        let from_top = client_y - face.top();
        let share_across = from_left / face.width();
        let share_down = from_top / face.height();
        let across_from_centre = share_across - 0.5;
        let down_from_centre = share_down - 0.5;
        handle.tilt_to(across_from_centre, down_from_centre);
    };
    let toggle_used = move |_| {
        let next_is_used = !is_used.get_untracked();
        on_used_change.run(next_is_used);
    };
    let classes = move || {
        let pressed_shape = pressed_shape_of(is_pressed.get());
        let caller_classes = class.get().unwrap_or_default();
        cn(&[PASS, pressed_shape, &caller_classes])
    };
    let main_style = ticket_mask_of(&MAIN_NOTCHES, false);
    let stub_style = ticket_mask_of(&STUB_NOTCHES, false);
    let main_class = cn(&[MAIN, PAPER]);
    let stub_class = move || {
        let torn = torn_of(is_used.get());
        cn(&[STUB, PAPER, torn])
    };
    let venue_class = cn(&["min-w-0 text-xs", QUIET_INK]);
    let note_class = cn(&["ms-auto shrink-0", QUIET_INK]);
    let tear_holder_class = cn(&["relative", UPRIGHT]);
    let sample_note = note.map(|text| view! { <SampleNote text=text class=note_class /> });
    let sheen = move || {
        let count = shine_count.get();
        let has_shone = count > 0;
        has_shone.then(|| view! { <span aria-hidden="true" style=SHEEN_LIGHT class=SHEEN></span> })
    };
    view! {
        <button
            node_ref=handle.node
            type="button"
            aria-pressed=move || is_used.get().to_string()
            aria-label=label
            style=pass_style
            on:click=toggle_used
            on:pointerenter=shine_under_pointer
            on:pointermove=follow_pointer
            on:pointerleave=move |_| handle.rest()
            on:focus=shine_on_keyboard_focus
            class=classes
        >
            <span style=main_style class=main_class>
                <span class="flex items-center justify-between gap-2">
                    <span class=venue_class>{pass.venue}</span>
                    <StatusChip is_used=is_used />
                </span>
                <span class="text-lg leading-6 font-semibold text-balance">{pass.event}</span>
                <span class=FIELDS>
                    <PassField label="Date" value=pass.date />
                    <PassField label="Doors" value=pass.doors />
                    <PassField label="Seat" value=pass.seat />
                </span>
                <span class="flex items-center gap-2">
                    <Avatar seed=pass.holder class="size-6" />
                    <span class="min-w-0 truncate text-[13px]">{pass.holder}</span>
                    {sample_note}
                </span>
                {sheen}
            </span>
            <span aria-hidden="true" class=tear_holder_class>
                <TearLine
                    direction=TearDirection::Column
                    class="absolute inset-y-3 start-0 @max-[21rem]:hidden"
                />
                <TearLine
                    direction=TearDirection::Row
                    class="absolute inset-x-3 top-0 hidden @max-[21rem]:block"
                />
            </span>
            <span style=stub_style class=stub_class>
                <CodePattern reference=pass.reference />
                <span class="font-mono text-xs tabular-nums">{pass.reference}</span>
            </span>
        </button>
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
pub fn Card11() -> impl IntoView {
    let is_used = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let pass = use_pass_card_handle();
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let start_over = move || {
        is_used.set(false);
        pass.rest();
    };
    // Only a person's press is said: a pointer resting on the pass pauses
    // the demonstration, and that pause must stay silent.
    let check_in_from_pass = Callback::new(move |next_is_used: bool| {
        is_used.set(next_is_used);
        let message = announcement_of(next_is_used);
        announcement.set(message);
    });
    let lean_in = move || {
        pass.shine();
        pass.tilt_to(-0.36, -0.3);
    };
    let steps = vec![
        AutoplayStep::new(1300.0, lean_in),
        AutoplayStep::new(1000.0, move || pass.tilt_to(0.38, 0.26)),
        AutoplayStep::new(1000.0, move || pass.rest()),
        AutoplayStep::new(900.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_used.set(true)),
        AutoplayStep::new(2200.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_used.set(false)),
    ];
    let is_enabled = Signal::derive(move || !hover.is_hovered());
    let options = AutoplayOptions::new()
        .loop_after(1400.0)
        .on_reset(start_over)
        .enabled(is_enabled);
    let demo = use_card_demo(steps, options);
    let is_demo_stopped = move || !demo.is_autoplaying.get() && !hover.is_hovered();
    // A tilt the demonstration leaves when a person takes over settles
    // back: a keyboard has no pointer to undo it. Effects run after mount,
    // and never on the server.
    Effect::new(move |_| {
        if is_demo_stopped() {
            pass.rest();
        }
    });
    let is_pressed = Signal::derive(move || pressed.get().is_some());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div
            node_ref=demo.node_ref
            class="min-h-[10.75rem] w-full max-w-[26rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <PassCard
                pass=PASS_DETAILS
                is_used=is_used
                on_used_change=check_in_from_pass
                note="Sample pass"
                handle=pass
                is_pressed=is_pressed
            />
            <LiveRegion message=message />
        </div>
    }
}
