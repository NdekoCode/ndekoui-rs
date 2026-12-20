use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, HtmlElement, PointerEvent};
use ndekoui_leptos::cn;

use super::parts::animate::{animate, cancel_all, elements_in};
use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

const DEFAULT_STRIPS: usize = 8;

/// Neighbouring strips overlap by this much, so no hairline of background
/// shows between them.
const SEAM_PX: f64 = 0.4;

/// Room on each side of a strip, so a shifted strip keeps its letters.
const SIDE_ROOM: &str = "-12%";

/// How far, in em, the strips next to the cut slide apart.
const CUT_EM: f64 = 0.12;

/// The outer strips reach past the line box, for accents and descenders.
const OUTER_ROOM: &str = "-0.35em";

/// How far from the cut, as a share of the height, a strip still slides.
const CUT_REACH: f64 = 0.42;

const ASSEMBLE_MS: f64 = 1050.0;

const ASSEMBLE_STAGGER_MS: f64 = 45.0;

const LEAVE_SHARE: f64 = 40.0;

const ENTER_SHARE: f64 = 64.0;

/// The point of the assembly where a strip that left comes back in from
/// the other side.
const TURN_OFFSET: f64 = 0.26;

const LEAVE_EASING: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

const ENTER_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const TOUCH: &str = "touch";

const ROOT_CLASS: &str = "relative -mx-[0.15em] inline-block overflow-x-clip px-[0.15em]";

const SHIFT_CLASS: &str = "block transition-transform duration-[450ms] ease-(--ease-out-strong)";

/// `Math.round`: a half goes up, toward positive infinity.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// `Math.sign`: zero for zero, where Rust's `signum` gives one.
fn sign_of(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value.signum()
}

/// JavaScript prints minus zero as "0", Rust as "-0".
fn without_minus_zero(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value
}

fn percent_of(share: f64) -> f64 {
    let scaled = share * 10000.0;
    let hundredths = js_round(scaled);
    hundredths / 100.0
}

fn band_edge_of(bands_before: usize, count: usize) -> String {
    if bands_before == 0 {
        return OUTER_ROOM.to_string();
    }
    let ratio = bands_before as f64 / count as f64;
    let share = percent_of(ratio);
    format!("calc({share}% - {SEAM_PX}px)")
}

fn band_of(index: usize, count: usize) -> String {
    let top = band_edge_of(index, count);
    let bands_below = count - 1 - index;
    let bottom = band_edge_of(bands_below, count);
    format!("clip-path:inset({top} {SIDE_ROOM} {bottom} {SIDE_ROOM})")
}

/// Even strips leave to the right, odd ones to the left.
fn travel_of(index: usize) -> f64 {
    if index.is_multiple_of(2) {
        return 1.0;
    }
    -1.0
}

fn assemble_keyframes_of(index: usize) -> String {
    let travel = travel_of(index);
    let leave_to = travel * LEAVE_SHARE;
    let enter_from = -travel * ENTER_SHARE;
    format!(
        "[{{\"offset\":0,\"transform\":\"translateX(0%)\",\"opacity\":1,\"easing\":\"{LEAVE_EASING}\"}},{{\"offset\":{TURN_OFFSET},\"transform\":\"translateX({leave_to}%)\",\"opacity\":0}},{{\"offset\":{TURN_OFFSET},\"transform\":\"translateX({enter_from}%)\",\"opacity\":0,\"easing\":\"{ENTER_EASING}\"}},{{\"offset\":1,\"transform\":\"translateX(0%)\",\"opacity\":1}}]"
    )
}

