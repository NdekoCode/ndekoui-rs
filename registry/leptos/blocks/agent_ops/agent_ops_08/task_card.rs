use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, EllipsisIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_id;

use crate::components::lib::agent_run::{Timespan, format_cost, series_color_of};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{AgentId, LANES, Lane, LaneId, agent_of};
use super::session::Task;

pub const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.04]";

const MENU_TRIGGER: &str = "text-muted-foreground -my-1 ms-auto -me-1 size-6";

const APPROVAL: &str = "bg-warning/10 flex flex-col gap-2 rounded-md p-2.5 transition-opacity duration-300 starting:opacity-0";

fn sent_back_line_of(note: &str) -> String {
    if note.is_empty() {
        return "Sent back by you".to_string();
    }
    format!("Sent back by you: {note}")
}

fn timespan_of(task: &Task) -> Timespan {
    Timespan {
        started_at: Some(task.started_at),
        ended_at: task.ended_at,
    }
}

fn other_lanes_of(lane: LaneId) -> Vec<&'static Lane> {
    let others = LANES.iter().filter(|candidate| candidate.id != lane);
    others.collect()
}

fn dragging_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

pub fn card_class_of(is_dragging: bool) -> String {
    cn(&[CARD_SURFACE, dragging_class_of(is_dragging)])
}

fn focus_field(field: NodeRef<leptos::html::Input>) {
    let Some(field) = field.get_untracked() else {
        return;
    };
    let _ = field.focus();
}

#[component]
fn AgentChip(agent_id: AgentId) -> impl IntoView {
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    view! {
        <span class="flex min-w-0 items-center gap-1.5 text-xs font-medium">
            <MeshTile seed=agent.name color=color />
            <span class="truncate">{agent.name}</span>
        </span>
    }
}

/// What the agent asks a person to approve, with a way to send it back
/// with a note.
#[component]
fn Approval(
    task_id: &'static str,
    request: &'static str,
    #[prop(into)] is_approve_pressed: Signal<bool>,
    on_approve: Option<Callback<&'static str>>,
    on_send_back: Option<Callback<(&'static str, String)>>,
) -> impl IntoView {
    let note_id = use_id();
    let note_ref = NodeRef::<leptos::html::Input>::new();
    let is_asking = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let note_value: Signal<String> = note.into();
    let approve_class = Signal::derive(move || {
        let is_pressed = is_approve_pressed.get();
        pressed_solid_of(is_pressed).to_string()
    });
    let approve = move |_| {
        let Some(on_approve) = on_approve else {
            return;
        };
        on_approve.run(task_id);
    };
    // The buttons leave when the field unfolds, so the focus goes to the
    // field.
    let ask = move |_| {
        is_asking.set(true);
        request_animation_frame(move || focus_field(note_ref));
    };
    let send_back = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let Some(on_send_back) = on_send_back else {
            return;
        };
        let text = note.get_untracked();
        let trimmed = text.trim();
        let note_text = trimmed.to_string();
        on_send_back.run((task_id, note_text));
    };
    let cancel = move |_| is_asking.set(false);
    let change_note = move |value: String| note.set(value);
    view! {
        <div class=APPROVAL>
            <p class="text-xs leading-5">{request}</p>
            <Show when=move || !is_asking.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <Button r#type="button" size=ButtonSize::Sm on_click=approve class=approve_class>
                        "Approve"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=ask
                    >
                        "Request changes"
                    </Button>
                </div>
            </Show>
            <Fold open=is_asking>
                <form on:submit=send_back class="flex flex-col gap-2">
                    <label for=note_id.clone() class="sr-only">
                        "What should change"
                    </label>
                    <Input
                        id=note_id
                        node_ref=note_ref
                        size=ControlSize::Sm
                        attr:autocomplete="off"
                        attr:placeholder="What should change?"
                        value=note_value
                        on_value_change=change_note
                    />
                    <div class="flex items-center gap-2">
                        <Button r#type="submit" size=ButtonSize::Sm>
                            "Send back"
                        </Button>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            on_click=cancel
                        >
                            "Cancel"
                        </Button>
                    </div>
                </form>
            </Fold>
        </div>
    }
}

/// The menu that moves a card to another lane without dragging it.
#[component]
fn CardMenu(
    task_id: &'static str,
    title: &'static str,
    lane: LaneId,
    on_move: Option<Callback<(&'static str, LaneId)>>,
) -> impl IntoView {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&variant_classes, MENU_TRIGGER]);
    let label = format!("Move {title}");
    let items = move || {
        let targets = other_lanes_of(lane);
        let items = targets.into_iter().map(move |target| {
            let move_here = move |_| {
                let Some(on_move) = on_move else {
                    return;
                };
                on_move.run((task_id, target.id));
            };
            view! {
                <DropdownMenuItem on_click=move_here>"Move to " {target.label}</DropdownMenuItem>
            }
        });
        items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                class=trigger_class
                attr:data-card-menu=task_id
                attr:aria-label=label
            >
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-44">
                {items}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// What a card shows. A card keeps its lane while it lives: a task that
/// changes lane is drawn by a new card in its new lane, so only its cost
/// changes under it.
#[component]
pub fn TaskCardBody(
    #[prop(into)] task: Signal<Task>,
    #[prop(into, optional)] pressed: Signal<Option<&'static str>>,
    /// The copy under the pointer shows the task and nothing to press.
    #[prop(optional)]
    is_overlay: bool,
    #[prop(into, optional)] on_approve: Option<Callback<&'static str>>,
    #[prop(into, optional)] on_send_back: Option<Callback<(&'static str, String)>>,
    #[prop(into, optional)] on_move: Option<Callback<(&'static str, LaneId)>>,
) -> impl IntoView {
    let current = task.get_untracked();
    let id = current.id;
    let timespan = timespan_of(&current);
    let is_running = current.lane == LaneId::Running;
    let is_in_review = current.lane == LaneId::Review;
    let shows_approval = is_in_review && !is_overlay;
    let shows_approved = current.lane == LaneId::Done && current.was_approved;
    let sent_note = current.note.as_deref();
    let note_line = sent_note.map(sent_back_line_of);
    let cost = move || task.with(|task| format_cost(task.cost_usd));
    let is_approve_pressed = Signal::derive(move || {
        let key = format!("approve-{id}");
        pressed.get() == Some(key.as_str())
    });
    let menu = (!is_overlay).then(|| {
        view! { <CardMenu task_id=id title=current.title lane=current.lane on_move=on_move /> }
    });
    let note = note_line.map(|line| {
        view! { <p class="text-muted-foreground text-xs leading-5">{line}</p> }
    });
    let approved_mark = shows_approved.then(|| {
        view! {
            <span class="ms-auto flex items-center gap-1">
                <CheckIcon class="text-success-foreground size-3.5" />
                "Approved by you"
            </span>
        }
    });
    let approval = shows_approval.then(|| {
        view! {
            <Approval
                task_id=id
                request=current.request
                is_approve_pressed=is_approve_pressed
                on_approve=on_approve
                on_send_back=on_send_back
            />
        }
    });
    view! {
        <div class="flex flex-col gap-2 p-2.5">
            <div class="flex items-center gap-2">
                <AgentChip agent_id=current.agent_id />
                {menu}
            </div>
            <p class="text-[13px] leading-5 font-medium text-pretty">{current.title}</p>
            {note}
            <p class="text-muted-foreground flex items-center gap-2 text-xs">
                <LiveDuration item=timespan is_running=is_running />
                <span aria-hidden="true">"·"</span>
                <span class="tabular-nums">{cost}</span>
                {approved_mark}
            </p>
            {approval}
        </div>
    }
}
