pub mod canvas;
pub mod data;
pub mod graph;
pub mod inspector;
pub mod layout;
pub mod session;
pub mod side_panel;
pub mod step_card;
pub mod step_tile;
pub mod use_pan_zoom;
pub mod use_width_band;
pub mod wires;
pub mod zoom_control;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{CircleCheckIcon, TriangleAlertIcon, UndoIcon, XIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::canvas::Canvas;
use self::data::{Step, WORKFLOW_NAME, shown_name_of};
use self::graph::{Graph, Problem, problems_of, problems_of_step, step_of};
use self::inspector::Inspector;
use self::layout::{Orientation, layout_of};
use self::session::{BuilderAction, BuilderState, PUBLISH_MS, PublishState, graph_of, session};
use self::side_panel::{BottomSheet, DEFAULT_WIDTH, ResizeHandle, SHEET_SHARE, is_own_escape};
use self::use_width_band::{WidthBand, use_width_band};

const CANVAS_HINT: &str = "Tab moves through the steps. The arrow keys follow the connections. Enter opens a step in the inspector. Alt with an arrow key moves the step along the grid. Delete removes it, and Undo brings it back. The menu of a step connects it without dragging.";

const ASIDE: &str = "bg-card hairline-ring ring-border flex w-(--inspector) max-w-[46%] shrink-0 flex-col rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-200 starting:opacity-0";

const INSPECTOR_HEADING: &str = "[data-inspector-heading]";

fn publish_labels() -> MorphLabels {
    MorphLabels::new("Publish", "Publishing", "Published")
}

fn morph_of(publish: PublishState) -> MorphState {
    match publish {
        PublishState::Draft => MorphState::Idle,
        PublishState::Publishing => MorphState::Busy,
        PublishState::Live => MorphState::Done,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Problems,
    Ready,
    Live,
}

fn status_key_of(status: Status) -> &'static str {
    match status {
        Status::Problems => "problems",
        Status::Ready => "ready",
        Status::Live => "live",
    }
}

fn orientation_of(band: Option<WidthBand>) -> Orientation {
    let is_wide = band == Some(WidthBand::Wide);
    let is_unknown = band.is_none();
    if is_wide || is_unknown {
        return Orientation::Across;
    }
    Orientation::Down
}

fn steps_word_of(count: usize) -> String {
    if count == 1 {
        return "1 step".to_string();
    }
    format!("{count} steps")
}

fn wires_word_of(count: usize) -> String {
    if count == 1 {
        return "1 connection".to_string();
    }
    format!("{count} connections")
}

fn problem_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "problem";
    }
    "problems"
}

fn status_of(problem_count: usize, is_live: bool) -> Status {
    if problem_count > 0 {
        return Status::Problems;
    }
    if is_live {
        return Status::Live;
    }
    Status::Ready
}

fn stage_word_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Draft"
}

fn stage_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn covered_of(is_sheet_open: bool) -> f64 {
    if is_sheet_open {
        return SHEET_SHARE;
    }
    0.0
}

fn shown_step_of(step: Option<Step>, is_open: bool) -> Option<Step> {
    if is_open {
        return step;
    }
    None
}

fn is_panel_band(band: Option<WidthBand>) -> bool {
    let is_compact = band == Some(WidthBand::Compact);
    let is_wide = band == Some(WidthBand::Wide);
    is_compact || is_wide
}

/// What the inspector shows: the open step, else the last one while it leaves.
fn kept_step_of(current: Option<Step>, last: Option<&Step>, first: &Step) -> Step {
    if let Some(current) = current {
        return current;
    }
    let kept = last.unwrap_or(first);
    kept.clone()
}

/// The name the undo line shows: the removed step's, else the last one while the line leaves.
fn kept_name_of(step: Option<Step>, last: Option<&String>) -> String {
    if let Some(step) = step {
        return shown_name_of(&step).to_string();
    }
    let kept = last.cloned();
    kept.unwrap_or_default()
}

fn removed_step_of(state: &BuilderState) -> Option<Step> {
    let removed = state.removed.as_ref()?;
    Some(removed.step.clone())
}

fn owned_step_of(steps: &[Step], id: Option<&str>) -> Option<Step> {
    let step = step_of(steps, id)?;
    Some(step.clone())
}