/// How far the strip at `index` slides away from a cut at `cut`, a share
/// of the height: the nearer the cut, the further.
fn shift_of(index: usize, count: usize, cut: Option<f64>) -> String {
    let Some(cut) = cut else {
        return "translateX(0em)".to_string();
    };
    let centre = (index as f64 + 0.5) / count as f64;
    let from_cut = centre - cut;
    let reach = from_cut.abs() / CUT_REACH;
    let nearness = (1.0 - reach).max(0.0);
    let pull = nearness * nearness;
    let side = sign_of(from_cut);
    let shift = side * CUT_EM * pull;
    let thousandths = js_round(shift * 1000.0);
    let rounded = without_minus_zero(thousandths / 1000.0);
    format!("translateX({rounded}em)")
}

fn set_transform(element: &Element, transform: &str) {
    let Some(element) = element.dyn_ref::<HtmlElement>() else {
        return;
    };
    let style = HtmlElement::style(element);
    let _ = style.set_property("transform", transform);
}

/// The share of the element's height the pointer is at, from its top.
fn share_at(event: &PointerEvent) -> Option<f64> {
    let target = event.current_target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let rect = element.get_bounding_client_rect();
    let height = rect.height();
    if height == 0.0 {
        return None;
    }
    let pointer_y = f64::from(event.client_y());
    let offset = pointer_y - rect.top();
    Some(offset / height)
}

/// What the slices do when told: wired by [`SliceText`] once it renders.
#[derive(Clone, Copy)]
struct SliceActions {
    assemble: Callback<()>,
    cut_at: Callback<Option<f64>>,
}

/// Drives a [`SliceText`] from outside, as a demonstration does: hand it
/// to the text's `handle`.
#[derive(Clone, Copy)]
pub struct SliceTextHandle {
    actions: StoredValue<Option<SliceActions>>,
}

impl Default for SliceTextHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl SliceTextHandle {
    pub fn new() -> Self {
        let actions = StoredValue::new(None);
        Self { actions }
    }

    /// The strips fly apart and settle back into the word.
    pub fn assemble(&self) {
        let actions = self.actions.get_value();
        if let Some(actions) = actions {
            actions.assemble.run(());
        }
    }

    /// Cuts the word at `share` of its height: the strips near the cut
    /// slide apart.
    pub fn cut_at(&self, share: f64) {
        let actions = self.actions.get_value();
        if let Some(actions) = actions {
            actions.cut_at.run(Some(share));
        }
    }

    /// Closes the cut.
    pub fn mend(&self) {
        let actions = self.actions.get_value();
        if let Some(actions) = actions {
            actions.cut_at.run(None);
        }
    }

    fn connect(&self, actions: SliceActions) {
        self.actions.set_value(Some(actions));
    }
}

