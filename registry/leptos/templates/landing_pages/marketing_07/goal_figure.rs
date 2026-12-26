use leptos::html::{Div, P};
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{EASE_IN_OUT, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::core::confetti::{ConfettiOptions, confetti};
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::settle::SettleItem;

use super::data::GOAL;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const SEEN_AMOUNT: f64 = 0.6;

const LANDING_MS: u64 = 150;

const BURST_MS: u64 = 700;

const CONFETTI_COLORS: &[&str] = &[
    "var(--primary)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

const DROP: Transition = Transition::tween(0.55, EASE_OUT_STRONG);

const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

fn hidden_look_of(fades: bool) -> &'static str {
    if fades {
        return "opacity:0";
    }
    "opacity:0;transform:translateY(-56px) scale(1.04)"
}

fn dropped_look_of() -> String {
    let timing = DROP.css_timing();
    let fade_in = timing.transition("opacity");
    let fall = timing.transition("transform");
    format!("opacity:1;transform:none;transition:{fade_in},{fall}")
}

fn faded_look_of() -> String {
    let timing = FADE.css_timing();
    let fade_in = timing.transition("opacity");
    format!("opacity:1;transition:{fade_in}")
}

fn look_of(has_dropped: bool, fades: bool) -> String {
    if !has_dropped {
        let hidden = hidden_look_of(fades);
        return hidden.to_string();
    }
    if fades {
        return faded_look_of();
    }
    dropped_look_of()
}

fn burst_from(figure: NodeRef<P>) {
    let Some(element) = figure.get_untracked() else {
        return;
    };
    let origin: Element = element.into();
    let options = ConfettiOptions {
        particle_count: 80,
        origin: Some(origin),
        spread: 100.0,
        velocity: 34.0,
        colors: CONFETTI_COLORS,
        ..ConfettiOptions::default()
    };
    confetti(options);
}

#[component]
fn Figure(
    #[prop(into)] is_in_view: Signal<bool>,
    #[prop(into)] value: Signal<f64>,
    node: NodeRef<P>,
) -> impl IntoView {
    let has_dropped = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    Effect::new(move |_| {
        let is_seen = is_in_view.get();
        if !is_seen {
            return;
        }
        let Some(element) = node.get() else {
            return;
        };
        let _ = element.offset_height();
        has_dropped.set(true);
    });
    let style = move || look_of(has_dropped.get(), should_reduce_motion.get());
    view! {
        <p node_ref=node class="text-6xl font-semibold tabular-nums @2xl:text-8xl" style=style>
            <MotionNumber value=value prefix="$" />
        </p>
    }
}

#[component]
pub fn GoalFigure() -> impl IntoView {
    let watch = NodeRef::<Div>::new();
    let figure_node = NodeRef::<P>::new();
    let in_view = use_in_view(watch, SEEN_AMOUNT);
    let is_in_view = Memo::new(move |was: Option<&bool>| {
        let had_seen = was.copied().unwrap_or_default();
        had_seen || in_view.get()
    });
    let value = RwSignal::new(0.0);
    let round = RwSignal::new(0_u32);
    let has_landed = Signal::derive(move || value.get() > 0.0);
    Effect::new(move |_| {
        round.track();
        let is_seen = is_in_view.get();
        if !is_seen {
            return;
        }
        let landing = start_timeout(move || value.set(GOAL.figure), LANDING_MS);
        let burst = start_timeout(move || burst_from(figure_node), BURST_MS);
        on_cleanup(move || landing.clear());
        on_cleanup(move || burst.clear());
    });
    let replay = move |_| {
        value.set(0.0);
        round.update(|count| *count += 1);
    };
    let figure = move || {
        round.track();
        view! { <Figure is_in_view=is_in_view value=value node=figure_node /> }
    };
    view! {
        <section class="relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-24 @5xl:px-8">
            <PopShape
                kind=ShapeKind::Pill
                series=SeriesSlot::Five
                class="top-12 left-4 h-6 w-16 -rotate-12 @3xl:top-20 @3xl:left-24 @3xl:h-8 @3xl:w-24"
            />
            <PopShape
                kind=ShapeKind::Circle
                series=SeriesSlot::One
                delay=0.1
                class="right-6 bottom-16 size-10 @3xl:right-28 @3xl:bottom-24 @3xl:size-14"
            />
            <Reveal class="mx-auto max-w-3xl" group_class="flex flex-col items-center gap-6 text-center">
                <SettleItem class="flex flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">{GOAL.title}</h2>
                    <p class="text-muted-foreground mx-auto max-w-xl text-base text-pretty">
                        {GOAL.description}
                    </p>
                </SettleItem>
                <SettleItem>
                    <div node_ref=watch class="flex flex-col items-center gap-3">
                        {figure}
                        <p class="text-muted-foreground text-sm">{GOAL.caption}</p>
                        <p class="text-muted-foreground text-xs">{GOAL.note}</p>
                        <ReplayButton is_shown=has_landed on_replay=replay label=GOAL.replay />
                    </div>
                </SettleItem>
            </Reveal>
        </section>
    }
}