fn id_of(step: Option<&Step>) -> Option<&'static str> {
    let step = step?;
    Some(step.id)
}

fn step_button_of(id: &str) -> String {
    format!("[data-step-button=\"{id}\"]")
}

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(target) = found_in(root, selector) else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// After a refusal the focus goes to the field to fill, or to the inspector when a wire is
/// missing.
fn focus_problem_later(root: NodeRef<Div>) {
    request_animation_frame(move || {
        let field = found_in(root, "[aria-invalid=\"true\"]");
        let target = field.or_else(|| found_in(root, INSPECTOR_HEADING));
        let Some(target) = target else {
            return;
        };
        let _ = target.focus();
    });
}

#[component]
fn ProblemStatus(
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] is_live: Signal<bool>,
) -> impl IntoView {
    let status = Memo::new(move |_| status_of(count.get(), is_live.get()));
    let status_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let count_value = Signal::derive(move || count.get() as f64);
    let word = move || problem_word_of(count.get());
    let content = move || match status.get() {
        Status::Problems => view! {
            <span class="text-warning-foreground flex items-center gap-1.5 tabular-nums">
                <TriangleAlertIcon class="size-3.5" />
                <MotionNumber value=count_value />
                {word}
            </span>
        }
        .into_any(),
        Status::Ready => view! {
            <span class="text-success-foreground flex items-center gap-1.5">
                <CircleCheckIcon class="size-3.5" />
                "Ready to publish"
            </span>
        }
        .into_any(),
        Status::Live => ().into_any(),
    };
    view! {
        <p class="flex h-8 items-center text-xs">
            <Swap swap_key=status_key>{content}</Swap>
        </p>
    }
}

/// It stays until it is used or dismissed: a timer would take the focus away with it.
#[component]
fn UndoLine(
    #[prop(into)] step: Signal<Option<Step>>,
    on_undo: Callback<()>,
    on_dismiss: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let is_shown = Signal::derive(move || step.with(Option::is_some));
    let presence = use_presence(is_shown, motion);
    let name = Memo::new(move |last: Option<&String>| kept_name_of(step.get(), last));
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                class="pointer-events-none absolute inset-x-3 top-3 flex justify-center"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <div class="surface-raised pointer-events-auto flex h-9 max-w-full items-center gap-1 rounded-full ps-3.5 pe-1 text-[13px]">
                    <span class="min-w-0 truncate">{move || name.get()}" removed"</span>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:data-undo="true"
                        on_click=move |_| on_undo.run(())
                        class="text-primary-ink rounded-full"
                    >
                        <UndoIcon />
                        "Undo"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Dismiss"
                        on_click=move |_| on_dismiss.run(())
                        class="text-muted-foreground rounded-full"
                    >
                        <XIcon />
                    </Button>
                </div>
            </div>
        </Show>
    }
}

/// It lies over the canvas without taking its presses, so the zoom control under it still works.
#[component]
fn EmptyCanvas(on_restore: Callback<()>) -> impl IntoView {
    view! {
        <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-3 p-6 text-center">
            <p class="text-muted-foreground text-[13px]">"No step is left on the canvas"</p>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| on_restore.run(())
                class="pointer-events-auto"
            >
                "Restore the sample workflow"
            </Button>
        </div>
    }
}

/// The inspector of the open step, which keeps the last step it showed while it leaves.
fn shown_inspector_of(
    shown_step: Memo<Option<Step>>,
    graph: Memo<Graph>,
    problems: Memo<Vec<Problem>>,
    heading_id: String,
    on_action: Callback<BuilderAction>,
    on_remove: Callback<&'static str>,
    on_close: Callback<()>,
) -> Option<impl IntoView> {
    let first = shown_step.get_untracked()?;
    let step = Memo::new(move |last: Option<&Step>| kept_step_of(shown_step.get(), last, &first));
    let own_problems = Memo::new(move |_| {
        let id = step.with(|step| step.id);
        problems.with(|problems| problems_of_step(problems, id))
    });
    let inspector = view! {
        <Inspector
            step=step
            graph=graph
            problems=own_problems
            heading_id=heading_id
            on_action=on_action
            on_remove=on_remove
            on_close=on_close
        />
    };
    Some(inspector)
}

