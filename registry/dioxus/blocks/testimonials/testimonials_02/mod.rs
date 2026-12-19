pub mod carousel_controls;
pub mod data;
pub mod quote_slide;
pub mod use_slide_clock;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::QuoteIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::carousel_controls::{CarouselControls, tab_id_of};
use self::data::{SECTION, SLIDES};
use self::quote_slide::QuoteSlide;
use self::use_slide_clock::use_slide_clock;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Forward,
    Back,
}

/// `Auto` turns unless the system asks for reduced motion; a person's Play or Pause decides from
/// then on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rotation {
    Auto,
    On,
    Off,
}

const SLIDE_MS: f64 = 7000.0;

const TRAVEL_PX: f64 = 24.0;

const BLURRED: f64 = 4.0;

const ENTER: Transition = Transition::tween(0.4, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    x: Some(0.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const PLAYING_LINE: &str = "Quotes play again, a new one every 7 seconds";

const STAGE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] rounded-2xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-10";

/// What the stage script says when the stage comes in or out of view.
const VIEW: &str = "view";

/// Follows the stage, the parent of the panel whose id it receives, in and out of view as motion's
/// `useInView` with `amount: 0.3` reads it, and the keyboard focus in and out of the section. It
/// sends `["view", isInView]` and `["focus", isHeld]` until it receives anything. It runs in the
/// page, since Dioxus desktop and mobile run Rust outside the webview.
const WATCH_STAGE: &str = r#"
const panelId = await dioxus.recv();
const panel = document.getElementById(panelId);
const stage = panel?.parentElement;
const section = panel?.closest("section");
let isInView = false;
const follow = (entries) => {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  if (latest.isIntersecting === isInView) {
    return;
  }
  isInView = latest.isIntersecting;
  dioxus.send(["view", isInView]);
};
const holdOnKeyboardFocus = (event) => {
  const isKeyboardFocus = event.target.matches(":focus-visible");
  if (isKeyboardFocus) {
    dioxus.send(["focus", true]);
  }
};
const releaseWhenFocusLeaves = (event) => {
  const next = event.relatedTarget;
  const staysInside = next !== null && section.contains(next);
  if (!staysInside) {
    dioxus.send(["focus", false]);
  }
};
const observer = new IntersectionObserver(follow, { threshold: 0.3 });
if (stage) {
  observer.observe(stage);
}
section?.addEventListener("focusin", holdOnKeyboardFocus);
section?.addEventListener("focusout", releaseWhenFocusLeaves);
await dioxus.recv();
observer.disconnect();
section?.removeEventListener("focusin", holdOnKeyboardFocus);
section?.removeEventListener("focusout", releaseWhenFocusLeaves);
"#;

fn sign_of(direction: Direction) -> f64 {
    match direction {
        Direction::Forward => 1.0,
        Direction::Back => -1.0,
    }
}

fn blurred_at(x: f64) -> Target {
    Target {
        opacity: Some(0.0),
        x: Some(x),
        blur: Some(BLURRED),
        ..Target::NONE
    }
}

/// The new quote comes from the side it travels from, and the old one leaves on the other.
fn slide_motion_of(direction: Direction) -> PresenceMotion {
    let sign = sign_of(direction);
    let entering_x = sign * TRAVEL_PX;
    let leaving_x = -entering_x;
    PresenceMotion {
        initial: blurred_at(entering_x),
        animate: SHOWN,
        exit: blurred_at(leaving_x),
        transition: ENTER,
        delay: 0.0,
        exit_transition: EXIT,
        exit_delay: 0.0,
    }
}

fn motion_of(should_reduce_motion: bool, direction: Direction) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    slide_motion_of(direction)
}

fn is_rotation_on(rotation: Rotation, should_reduce_motion: bool) -> bool {
    if rotation == Rotation::Auto {
        return !should_reduce_motion;
    }
    rotation == Rotation::On
}

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % SLIDES.len()
}

fn index_before(index: usize) -> usize {
    let shifted = index + SLIDES.len();
    let previous = shifted - 1;
    previous % SLIDES.len()
}

fn direction_between(from: usize, to: usize) -> Direction {
    if to < from {
        return Direction::Back;
    }
    Direction::Forward
}

fn spoken_slide_of(index: usize) -> String {
    let person = &SLIDES[index].person;
    let position = index + 1;
    let count = SLIDES.len();
    format!(
        "Quote {position} of {count}, {}, {} at {}",
        person.name, person.role, person.company
    )
}

/// Keeps what the stage script reports.
async fn follow_stage(
    mut script: Eval,
    mut is_in_view: Signal<bool>,
    mut is_focus_held: Signal<bool>,
) {
    loop {
        let received = script.recv::<(String, bool)>().await;
        let Ok((kind, value)) = received else {
            return;
        };
        if kind == VIEW {
            is_in_view.set(value);
            continue;
        }
        is_focus_held.set(value);
    }
}

/// Tells the stage script to stop following.
fn stop_watching(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// One quote of the stage, sliding in and out of its place.
#[component]
fn SlideLayer(index: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            QuoteSlide { slide: &SLIDES[index] }
        }
    }
}

