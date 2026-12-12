use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MessageSquareTextIcon, MousePointerIcon};

use super::parts::delay::delay_while;
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::avatar::Avatar;

/// The task the subtasks branch from, and the person who owns it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowTask {
    pub title: &'static str,
    /// Their picture is drawn from this name.
    pub owner: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowSubtask {
    pub id: &'static str,
    pub title: &'static str,
    pub role: &'static str,
    pub assignee: &'static str,
    pub note_count: usize,
}

/// The person whose cursor moves a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowCursor {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Home,
    Held,
    Carried,
    Landed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorState {
    Waiting,
    Near,
    Moved,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Beat {
    is_branched: bool,
    has_cards: bool,
    card: CardState,
    cursor: CursorState,
}

/// Where a card stands and how long it takes to get there.
#[derive(Clone, Debug, PartialEq)]
struct Pose {
    translate: String,
    rotate: String,
    scale: &'static str,
    duration: &'static str,
}

const TASK_PX: usize = 56;

const ROWS_TOP_PX: usize = 68;

const ROW_PX: usize = 48;

const ROW_PITCH_PX: usize = 56;

const CARD_STAGGER_MS: u64 = 110;

/// The branches to the subtasks start once the trunk is down, one after
/// the other.
const BRANCH_AFTER_MS: u64 = 200;

const BRANCH_STAGGER_MS: u64 = 100;

/// A card never lies quite straight once it is put down.
const TILTS_DEG: [f64; 4] = [-1.2, 0.9, -0.7, 1.1];

const REST: Beat = Beat {
    is_branched: true,
    has_cards: true,
    card: CardState::Landed,
    cursor: CursorState::Moved,
};

const GONE: Beat = Beat {
    is_branched: false,
    has_cards: false,
    card: CardState::Landed,
    cursor: CursorState::Gone,
};

const EMPTY: Beat = Beat {
    card: CardState::Home,
    cursor: CursorState::Waiting,
    ..GONE
};

const BRANCHED: Beat = Beat {
    is_branched: true,
    ..EMPTY
};

const SETTLED: Beat = Beat {
    has_cards: true,
    ..BRANCHED
};

const NEAR: Beat = Beat {
    cursor: CursorState::Near,
    ..SETTLED
};

const HELD: Beat = Beat {
    card: CardState::Held,
    ..NEAR
};

const CARRIED: Beat = Beat {
    cursor: CursorState::Moved,
    card: CardState::Carried,
    ..SETTLED
};

const CARD: &str = "bg-card hairline-ring ring-border absolute left-5 h-12 w-[calc(50%-26px)] rounded-lg opacity-0 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[translate,rotate,scale,opacity] ease-(--ease-in-out-strong) data-[shown=true]:opacity-100";

const LINE: &str = "bg-foreground/15 absolute left-2";

const DRAWN_DOWN: &str = "w-px origin-top scale-y-0 transition-[scale,opacity] duration-200 ease-(--ease-out-strong) data-[drawn=true]:scale-y-100";

const DRAWN_ACROSS: &str = "h-px w-3 origin-left scale-x-0 transition-[scale,opacity] duration-200 ease-(--ease-out-strong) data-[drawn=true]:scale-x-100";

const SLOT_CLASS: &str = "hairline-border border-foreground/25 text-muted-foreground data-[aimed=true]:border-primary/60 data-[aimed=true]:bg-primary/[0.06] absolute right-1 flex h-12 w-[calc(50%-26px)] items-center justify-center rounded-lg border-dashed text-[11px] transition-[border-color,background-color,opacity] duration-200 data-[filled=true]:opacity-0";

const LIFT_CLASS: &str = "absolute inset-0 rounded-[inherit] opacity-0 shadow-[0_4px_8px_-2px_rgb(0_0_0/0.06),0_12px_32px_-4px_rgb(0_0_0/0.12)] transition-opacity duration-200 data-[lifted=true]:opacity-100";

const CURSOR_CLASS: &str = "pointer-events-none absolute left-5 z-10 h-12 w-[calc(50%-26px)] opacity-0 transition-[translate,opacity] ease-(--ease-in-out-strong) data-[seen=true]:opacity-100";

const TASK_CLASS: &str = "bg-card hairline-ring ring-border absolute top-0 left-0 flex h-14 w-[66%] items-center gap-2 rounded-xl px-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The round ends on the card in the air above its slot: the first frame,
/// back at rest, is the drop.
fn beats() -> Vec<SceneFrame<Beat>> {
    vec![
        SceneFrame {
            state: REST,
            hold_ms: 2800,
        },
        SceneFrame {
            state: GONE,
            hold_ms: 420,
        },
        SceneFrame {
            state: EMPTY,
            hold_ms: 260,
        },
        SceneFrame {
            state: BRANCHED,
            hold_ms: 520,
        },
        SceneFrame {
            state: SETTLED,
            hold_ms: 900,
        },
        SceneFrame {
            state: NEAR,
            hold_ms: 820,
        },
        SceneFrame {
            state: HELD,
            hold_ms: 300,
        },
        SceneFrame {
            state: CARRIED,
            hold_ms: 980,
        },
    ]
}

fn row_top_of(index: usize) -> usize {
    let rows_down = index * ROW_PITCH_PX;
    ROWS_TOP_PX + rows_down
}

fn row_middle_of(index: usize) -> usize {
    let half_row = ROW_PX / 2;
    row_top_of(index) + half_row
}

fn branch_delay_of(index: usize) -> u64 {
    let stagger = index as u64 * BRANCH_STAGGER_MS;
    BRANCH_AFTER_MS + stagger
}

fn tilt_of(index: usize) -> f64 {
    let slot = index % TILTS_DEG.len();
    TILTS_DEG[slot]
}

fn hidden_home(duration: &'static str) -> Pose {
    Pose {
        translate: "0px -6px".to_string(),
        rotate: "0deg".to_string(),
        scale: "1",
        duration,
    }
}

fn settled_pose_of(is_shown: bool, tilt: f64) -> Pose {
    if is_shown {
        return Pose {
            translate: "0px 0px".to_string(),
            rotate: format!("{tilt}deg"),
            scale: "1",
            duration: "320ms",
        };
    }
    hidden_home("200ms")
}

/// The pose of the card the cursor moves. Hidden at home it goes back
/// without a transition: it returns from the slot while nobody can see it.
fn moved_pose_of(card: CardState, is_shown: bool, tilt: f64, carry: &str) -> Pose {
    match card {
        CardState::Held => Pose {
            translate: "0px -2px".to_string(),
            rotate: "1.5deg".to_string(),
            scale: "1.03",
            duration: "240ms",
        },
        CardState::Carried => Pose {
            translate: carry.to_string(),
            rotate: "1.5deg".to_string(),
            scale: "1.03",
            duration: "900ms",
        },
        CardState::Landed => Pose {
            translate: carry.to_string(),
            rotate: "-0.6deg".to_string(),
            scale: "1",
            duration: "280ms",
        },
        CardState::Home => home_pose_of(is_shown, tilt),
    }
}

fn home_pose_of(is_shown: bool, tilt: f64) -> Pose {
    if is_shown {
        return settled_pose_of(true, tilt);
    }
    hidden_home("0ms")
}

fn pose_style_of(pose: &Pose) -> String {
    let Pose {
        translate,
        rotate,
        scale,
        duration,
    } = pose;
    format!("translate:{translate};rotate:{rotate};scale:{scale};transition-duration:{duration}")
}

/// Where the cursor is and how long it takes to get there.
fn cursor_pose_of(cursor: CursorState, carry: &str) -> String {
    match cursor {
        CursorState::Near => "translate:0px 0px;transition-duration:700ms".to_string(),
        CursorState::Moved => format!("translate:{carry};transition-duration:900ms"),
        CursorState::Gone => format!("translate:{carry};transition-duration:260ms"),
        CursorState::Waiting => "translate:34px 40px;transition-duration:0ms".to_string(),
    }
}

fn is_cursor_seen(cursor: CursorState) -> bool {
    let is_near = cursor == CursorState::Near;
    let has_moved = cursor == CursorState::Moved;
    is_near || has_moved
}

fn is_lifted(card: CardState) -> bool {
    let is_held = card == CardState::Held;
    let is_carried = card == CardState::Carried;
    is_held || is_carried
}

fn is_still_in_list(card: CardState) -> bool {
    let is_home = card == CardState::Home;
    let is_held = card == CardState::Held;
    is_home || is_held
}

/// How far the last card travels to its slot: half the stage across, and
/// up to the row its slot is on.
fn carry_of(last_index: usize, slot_index: usize) -> String {
    let rows_up = last_index - slot_index;
    let up = rows_up * ROW_PITCH_PX;
    format!("calc(50cqw + 2px) -{up}px")
}

fn subtask_count_of(count: usize) -> String {
    if count == 1 {
        return "1 subtask".to_string();
    }
    format!("{count} subtasks")
}

fn label_of(task: &FlowTask, subtasks: &[FlowSubtask], cursor: &FlowCursor) -> String {
    let titles: Vec<&str> = subtasks.iter().map(|subtask| subtask.title).collect();
    let Some(moved) = titles.last() else {
        return task.title.to_string();
    };
    let list = titles.join(", ");
    let title = task.title;
    let name = cursor.name;
    format!("{title} branches into {list}. {name} moves {moved} to the next slot")
}

#[component]
fn SubtaskFace(subtask: FlowSubtask) -> impl IntoView {
    view! {
        <span class="flex h-full flex-col justify-center gap-1 px-2.5">
            <span class="truncate text-xs leading-4 font-medium">{subtask.title}</span>
            <span class="text-muted-foreground flex items-center gap-1.5 text-[11px] leading-4">
                <Avatar seed=subtask.assignee class="size-4" />
                <span class="min-w-0 flex-1 truncate">{subtask.role}</span>
                <MessageSquareTextIcon class="size-3 shrink-0" />
                <span class="tabular-nums">{subtask.note_count}</span>
            </span>
        </span>
    }
}

#[component]
fn NamedCursor(
    cursor: FlowCursor,
    #[prop(into)] state: Signal<CursorState>,
    carry: String,
    top: usize,
) -> impl IntoView {
    let color = series_color_of(cursor.series);
    let seen = move || is_cursor_seen(state.get()).to_string();
    let style = move || {
        let pose = cursor_pose_of(state.get(), &carry);
        format!("top:{top}px;{pose}")
    };
    view! {
        <span data-seen=seen style=style class=CURSOR_CLASS>
            <span class="absolute top-[55%] left-[38%] flex items-start">
                <MousePointerIcon class="size-4 fill-current" attr:style=format!("color:{color}") />
                <span
                    style=format!("--gem:{color}")
                    class="gem-plate mt-3 rounded-full px-2 py-0.5 text-[11px] leading-4 font-medium whitespace-nowrap"
                >
                    {cursor.name}
                </span>
            </span>
        </span>
    }
}

/// A task branches into its subtasks, drawn as cards on a short tree.
/// A named cursor picks up the last card and carries it to the empty slot
/// next to the one before. It holds off screen and in a hidden tab, and
/// rests with the card in its slot under reduced motion.
#[component]
fn TaskFlow(
    task: FlowTask,
    /// The cursor moves the last one into the empty slot.
    subtasks: &'static [FlowSubtask],
    cursor: FlowCursor,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let beat = use_scene_frames(beats(), play.is_playing, play.is_still);
    let count = subtasks.len();
    let last_index = count.saturating_sub(1);
    let slot_index = count.saturating_sub(2);
    let carry = carry_of(last_index, slot_index);
    let stage_height = row_top_of(last_index) + ROW_PX;
    let trunk_height = row_middle_of(slot_index) - TASK_PX;
    let slot_middle = row_middle_of(slot_index);
    let last_trunk_height = row_middle_of(last_index) - slot_middle;
    let slot_top = row_top_of(slot_index);
    let cursor_top = row_top_of(last_index);
    let is_branched = move || beat.get().is_branched;
    let is_last_drawn = move || {
        let shown = beat.get();
        let is_last_in_list = is_still_in_list(shown.card);
        shown.is_branched && is_last_in_list
    };
    let is_slot_filled = move || {
        let shown = beat.get();
        let has_landed = shown.card == CardState::Landed;
        shown.has_cards && has_landed
    };
    let is_slot_aimed = move || beat.get().card == CardState::Carried;
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["@container relative w-full max-w-[26rem]", &caller_class])
    };
    let branches = subtasks
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let is_drawn = move || {
                let shown = beat.get();
                let is_last = index == last_index;
                let leads_to_card = !is_last || is_still_in_list(shown.card);
                shown.is_branched && leads_to_card
            };
            let style = move || {
                let top = row_middle_of(index);
                let delay = delay_while(is_drawn(), branch_delay_of(index));
                format!("top:{top}px;{delay}")
            };
            view! {
                <span data-drawn=move || is_drawn().to_string() style=style class=cn(&[LINE, DRAWN_ACROSS])></span>
            }
        })
        .collect_view();
    let cards = subtasks
        .iter()
        .enumerate()
        .map(|(index, subtask)| {
            let tilt = tilt_of(index);
            let delay_ms = index as u64 * CARD_STAGGER_MS;
            let top = row_top_of(index);
            let has_cards = move || beat.get().has_cards;
            let shown = move || has_cards().to_string();
            let is_last = index == last_index;
            if is_last {
                let carry = carry.clone();
                let style = move || {
                    let shown = beat.get();
                    let pose = moved_pose_of(shown.card, shown.has_cards, tilt, &carry);
                    let pose = pose_style_of(&pose);
                    let is_home = shown.card == CardState::Home;
                    let is_entering = shown.has_cards && is_home;
                    let delay = delay_while(is_entering, delay_ms);
                    format!("top:{top}px;{pose};{delay}")
                };
                let lifted = move || is_lifted(beat.get().card).to_string();
                return view! {
                    <span data-shown=shown style=style class=cn(&[CARD, "z-5"])>
                        <span data-lifted=lifted class=LIFT_CLASS></span>
                        <SubtaskFace subtask=*subtask />
                    </span>
                }
                .into_any();
            }
            let style = move || {
                let is_shown = has_cards();
                let pose = settled_pose_of(is_shown, tilt);
                let pose = pose_style_of(&pose);
                let delay = delay_while(is_shown, delay_ms);
                format!("top:{top}px;{pose};{delay}")
            };
            view! {
                <span data-shown=shown style=style class=CARD>
                    <SubtaskFace subtask=*subtask />
                </span>
            }
            .into_any()
        })
        .collect_view();
    let cursor_state = Signal::derive(move || beat.get().cursor);
    view! {
        <div
            node_ref=play.node_ref
            role="img"
            aria-label=label_of(&task, subtasks, &cursor)
            style=format!("height:{stage_height}px")
            class=root_class
        >
            <div class=TASK_CLASS>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] leading-5 font-medium">{task.title}</span>
                    <span class="text-muted-foreground text-[11px] leading-4">{subtask_count_of(count)}</span>
                </span>
                <Avatar seed=task.owner class="size-6" />
            </div>
            <span
                data-drawn=move || is_branched().to_string()
                style=format!("top:{TASK_PX}px;height:{trunk_height}px")
                class=cn(&[LINE, DRAWN_DOWN])
            ></span>
            <span
                data-drawn=move || is_last_drawn().to_string()
                style=format!("top:{slot_middle}px;height:{last_trunk_height}px")
                class=cn(&[LINE, DRAWN_DOWN, "data-[drawn=true]:delay-150"])
            ></span>
            {branches}
            <span
                data-aimed=move || is_slot_aimed().to_string()
                data-filled=move || is_slot_filled().to_string()
                style=format!("top:{slot_top}px")
                class=SLOT_CLASS
            >
                "Next up"
            </span>
            {cards}
            <NamedCursor cursor=cursor state=cursor_state carry=carry top=cursor_top />
        </div>
    }
}

const TASK: FlowTask = FlowTask {
    title: "Launch pricing page",
    owner: "Ines Moreau",
};

const SUBTASKS: [FlowSubtask; 3] = [
    FlowSubtask {
        id: "plans",
        title: "Plan table",
        role: "Design",
        assignee: "Maya Okafor",
        note_count: 2,
    },
    FlowSubtask {
        id: "faq",
        title: "Write the FAQ",
        role: "Copy",
        assignee: "Jonas Weber",
        note_count: 1,
    },
    FlowSubtask {
        id: "checkout",
        title: "Wire checkout",
        role: "Build",
        assignee: "Priya Nair",
        note_count: 3,
    },
];

const CURSOR: FlowCursor = FlowCursor {
    name: "Ines",
    series: SeriesSlot::Five,
};

/// A launch task branching into three subtasks, a teammate moving the
/// last one into the next slot.
#[component]
pub fn Illustration06() -> impl IntoView {
    view! { <TaskFlow task=TASK subtasks=&SUBTASKS cursor=CURSOR /> }
}