/// A workflow builder: five steps on a canvas that pans and zooms, wired from the ports of each
/// step or from its menu, with an inspector for the open step beside the canvas, or as a sheet
/// over it on a phone. A step moves along the grid, is removed and comes back with Undo, and
/// publishing is refused while the flow has problems. The demonstration connects the No answer of
/// the condition, is refused, fills the missing instructions and publishes.
#[component]
pub fn Workflows01() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let (row, band) = use_width_band();
    let heading_id = StoredValue::new(use_id());
    let hint_id = use_id();
    let inspector_id = StoredValue::new(use_id());
    let inspector_width = RwSignal::new(DEFAULT_WIDTH);
    let round = RwSignal::new(0_u32);
    let orientation = Memo::new(move |_| orientation_of(band.get()));
    let steps = Memo::new(move |_| state.with(|state| state.steps.clone()));
    let wires = Memo::new(move |_| state.with(|state| state.wires.clone()));
    let layout = Memo::new(move |_| {
        let current = orientation.get();
        let current_wires = wires.get();
        steps.with(|steps| layout_of(steps, &current_wires, current))
    });
    let graph = Memo::new(move |_| state.with(graph_of));
    let problems = Memo::new(move |_| graph.with(problems_of));
    let problem_count = Memo::new(move |_| problems.with(Vec::len));
    let selected_id = Memo::new(move |_| state.with(|state| state.selected_id));
    let is_inspector_open = Memo::new(move |_| state.with(|state| state.is_inspector_open));
    let wiring = Memo::new(move |_| state.with(|state| state.wiring));
    let publish_state = Memo::new(move |_| state.with(|state| state.publish));
    let removed_step = Memo::new(move |_| state.with(removed_step_of));
    let shown_step = Memo::new(move |_| {
        let id = selected_id.get();
        let selected = steps.with(|steps| owned_step_of(steps, id));
        shown_step_of(selected, is_inspector_open.get())
    });
    let has_shown_step = Memo::new(move |_| shown_step.with(Option::is_some));
    let is_sheet = Memo::new(move |_| band.get() == Some(WidthBand::Phone));
    let is_panel = Memo::new(move |_| is_panel_band(band.get()));
    let is_sheet_open = Signal::derive(move || is_sheet.get() && has_shown_step.get());
    let is_panel_open = Signal::derive(move || is_panel.get() && has_shown_step.get());
    let is_live = Signal::derive(move || publish_state.get() == PublishState::Live);
    let is_empty = Signal::derive(move || steps.with(Vec::is_empty));
    let stage_word = Signal::derive(move || stage_word_of(is_live.get()).to_string());
    let stage_variant = Signal::derive(move || stage_variant_of(is_live.get()));
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let notice = state.with(|state| state.notice.clone());
        spoken_unless(is_autoplaying.get(), &notice).to_string()
    });
    let steps_word = move || steps.with(|steps| steps_word_of(steps.len()));
    let wires_word = move || wires.with(|wires| wires_word_of(wires.len()));
    let publish_morph = Signal::derive(move || morph_of(publish_state.get()));
    let publish_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("publish");
        pressed_solid_of(is_pressed).to_string()
    });
    let row_style = move || format!("--inspector:{}px", inspector_width.get());
    let is_laid_out = Signal::derive(move || band.get().is_some());
    let covered = Signal::derive(move || covered_of(is_sheet_open.get()));

    let open = Callback::new(move |(id, is_from_keyboard): (&'static str, bool)| {
        act.run(BuilderAction::Opened { id });
        if is_from_keyboard {
            focus_later(node_ref, INSPECTOR_HEADING.to_string());
        }
    });
    let close = Callback::new(move |_: ()| {
        let selected = selected_id.get_untracked();
        act.run(BuilderAction::Closed);
        if let Some(id) = selected {
            focus_later(node_ref, step_button_of(id));
        }
    });
    let remove = Callback::new(move |id: &'static str| {
        act.run(BuilderAction::Removed { id });
        focus_later(node_ref, "[data-undo]".to_string());
    });
    let undo = Callback::new(move |_: ()| {
        let lost = removed_step.with_untracked(|removed| id_of(removed.as_ref()));
        act.run(BuilderAction::Undone);
        if let Some(id) = lost {
            focus_later(node_ref, step_button_of(id));
        }
    });
    let dismiss_undo = Callback::new(move |_: ()| {
        act.run(BuilderAction::UndoDismissed);
        focus_later(node_ref, "[data-canvas-frame]".to_string());
    });
    let publish = move |_: ev::MouseEvent| {
        let has_problems = problem_count.get_untracked() > 0;
        let was_draft = publish_state.get_untracked() == PublishState::Draft;
        act.run(BuilderAction::PublishStarted);
        if has_problems {
            focus_problem_later(node_ref);
            return;
        }
        if was_draft {
            timeouts.schedule(move || act.run(BuilderAction::PublishDone), PUBLISH_MS);
        }
    };
    // A new round starts on a fresh canvas, so the view a person left does not hide the
    // demonstration.
    let replay = Callback::new(move |_: ()| {
        restart.run(());
        round.update(|current| *current += 1);
    });
    let restore = Callback::new(move |_: ()| act.run(BuilderAction::Restored));
    let set_width = Callback::new(move |width: f64| inspector_width.set(width));
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if is_own_escape(&event) {
            close.run(());
        }
    };
    let canvas_hint_id = hint_id.clone();
    // Keyed on the round: each one draws the canvas anew.
    let canvas = move || {
        round.track();
        view! {
            <Canvas
                is_laid_out=is_laid_out
                label=format!("Canvas of {WORKFLOW_NAME}")
                subject="the workflow"
                hint_id=canvas_hint_id.clone()
                inspector_id=inspector_id.get_value()
                graph=graph
                problems=problems
                layout=layout
                orientation=orientation
                selected_id=selected_id
                is_inspector_open=is_inspector_open
                covered=covered
                wiring=wiring
                is_demonstrating=is_autoplaying
                pressed=pressed
                on_action=act
                on_open=open
                on_remove=remove
            />
        }
    };
    let inspector = move || {
        let id = heading_id.get_value();
        shown_inspector_of(shown_step, graph, problems, id, act, remove, close)
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container flex h-dvh min-h-[38rem] w-full flex-col overflow-hidden"
            >
                <div class="mx-auto flex min-h-0 w-full max-w-7xl flex-1 flex-col gap-3 p-3 @3xl:gap-4 @3xl:p-4">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <div class="flex items-center gap-2">
                                <h1 class="truncate text-lg font-semibold">{WORKFLOW_NAME}</h1>
                                <Badge variant=stage_variant>
                                    <Swap swap_key=stage_word>{move || stage_word.get()}</Swap>
                                </Badge>
                            </div>
                            <p class="text-muted-foreground text-xs tabular-nums">
                                {steps_word}" · "{wires_word}
                            </p>
                        </div>
                        <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=replay
                                label="Replay the demo"
                            />
                            <ProblemStatus count=problem_count is_live=is_live />
                            <MorphButton
                                r#type="button"
                                state=publish_morph
                                labels=publish_labels()
                                on_click=publish
                                class=publish_class
                            />
                        </div>
                    </header>

                    <div node_ref=row.node() style=row_style class="flex min-h-0 flex-1">
                        <div class="group/canvas bg-foreground/[0.03] relative min-w-0 flex-1 overflow-hidden rounded-xl">
                            {canvas}
                            <p id=hint_id class="sr-only">
                                {CANVAS_HINT}
                            </p>
                            <Show when=move || is_empty.get()>
                                <EmptyCanvas on_restore=restore />
                            </Show>
                            <UndoLine step=removed_step on_undo=undo on_dismiss=dismiss_undo />
                            <Show when=move || is_sheet.get()>
                                <BottomSheet
                                    id=inspector_id.get_value()
                                    is_open=is_sheet_open
                                    label="Step inspector"
                                    on_close=close
                                >
                                    <Show when=move || has_shown_step.get()>{inspector}</Show>
                                </BottomSheet>
                            </Show>
                        </div>
                        <Show when=move || is_panel_open.get()>
                            <ResizeHandle width=inspector_width on_width_change=set_width />
                            <aside
                                id=inspector_id.get_value()
                                aria-label="Step inspector"
                                on:keydown=close_on_escape
                                class=ASIDE
                            >
                                {inspector}
                            </aside>
                        </Show>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
