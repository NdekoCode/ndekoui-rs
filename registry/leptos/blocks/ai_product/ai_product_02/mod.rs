pub mod ask_bar;
pub mod data;
pub mod figures;
pub mod needs_you;
pub mod quick_actions;
pub mod session;
pub mod trend_cards;

use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::ask_bar::AskBar;
use self::data::{PERSON, SuggestionId, WORKSPACE, WaitingId};
use self::figures::Figures;
use self::needs_you::NeedsYou;
use self::quick_actions::QuickActions;
use self::session::{
    HomeAction, LOOP_AFTER_MS, initial, reducer, resting, script, waiting_count_of,
};
use self::trend_cards::{SpendCard, TasksCard};

/// Once the page has been seen, the counts stay rolled.
fn rolled_of(previous: Option<&bool>, is_in_view: bool) -> bool {
    let was_rolled = previous.copied().unwrap_or(false);
    was_rolled || is_in_view
}

/// An AI product's home page: the day's figures, a question field that
/// answers about the runs, shortcuts, the agents waiting for the person and
/// the week's spend and tasks. The demonstration asks a question and
/// approves the first draft while the agents keep arriving.
#[component]
pub fn AiProduct02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<leptos::html::Div, _, _>(config);
    use_kept_height(session.node_ref);
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let has_rolled =
        Memo::new(move |previous: Option<&bool>| rolled_of(previous, is_in_view.get()));
    let is_rolled = Signal::derive(move || has_rolled.get() || should_reduce_motion.get());
    let waiting = Memo::new(move |_| state.with(waiting_count_of));
    let waiting_value = Signal::derive(move || waiting.get() as f64);
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let is_streaming = Signal::derive(move || !should_reduce_motion.get());
    let question = Signal::derive(move || state.with(|current| current.question.clone()));
    let answer_id = Memo::new(move |_| state.with(|current| current.answer_id));
    let arrived = Memo::new(move |_| state.with(|current| current.arrived));
    let resolved = Memo::new(move |_| state.with(|current| current.resolved.clone()));
    let on_type = Callback::new(move |text: String| act.run(HomeAction::QuestionTyped(text)));
    let on_ask = Callback::new(move |()| act.run(HomeAction::Asked));
    let on_pick = Callback::new(move |id: SuggestionId| act.run(HomeAction::SuggestionPicked(id)));
    let on_act = Callback::new(move |id: WaitingId| act.run(HomeAction::Resolved(id)));

    view! {
        <div
            node_ref=session.node_ref
            class="bg-background text-foreground @container min-h-[88rem] w-full @3xl:min-h-[50rem]"
        >
            <div class="mx-auto flex max-w-5xl flex-col gap-5 px-4 py-6 @2xl:px-6 @2xl:py-8">
                <header class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                    <div class="flex min-w-0 items-center gap-2.5">
                        <CompanyMark seed=WORKSPACE.name size=CompanyMarkSize::Lg />
                        <div class="flex min-w-0 flex-col">
                            <h1 class="truncate text-lg font-semibold">"Home"</h1>
                            <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                                {WORKSPACE.name}
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                    </div>
                    <div class="flex items-center gap-3">
                        <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                        <span class="flex items-center gap-2 text-[13px]">
                            <Avatar seed=PERSON.name class="size-7" />
                            {PERSON.name}
                        </span>
                    </div>
                </header>
                <Figures is_rolled=is_rolled waiting=waiting_value />
                <AskBar
                    question=question
                    answer_id=answer_id
                    is_streaming=is_streaming
                    pressed=pressed
                    on_type=on_type
                    on_ask=on_ask
                    on_pick=on_pick
                />
                <QuickActions />
                <div class="grid gap-5 @3xl:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)] @3xl:items-start">
                    <NeedsYou
                        arrived=arrived
                        resolved=resolved
                        waiting=waiting
                        pressed=pressed
                        on_act=on_act
                    />
                    <div class="flex flex-col gap-5">
                        <SpendCard is_rolled=is_rolled />
                        <TasksCard is_rolled=is_rolled />
                    </div>
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
