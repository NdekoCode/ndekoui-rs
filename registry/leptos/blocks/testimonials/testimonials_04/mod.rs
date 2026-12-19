pub mod data;
pub mod person_tabs;
pub mod portrait_stack;
pub mod story_quote;

use leptos::ev::{MouseEvent, PointerEvent};
use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, QuoteIcon, StoreIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{SECTION, STORIES};
use self::person_tabs::{PersonTabs, tab_id_of};
use self::portrait_stack::PortraitStack;
use self::story_quote::StoryQuote;

const STORY_MS: f64 = 6500.0;

const ENTER: Transition = Transition::tween(0.45, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const QUOTE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-6.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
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
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    QUOTE_MOTION
}

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % STORIES.len()
}

fn index_before(index: usize) -> usize {
    let shifted = index + STORIES.len();
    let previous = shifted - 1;
    previous % STORIES.len()
}

fn spoken_story_of(index: usize) -> String {
    let person = &STORIES[index].person;
    format!("{}, {} at {}", person.name, person.role, person.company)
}

/// The next person of every story, so a round ends on the first story and the loop shows no seam.
fn rotation_steps_of(active_index: RwSignal<usize>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in 0..STORIES.len() {
        let next = index_after(index);
        steps.push(AutoplayStep::new(STORY_MS, move || active_index.set(next)));
    }
    steps
}

/// One story of the quote, fading in and out of its place.
#[component]
fn QuoteLayer(
    index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <StoryQuote story=&STORIES[index] />
        </div>
    }
}

/// A portrait per customer beside their story: the stories turn on their own, a hover holds
/// them, and a tab per person or the arrows choose one.
#[component]
pub fn Testimonials04(
    /// Moves to the next story every few seconds until a person clicks, types or tabs into the
    /// block.
    #[prop(default = true)]
    autoplay: bool,
) -> impl IntoView {
    let active_index = RwSignal::new(0_usize);
    let is_hovered = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let id_base = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let active_id = Signal::derive(move || STORIES[active_index.get()].id);
    let panel_id = format!("{id_base}-panel");
    let tab_base = StoredValue::new(id_base.clone());
    let active_tab_id = move || tab_base.with_value(|base| tab_id_of(base, active_id.get()));
    let motion = Signal::derive(move || motion_of(should_reduce_motion.get()));
    let is_rotation_enabled = Signal::derive(move || {
        let is_free = !is_hovered.get();
        autoplay && is_free
    });
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .enabled(is_rotation_enabled);
    let rotation = use_autoplay::<Section>(rotation_steps_of(active_index), options);
    let shown = Signal::derive(move || vec![active_index.get()]);
    let layers = use_presence_list(shown, |index: &usize| *index, PresenceMode::Sync);

    let show_by_person = move |index: usize| {
        active_index.set(index);
        message.set(spoken_story_of(index));
    };
    let pick = move |story_id: String| {
        let found = STORIES.iter().position(|story| story.id == story_id);
        if let Some(index) = found {
            show_by_person(index);
        }
    };
    let show_previous = move |_: MouseEvent| {
        let previous = index_before(active_index.get_untracked());
        show_by_person(previous);
    };
    let show_next = move |_: MouseEvent| {
        let next = index_after(active_index.get_untracked());
        show_by_person(next);
    };
    let hold_under_pointer = move |event: PointerEvent| {
        if event.pointer_type() == "mouse" {
            is_hovered.set(true);
        }
    };
    let sizers = STORIES.iter().map(|story| {
        view! {
            <div aria-hidden="true" class="invisible">
                <StoryQuote story=story />
            </div>
        }
    });
    let sizers = sizers.collect_view();

    view! {
        <section
            node_ref=rotation.node_ref
            on:pointerenter=hold_under_pointer
            on:pointerleave=move |_| is_hovered.set(false)
            class="@container"
        >
            <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex max-w-2xl flex-col gap-3">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <StoreIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                </header>
                <div class="grid gap-6 @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @3xl:gap-12">
                    <PortraitStack active_id=active_id />
                    <div class="flex min-w-0 flex-col gap-8 @3xl:justify-between @3xl:py-2">
                        <div class="flex flex-col gap-5">
                            <div class="flex items-center justify-between gap-3">
                                <QuoteIcon class="text-primary-ink size-7" />
                                <Badge variant=BadgeVariant::Secondary>"Sample quotes"</Badge>
                            </div>
                            <div
                                id=panel_id.clone()
                                role="tabpanel"
                                aria-labelledby=active_tab_id
                                class="grid *:col-start-1 *:row-start-1"
                            >
                                {sizers}
                                <For each=move || layers.rows() key=|row| row.key let:row>
                                    <QuoteLayer index=row.item presence=row.presence motion=motion />
                                </For>
                            </div>
                        </div>
                        <div class="flex items-end gap-3">
                            <PersonTabs
                                active_id=active_id
                                tab_id_base=id_base
                                panel_id=panel_id
                                on_pick=pick
                                class="min-w-0 flex-1"
                            />
                            <div class="flex shrink-0 items-center gap-1 pb-1">
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::IconSm
                                    attr:aria-label="Show the previous story"
                                    on_click=show_previous
                                >
                                    <ChevronLeftIcon />
                                </Button>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::IconSm
                                    attr:aria-label="Show the next story"
                                    on_click=show_next
                                >
                                    <ChevronRightIcon />
                                </Button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
