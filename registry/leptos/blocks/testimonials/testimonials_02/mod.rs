pub mod carousel_controls;
pub mod data;
pub mod quote_slide;
pub mod use_slide_clock;

use leptos::ev::{FocusEvent, PointerEvent};
use leptos::html::{Div, Section, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Node};
use ndekoui_leptos::icons::QuoteIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::visibility::use_in_view;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let matches = element.matches(":focus-visible");
    matches.unwrap_or(false)
}

fn does_focus_stay_inside(event: &FocusEvent, section_ref: NodeRef<Section>) -> bool {
    let Some(next) = event.related_target() else {
        return false;
    };
    let Some(section) = section_ref.get_untracked() else {
        return false;
    };
    let next = next.dyn_ref::<Node>();
    section.contains(next)
}

/// One quote of the stage, sliding in and out of its place.
#[component]
fn SlideLayer(
    index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <QuoteSlide slide=&SLIDES[index] />
        </div>
    }
}

/// A carousel of customer quotes that turns on its own while on screen: the bar of the current
/// quote fills with the time it has left, a hover or the keyboard holds it, and Play or Pause, the
/// arrows and the dots take over.
#[component]
pub fn Testimonials02() -> impl IntoView {
    let active_index = RwSignal::new(0_usize);
    let direction = RwSignal::new(Direction::Forward);
    let rotation = RwSignal::new(Rotation::Auto);
    let is_hovered = RwSignal::new(false);
    let is_focus_held = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let section_ref = NodeRef::<Section>::new();
    let stage_ref = NodeRef::<Div>::new();
    let fill_ref = NodeRef::<Span>::new();
    let id_base = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view(stage_ref, 0.3);
    let is_tab_visible = use_document_visible();
    let is_rotating = Signal::derive(move || {
        let rotation = rotation.get();
        is_rotation_on(rotation, should_reduce_motion.get())
    });
    let is_clock_running = Signal::derive(move || {
        let is_on_screen = is_in_view.get() && is_tab_visible.get();
        let is_held = is_hovered.get() || is_focus_held.get();
        let can_turn = is_rotating.get() && is_on_screen;
        can_turn && !is_held
    });
    let active_id = Signal::derive(move || SLIDES[active_index.get()].id);
    let panel_id = format!("{id_base}-panel");
    let tab_base = StoredValue::new(id_base.clone());
    let active_tab_id = move || tab_base.with_value(|base| tab_id_of(base, active_id.get()));
    let motion = Signal::derive(move || motion_of(should_reduce_motion.get(), direction.get()));
    let shown = Signal::derive(move || vec![active_index.get()]);
    let layers = use_presence_list(shown, |index: &usize| *index, PresenceMode::Sync);

    let show = move |index: usize, next_direction: Direction| {
        direction.set(next_direction);
        active_index.set(index);
    };
    let turn = Callback::new(move |_: ()| {
        let next = index_after(active_index.get_untracked());
        show(next, Direction::Forward);
    });
    use_slide_clock(
        fill_ref,
        active_id,
        is_rotating,
        is_clock_running,
        SLIDE_MS,
        turn,
    );
    let show_by_person = move |index: usize, next_direction: Direction| {
        rotation.set(Rotation::Off);
        show(index, next_direction);
        message.set(spoken_slide_of(index));
    };
    let show_previous = move |_: ()| {
        let previous = index_before(active_index.get_untracked());
        show_by_person(previous, Direction::Back);
    };
    let show_next = move |_: ()| {
        let next = index_after(active_index.get_untracked());
        show_by_person(next, Direction::Forward);
    };
    let pick = move |slide_id: String| {
        let found = SLIDES.iter().position(|slide| slide.id == slide_id);
        let Some(index) = found else {
            return;
        };
        let current = active_index.get_untracked();
        if index == current {
            return;
        }
        show_by_person(index, direction_between(current, index));
    };
    // Play while the keyboard is inside would otherwise wait for the focus to leave.
    let toggle_rotation = move |_: ()| {
        if is_rotating.get_untracked() {
            rotation.set(Rotation::Off);
            message.set("Quotes paused".to_string());
            return;
        }
        rotation.set(Rotation::On);
        is_focus_held.set(false);
        message.set(PLAYING_LINE.to_string());
    };
    let hold_on_keyboard_focus = move |event: FocusEvent| {
        if is_keyboard_focus(&event) {
            is_focus_held.set(true);
        }
    };
    let release_when_focus_leaves = move |event: FocusEvent| {
        if !does_focus_stay_inside(&event, section_ref) {
            is_focus_held.set(false);
        }
    };
    let hold_under_pointer = move |event: PointerEvent| {
        if event.pointer_type() == "mouse" {
            is_hovered.set(true);
        }
    };
    let sizers = SLIDES.iter().map(|slide| {
        view! {
            <div aria-hidden="true" class="invisible">
                <QuoteSlide slide=slide />
            </div>
        }
    });
    let sizers = sizers.collect_view();

    view! {
        <section
            node_ref=section_ref
            aria-roledescription="carousel"
            aria-label="Sample quotes from Fieldnote customers"
            on:focusin=hold_on_keyboard_focus
            on:focusout=release_when_focus_leaves
            class="@container"
        >
            <div class="mx-auto flex max-w-4xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex max-w-2xl flex-col gap-3">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <QuoteIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                </header>
                <div class="flex flex-col gap-4">
                    <div
                        node_ref=stage_ref
                        on:pointerenter=hold_under_pointer
                        on:pointerleave=move |_| is_hovered.set(false)
                        on:pointerdown=move |_| rotation.set(Rotation::Off)
                        class=STAGE
                    >
                        <div
                            id=panel_id.clone()
                            role="tabpanel"
                            aria-roledescription="slide"
                            aria-labelledby=active_tab_id
                            class="grid *:col-start-1 *:row-start-1"
                        >
                            {sizers}
                            <For each=move || layers.rows() key=|row| row.key let:row>
                                <SlideLayer index=row.item presence=row.presence motion=motion />
                            </For>
                        </div>
                    </div>
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <CarouselControls
                            active_id=active_id
                            is_rotating=is_rotating
                            fill_ref=fill_ref
                            tab_id_base=id_base
                            panel_id=panel_id
                            on_pick=pick
                            on_previous=show_previous
                            on_next=show_next
                            on_toggle_rotation=toggle_rotation
                        />
                        <Badge variant=BadgeVariant::Secondary>"Sample quotes"</Badge>
                    </div>
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
