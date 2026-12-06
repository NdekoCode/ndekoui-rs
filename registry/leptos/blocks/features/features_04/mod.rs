pub mod approval_tile;
pub mod context_tile;
pub mod cost_tile;
pub mod data;
pub mod plan_tile;
pub mod prompt_tile;
pub mod session;
pub mod tile;

use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::ListChecksIcon;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::approval_tile::ApprovalTile;
use self::context_tile::ContextTile;
use self::cost_tile::CostTile;
use self::data::{APPROVAL, SECTION};
use self::plan_tile::PlanTile;
use self::prompt_tile::PromptTile;
use self::session::{
    Approval, LOOP_AFTER_MS, RunAction, RunState, TRAY_READ_MS, TrayStatus, done_count_of, initial,
    reducer, resting, script,
};

fn spoken_line_of(state: &RunState) -> String {
    if state.approval == Approval::Waiting {
        return format!("Ledgerfinch asks: {}. Approve or decline.", APPROVAL.title);
    }
    if state.approval == Approval::Approved {
        return "Approved, the matches are posted".to_string();
    }
    if state.approval == Approval::Declined {
        return "Declined, the step was skipped".to_string();
    }
    "".to_string()
}

/// Five tiles of one agent run, each the working control: a prompt with a
/// status tray, a plan that ticks, an approval that waits for you, a context
/// ring that fills and a cost that rolls.
#[component]
pub fn Features04() -> impl IntoView {
    let session = use_session::<leptos::html::Div, _, _>(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        f64::from(LOOP_AFTER_MS),
    ));
    let is_autoplaying = session.is_autoplaying;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_finished = session.is_finished;
    let restart = move || session.restart.run(());
    let done_count = move || done_count_of(&state.get());
    let message =
        move || spoken_unless(is_autoplaying.get(), &spoken_line_of(&state.get())).to_string();
    let can_replay = move || is_finished.get() && !is_autoplaying.get();
    use_kept_height(session.node_ref);
    let is_shown = Signal::derive(can_replay);
    let prompt = Signal::derive(move || state.with(|state| state.prompt.clone()));
    let tray = Signal::derive(move || state.with(|state| state.tray));
    let is_send_pressed = Signal::derive(move || pressed.get() == Some("send"));
    let steps = Signal::derive(move || state.with(|state| state.steps.clone()));
    let done_count_2 = Signal::derive(move || done_count() as i32);
    let approval = Signal::derive(move || state.with(|state| state.approval));
    let is_approve_pressed = Signal::derive(move || pressed.get() == Some("approve"));
    let percent = Signal::derive(move || state.with(|state| state.context));
    let cost = Signal::derive(move || state.with(|state| state.cost));
    let message_2 = Signal::derive(message);
    Effect::new(move |_| {
        let is_reading = state.with(|state| state.tray) == TrayStatus::Reading;
        let is_sent_by_person = is_reading && !is_autoplaying.get();
        if !is_sent_by_person {
            return;
        }
        let timer = start_timeout(
            move || act.run(RunAction::Planned),
            u64::try_from(TRAY_READ_MS).unwrap_or_default(),
        );
        on_cleanup(move || timer.clear());
    });
    view! {
        <div node_ref=session.node_ref class="@container min-h-[60rem]">
            <section class="px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <div class="mx-auto flex max-w-6xl flex-col gap-10">
                    <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                        <div class="flex max-w-2xl flex-col gap-3">
                            <p
                                class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium"
                            >
                                <ListChecksIcon class="size-4" />
                                {SECTION.label}
                            </p>
                            <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                                {SECTION.title}
                            </h2>
                            <p class="text-muted-foreground text-base text-pretty">
                                {SECTION.lead}
                            </p>
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            <ReplayButton
                                is_shown=is_shown
                                on_replay=move |_| restart()
                                label="Replay"
                            />
                            <Badge variant=BadgeVariant::Secondary>{SECTION.figures}</Badge>
                        </div>
                    </header>
                    <ul class="grid gap-3 @4xl:grid-cols-6">
                        <li class="flex @4xl:col-span-3">
                            <PromptTile
                                prompt=prompt
                                tray=tray
                                is_send_pressed=is_send_pressed
                                on_type=move |value: String| act.run(RunAction::Typed { value })
                                on_send=move |_| act.run(RunAction::Sent)
                            />
                        </li>
                        <li class="flex @4xl:col-span-3">
                            <PlanTile steps=steps done_count=done_count_2 />
                        </li>
                        <li class="flex @4xl:col-span-2">
                            <ApprovalTile
                                approval=approval
                                is_approve_pressed=is_approve_pressed
                                on_approve=move |_| act.run(RunAction::Approved)
                                on_decline=move |_| act.run(RunAction::Declined)
                            />
                        </li>
                        <li class="flex @4xl:col-span-2">
                            <ContextTile percent=percent />
                        </li>
                        <li class="flex @4xl:col-span-2">
                            <CostTile cost=cost />
                        </li>
                    </ul>
                </div>
            </section>
            <LiveRegion message=message_2 />
        </div>
    }
}