/// A carousel of customer quotes that turns on its own while on screen: the bar of the current
/// quote fills with the time it has left, a hover or the keyboard holds it, and Play or Pause, the
/// arrows and the dots take over.
#[component]
pub fn Testimonials02() -> Element {
    let mut active_index = use_signal(|| 0_usize);
    let mut direction = use_signal(|| Direction::Forward);
    let mut rotation = use_signal(|| Rotation::Auto);
    let mut is_hovered = use_signal(|| false);
    let mut is_focus_held = use_signal(|| false);
    let mut message = use_signal(String::new);
    let is_in_view = use_signal(|| false);
    let id_base = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_tab_visible = use_document_visible();
    let is_rotating = is_rotation_on(rotation(), should_reduce_motion());
    let is_on_screen = is_in_view() && is_tab_visible();
    let is_held = is_hovered() || is_focus_held();
    let can_turn = is_rotating && is_on_screen;
    let is_clock_running = can_turn && !is_held;
    let index = active_index();
    let active_slide = &SLIDES[index];
    let panel_id = format!("{id_base}-panel");
    let active_tab_id = tab_id_of(&id_base, active_slide.id);
    let motion = motion_of(should_reduce_motion(), direction());
    let layers = use_presence_list(&[index], |index: &usize| *index, PresenceMode::Sync);
    let layer_rows = layers.rows();

    let mut stage_script = use_hook(|| CopyValue::new(None::<Eval>));
    let watched_panel = panel_id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let script = document::eval(WATCH_STAGE);
        let _ = script.send(watched_panel.clone());
        spawn(follow_stage(script, is_in_view, is_focus_held));
        stage_script.set(Some(script));
    });
    use_drop(move || stop_watching(stage_script));

    let mut show = move |index: usize, next_direction: Direction| {
        direction.set(next_direction);
        active_index.set(index);
    };
    let turn = use_callback(move |_: ()| {
        let next = index_after(active_index());
        show(next, Direction::Forward);
    });
    use_slide_clock(
        active_tab_id.clone(),
        is_rotating,
        is_clock_running,
        SLIDE_MS,
        turn,
    );
    let mut show_by_person = move |index: usize, next_direction: Direction| {
        rotation.set(Rotation::Off);
        show(index, next_direction);
        message.set(spoken_slide_of(index));
    };
    let show_previous = move |_: ()| {
        let previous = index_before(active_index());
        show_by_person(previous, Direction::Back);
    };
    let show_next = move |_: ()| {
        let next = index_after(active_index());
        show_by_person(next, Direction::Forward);
    };
    let pick = move |slide_id: String| {
        let found = SLIDES.iter().position(|slide| slide.id == slide_id);
        let Some(index) = found else {
            return;
        };
        let current = active_index();
        if index == current {
            return;
        }
        show_by_person(index, direction_between(current, index));
    };
    // Play while the keyboard is inside would otherwise wait for the focus to leave.
    let toggle_rotation = move |_: ()| {
        if is_rotating {
            rotation.set(Rotation::Off);
            message.set("Quotes paused".to_string());
            return;
        }
        rotation.set(Rotation::On);
        is_focus_held.set(false);
        message.set(PLAYING_LINE.to_string());
    };
    let hold_under_pointer = move |event: PointerEvent| {
        if event.pointer_type() == "mouse" {
            is_hovered.set(true);
        }
    };

    rsx! {
        section {
            "aria-roledescription": "carousel",
            aria_label: "Sample quotes from Fieldnote customers",
            class: "@container",
            div { class: "mx-auto flex max-w-4xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex max-w-2xl flex-col gap-3",
                    p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                        QuoteIcon { class: "size-4" }
                        "{SECTION.label}"
                    }
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.lead}" }
                }
                div { class: "flex flex-col gap-4",
                    div {
                        onpointerenter: hold_under_pointer,
                        onpointerleave: move |_| is_hovered.set(false),
                        onpointerdown: move |_| rotation.set(Rotation::Off),
                        class: STAGE,
                        div {
                            id: "{panel_id}",
                            role: "tabpanel",
                            "aria-roledescription": "slide",
                            aria_labelledby: "{active_tab_id}",
                            class: "grid *:col-start-1 *:row-start-1",
                            for slide in SLIDES.iter() {
                                div {
                                    key: "{slide.id}",
                                    aria_hidden: "true",
                                    class: "invisible",
                                    QuoteSlide { slide }
                                }
                            }
                            for row in layer_rows {
                                SlideLayer {
                                    key: "layer-{row.key}",
                                    index: row.item,
                                    presence: row.presence,
                                    motion,
                                }
                            }
                        }
                    }
                    div { class: "flex flex-wrap items-center justify-between gap-3",
                        CarouselControls {
                            active_id: active_slide.id,
                            is_rotating,
                            tab_id_base: id_base.clone(),
                            panel_id: panel_id.clone(),
                            on_pick: pick,
                            on_previous: show_previous,
                            on_next: show_next,
                            on_toggle_rotation: toggle_rotation,
                        }
                        Badge { variant: BadgeVariant::Secondary, "Sample quotes" }
                    }
                }
            }
            LiveRegion { message: "{message()}" }
        }
    }
}