/// A word drawn in horizontal strips. Under the pointer the strips near it
/// slide apart, as if the word were cut there, and they close when the
/// pointer leaves; the strips can also fly apart and settle back into the
/// word. The real text sits underneath, so it reads and selects as one
/// word. Under reduced motion it stays whole.
#[component]
fn SliceText(
    text: &'static str,
    /// How many strips the word is cut into.
    #[prop(default = DEFAULT_STRIPS)]
    strips: usize,
    #[prop(optional)] handle: Option<SliceTextHandle>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let seen = use_play_while_seen::<Span>();
    let node_ref = seen.node_ref;
    let is_playing = seen.is_playing;
    let is_still = seen.is_still;
    let assembling = StoredValue::new_local(Vec::<JsValue>::new());
    let pending_cut = StoredValue::new(None::<f64>);
    let frame = StoredValue::new_local(None::<AnimationFrameRequestHandle>);
    let count = strips.max(1);
    let stop_assembling = move || {
        let stopped = assembling.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if is_playing.get() {
            return;
        }
        stop_assembling();
    });
    on_cleanup(move || {
        let waiting = frame.try_update_value(Option::take);
        if let Some(Some(waiting)) = waiting {
            waiting.cancel();
        }
        stop_assembling();
    });
    let apply_cut = move || {
        frame.set_value(None);
        let Some(root) = node_ref.get_untracked() else {
            return;
        };
        let cut = pending_cut.get_value();
        let shifts = elements_in(&root, "[data-strip-shift]");
        let shift_count = shifts.len();
        for (index, element) in shifts.iter().enumerate() {
            let transform = shift_of(index, shift_count, cut);
            set_transform(element, &transform);
        }
    };
    let cut_at = move |share: Option<f64>| {
        if is_still.get_untracked() {
            return;
        }
        pending_cut.set_value(share);
        let is_waiting = frame.with_value(Option::is_some);
        if is_waiting {
            return;
        }
        let requested = request_animation_frame_with_handle(apply_cut);
        frame.set_value(requested.ok());
    };
    let assemble = move || {
        let Some(root) = node_ref.get_untracked() else {
            return;
        };
        if is_still.get_untracked() {
            return;
        }
        stop_assembling();
        let mut started = Vec::new();
        for (index, band) in elements_in(&root, "[data-strip]").iter().enumerate() {
            let keyframes = assemble_keyframes_of(index);
            let delay = index as f64 * ASSEMBLE_STAGGER_MS;
            let options = format!("{{\"duration\":{ASSEMBLE_MS},\"delay\":{delay}}}");
            if let Some(animation) = animate(band, &keyframes, &options, false) {
                started.push(animation);
            }
        }
        assembling.set_value(started);
    };
    if let Some(handle) = handle {
        let actions = SliceActions {
            assemble: Callback::new(move |()| assemble()),
            cut_at: Callback::new(cut_at),
        };
        handle.connect(actions);
    }
    let cut_from_pointer = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        let Some(share) = share_at(&event) else {
            return;
        };
        cut_at(Some(share));
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let bands = (0..count)
        .map(|index| {
            view! {
                <span data-strip="" style=band_of(index, count) class="absolute inset-0">
                    <span data-strip-shift="" class=SHIFT_CLASS>
                        {text}
                    </span>
                </span>
            }
        })
        .collect_view();
    view! {
        <span
            node_ref=node_ref
            on:pointermove=cut_from_pointer
            on:pointerleave=move |_| cut_at(None)
            class=root_class
        >
            <span class="selection:bg-primary/20 text-transparent selection:text-transparent forced-colors:text-[color:CanvasText]">
                {text}
            </span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-x-[0.15em] inset-y-0 select-none forced-colors:hidden"
            >
                {bands}
            </span>
        </span>
    }
}

/// Where the demonstration cuts the word, top to bottom.
const SWEEP: [f64; 6] = [0.18, 0.3, 0.42, 0.54, 0.66, 0.78];

const SWEEP_STEP_MS: f64 = 130.0;

fn demo_steps(slice: SliceTextHandle) -> Vec<AutoplayStep> {
    let mut steps = vec![
        AutoplayStep::new(1400.0, move || slice.assemble()),
        AutoplayStep::new(2200.0, move || slice.cut_at(0.06)),
    ];
    for share in SWEEP {
        let step = AutoplayStep::new(SWEEP_STEP_MS, move || slice.cut_at(share));
        steps.push(step);
    }
    steps.push(AutoplayStep::new(520.0, move || slice.mend()));
    steps
}

/// A word cut in strips that slide apart under the pointer. While nobody
/// takes over, the strips assemble, then a cut sweeps down the word.
#[component]
pub fn TextEffect02() -> impl IntoView {
    let slice = SliceTextHandle::new();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(move || slice.mend())
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(demo_steps(slice), options);
    let is_autoplaying = autoplay.is_autoplaying;
    let is_demo_stopped = Memo::new(move |_| {
        let is_idle = !is_autoplaying.get();
        let is_free = !is_hovered.get();
        is_idle && is_free
    });
    Effect::new(move |_| {
        if is_demo_stopped.get() {
            slice.mend();
        }
    });
    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container flex w-full max-w-[34rem] justify-center"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <p class="text-[length:clamp(3.5rem,20cqw,7rem)] leading-none font-semibold">
                <SliceText handle=slice text="Sharp" />
            </p>
        </div>
    }
}
