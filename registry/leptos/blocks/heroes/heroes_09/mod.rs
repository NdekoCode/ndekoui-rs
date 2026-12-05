pub mod agent_row;
pub mod data;
pub mod word_pill;

use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::agent_row::AgentRow;
use self::data::{AgentId, Change, HERO, INITIAL_CHANGE};
use self::word_pill::WordPill;

const DEMO_ORDER: [AgentId; 5] = [
    AgentId::Researcher,
    AgentId::Writer,
    AgentId::Reviewer,
    AgentId::Coder,
    AgentId::Planner,
];

const PICK_EVERY_MS: i32 = 2600;

fn changed_to(current: Change, agent: AgentId) -> Change {
    if current.to == agent {
        return current;
    }
    Change {
        id: current.id + 1,
        from: current.to,
        to: agent,
    }
}

/// A centred hero whose headline ends in a pill that rolls to the next agent
/// word while its colour sweeps in from the left, with the row of agent tiles
/// above lighting the one the word belongs to.
#[component]
pub fn Heroes09() -> impl IntoView {
    let change: RwSignal<Change> = RwSignal::new(INITIAL_CHANGE);
    let (pressed, press) = use_press::<AgentId>();
    let pick =
        move |agent: AgentId| change.update(|current| *current = changed_to(*current, agent));
    let start_over = move || change.set(INITIAL_CHANGE);
    let autoplay = use_autoplay::<leptos::html::Div>(
        DEMO_ORDER
            .iter()
            .flat_map(|&agent| {
                [
                    AutoplayStep::new(f64::from(PICK_EVERY_MS), move || press.run(agent)),
                    AutoplayStep::new(PRESS_LEAD_MS as f64, move || pick(agent)),
                ]
            })
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .on_reset(start_over),
    );
    let lit = Signal::derive(move || change.get().to);
    let pressed_2 = Signal::derive(move || pressed.get());
    let change_2 = Signal::derive(move || change.get());
    view! {
        <section class="@container">
            <div
                node_ref=autoplay.node_ref
                class="mx-auto flex max-w-4xl flex-col items-center gap-8 px-4 py-16 text-center @2xl:gap-10 @2xl:px-6 @2xl:py-24"
            >
                <AgentRow lit=lit pressed=pressed_2 on_pick=move |agent| pick(agent) />
                <h1
                    class="text-4xl leading-[1.15] font-semibold text-balance @2xl:text-5xl @4xl:text-6xl"
                >
                    {HERO.title_start}
                    {" "}
                    <span class="mt-1 block">
                        <WordPill change=change_2 />
                    </span>
                </h1>
                <p class="text-muted-foreground max-w-xl text-base text-pretty">
                    {HERO.description}
                </p>
                <div class="flex flex-wrap justify-center gap-2">
                    <Button size=ButtonSize::Lg href="#">
                        {HERO.primary_action}
                        <ArrowRightIcon />
                    </Button>
                    <Button size=ButtonSize::Lg variant=ButtonVariant::Outline href="#">
                        {HERO.secondary_action}
                    </Button>
                </div>
            </div>
        </section>
    }
}
