pub mod data;
pub mod plan_card;
pub mod volume_model;
pub mod volume_sentence;
pub mod volume_track;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{key_delay_of, spoken_unless};
use crate::components::ui::live_region::LiveRegion;

use self::data::{MAX_VOLUME, PLANS, Plan, SECTION, START_VOLUME};
use self::plan_card::PlanCard;
use self::volume_model::{cheapest_plan_at, clamp_volume, position_of, volume_at, volume_of_text};
use self::volume_sentence::VolumeSentence;
use self::volume_track::VolumeTrack;

/// Where the demonstration drags the volume: past the notch where Scale
/// becomes the cheapest.
const DEMO_SCRUB_TO: f64 = 200_000.0;

/// What the demonstration then types, back in the stretch where Hobby is
/// the cheapest.
const DEMO_TYPED: &str = "4500";

/// The pause between two stops when the demonstration drags the number.
const SCRUB_STEP_MS: u64 = 130;

const LOOP_AFTER_MS: f64 = 3000.0;

/// A drag of the demonstration from stop to stop, through the same handler
/// a hand uses.
fn scrub_steps(from: f64, to: f64, write: Callback<f64>, start_after: u64) -> Vec<AutoplayStep> {
    let first = position_of(from);
    let first_position = first.round();
    let last = position_of(to);
    let last_position = last.round();
    let distance = last_position - first_position;
    let direction = distance.signum();
    let span = distance.abs();
    let count = span as usize;
    let mut steps = Vec::new();
    for index in 0..count {
        let walked = index + 1;
        let walked_stops = walked as f64;
        let offset = walked_stops * direction;
        let position = first_position + offset;
        let volume = volume_at(position);
        let delay = key_delay_of(index, start_after, SCRUB_STEP_MS);
        let after = delay as f64;
        let step = AutoplayStep::new(after, move || write.run(volume));
        steps.push(step);
    }
    steps
}

fn is_plan_of(cheapest: &Plan, plan: &Plan) -> bool {
    cheapest.id == plan.id
}

fn announcement_of(cheapest: &Plan, is_over_limit: bool) -> String {
    if is_over_limit {
        return SECTION.over.to_string();
    }
    let name = cheapest.name;
    format!("{name} is the cheapest plan at this volume.")
}

/// A usage-priced section: one sentence holds the volume a person expects,
/// typed or dragged, a log track shows where each plan is the cheapest, and
/// every plan card prices itself for that volume.
#[component]
pub fn Pricing04() -> impl IntoView {
    let volume = RwSignal::new(START_VOLUME);
    let draft = RwSignal::new(None::<String>);
    let is_over_limit = RwSignal::new(false);
    let is_demo_scrubbing = RwSignal::new(false);
    let hint_id = use_id();
    let cheapest = Signal::derive(move || cheapest_plan_at(volume.get()));
    let type_text = Callback::new(move |text: String| {
        let typed = volume_of_text(&text);
        draft.set(Some(text));
        let Some(typed) = typed else {
            is_over_limit.set(false);
            return;
        };
        let is_over = typed > MAX_VOLUME;
        let next = clamp_volume(typed);
        volume.set(next);
        is_over_limit.set(is_over);
    });
    let commit = Callback::new(move |()| draft.set(None));
    let scrub_to = Callback::new(move |next: f64| {
        volume.set(next);
        draft.set(None);
        is_over_limit.set(false);
    });
    let start_over = move || {
        volume.set(START_VOLUME);
        draft.set(None);
        is_over_limit.set(false);
        is_demo_scrubbing.set(false);
    };
    let typing = TypingOptions {
        start_after: 420.0,
        character_ms: 170.0,
    };
    let mut steps = vec![AutoplayStep::new(1300.0, move || {
        is_demo_scrubbing.set(true);
    })];
    steps.extend(scrub_steps(START_VOLUME, DEMO_SCRUB_TO, scrub_to, 180));
    steps.extend([
        AutoplayStep::new(260.0, move || is_demo_scrubbing.set(false)),
        AutoplayStep::new(1800.0, move || type_text.run(String::new())),
    ]);
    steps.extend(typing_steps(DEMO_TYPED, type_text, typing));
    steps.push(AutoplayStep::new(600.0, move || commit.run(())));
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    // A person who takes over in the middle of the drag lets go of the
    // number.
    let shows_demo_scrub = Signal::derive(move || {
        let is_scrubbing = is_demo_scrubbing.get();
        is_scrubbing && is_autoplaying.get()
    });
    let message = Signal::derive(move || {
        let plan = cheapest.get();
        let is_over = is_over_limit.get();
        let announcement = announcement_of(plan, is_over);
        let is_demonstrating = is_autoplaying.get();
        let spoken = spoken_unless(is_demonstrating, &announcement);
        spoken.to_string()
    });
    let cards = move || {
        PLANS
            .iter()
            .map(|plan| {
                let is_cheapest = Signal::derive(move || is_plan_of(cheapest.get(), plan));
                view! { <PlanCard plan=plan volume=volume is_cheapest=is_cheapest /> }
            })
            .collect_view()
    };
    view! {
        <section class="@container">
            <div
                node_ref=autoplay.node_ref
                class="mx-auto flex min-h-[44rem] max-w-5xl flex-col gap-10 px-4 py-16 @2xl:gap-12 @2xl:px-6 @2xl:py-24"
            >
                <div class="flex flex-col gap-6">
                    <div class="flex max-w-2xl flex-col gap-3">
                        <h2 class="text-primary-ink text-sm font-medium">{SECTION.title}</h2>
                        <p class="text-muted-foreground text-base text-pretty">
                            {SECTION.description}
                        </p>
                    </div>
                    <VolumeSentence
                        volume=volume
                        draft=draft
                        is_over_limit=is_over_limit
                        is_demo_scrubbing=shows_demo_scrub
                        hint_id=hint_id
                        on_type=type_text
                        on_commit=commit
                        on_scrub=scrub_to
                    />
                    <VolumeTrack volume=volume cheapest=cheapest on_volume_change=scrub_to />
                </div>
                <div class="grid gap-4 @3xl:grid-cols-3">{cards}</div>
                <p class="text-muted-foreground text-xs">{SECTION.footnote}</p>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
