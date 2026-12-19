use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, InboxIcon, PlayIcon, PlusIcon};

use crate::components::ui::mesh_tile::MeshTile;

use super::data::SceneId;
use super::use_scene_loops::{SceneLoop, use_scene_loops};

// An empty slot that invites an addition is the only dashed hairline of the
// system: each class below starts with it.

const RUN_ROW: &str = "hairline-border border-dashed border-foreground/20 flex h-10 items-center gap-3 rounded-lg px-3";

const RUN_DOT: &str =
    "hairline-border border-dashed border-foreground/20 size-4 shrink-0 rounded-full";

const TOOL_SLOT: &str = "hairline-border border-dashed border-foreground/20 text-muted-foreground relative flex size-14 items-center justify-center rounded-xl";

const AGENT_SLOT: &str = "hairline-border border-dashed border-foreground/20 text-muted-foreground flex size-14 items-center justify-center rounded-xl";

const RUN_BAR_WIDTHS: [&str; 3] = ["w-3/5", "w-2/5", "w-1/3"];

const AGENT_SLOTS: [u32; 3] = [0, 1, 2];

const TOOL_SLOTS: [u32; 4] = [0, 1, 2, 3];

const RISE_OFFSETS: [&str; 3] = ["start-[28%]", "start-1/2", "start-[72%]"];

const BREATH: &str = r#"[{"opacity":0.45},{"opacity":1},{"opacity":0.45}]"#;

const RISE: &str = r#"[{"opacity":0,"transform":"translateY(10px) scale(0.9)"},{"opacity":1,"transform":"translateY(0) scale(1)","offset":0.3},{"opacity":0,"transform":"translateY(-26px) scale(1)"}]"#;

const LIGHT: &str =
    r#"[{"opacity":0},{"opacity":1,"offset":0.25},{"opacity":0,"offset":0.5},{"opacity":0}]"#;

const GHOST: &str = r#"[{"opacity":0.3,"transform":"scale(0.97)"},{"opacity":0.75,"transform":"scale(1)"},{"opacity":0.3,"transform":"scale(0.97)"}]"#;

const RUNS_LOOPS: &[SceneLoop] = &[SceneLoop {
    selector: r#"[data-loop="row"]"#,
    keyframes: BREATH,
    duration: 3600.0,
    stagger: 600.0,
}];

const INBOX_LOOPS: &[SceneLoop] = &[SceneLoop {
    selector: r#"[data-loop="rise"]"#,
    keyframes: RISE,
    duration: 3200.0,
    stagger: 1000.0,
}];

const TOOLS_LOOPS: &[SceneLoop] = &[SceneLoop {
    selector: r#"[data-loop="slot"]"#,
    keyframes: LIGHT,
    duration: 3200.0,
    stagger: 800.0,
}];

const AGENTS_LOOPS: &[SceneLoop] = &[SceneLoop {
    selector: r#"[data-loop="ghost"]"#,
    keyframes: GHOST,
    duration: 3600.0,
    stagger: 0.0,
}];

fn loops_of(scene_id: SceneId) -> &'static [SceneLoop] {
    match scene_id {
        SceneId::Runs => RUNS_LOOPS,
        SceneId::Inbox => INBOX_LOOPS,
        SceneId::Tools => TOOLS_LOOPS,
        SceneId::Agents => AGENTS_LOOPS,
    }
}

fn run_row_of(index: usize, width: &'static str) -> impl IntoView {
    let bar_class = format!("bg-foreground/10 h-1.5 rounded-full {width}");
    let is_first = index == 0;
    let play = is_first.then(|| {
        view! {
            <span class="keycap-3d text-muted-foreground ms-auto flex size-6 shrink-0 items-center justify-center rounded-md">
                <PlayIcon class="size-3" />
            </span>
        }
    });
    view! {
        <div data-loop="row" class=RUN_ROW>
            <span class=RUN_DOT />
            <span class=bar_class />
            {play}
        </div>
    }
}

#[component]
fn RunsArt() -> impl IntoView {
    let rows = move || {
        let rows = RUN_BAR_WIDTHS.iter().copied().enumerate();
        let rows = rows.map(|(index, width)| run_row_of(index, width));
        rows.collect_view()
    };
    view! { <div class="flex h-full w-full flex-col justify-center gap-2.5">{rows}</div> }
}

fn rise_chip_of(offset: &'static str) -> impl IntoView {
    let class = format!(
        "chip-3d absolute bottom-[58%] -translate-x-1/2 opacity-0 [--chip:var(--success)] {offset} flex size-[18px] items-center justify-center rounded-full"
    );
    view! {
        <span data-loop="rise" class=class>
            <CheckIcon class="size-3" />
        </span>
    }
}

#[component]
fn InboxArt() -> impl IntoView {
    let chips = move || {
        let chips = RISE_OFFSETS.iter().copied().map(rise_chip_of);
        chips.collect_view()
    };
    view! {
        <div class="relative flex h-full w-full items-center justify-center">
            {chips}
            <span class="keycap-3d text-muted-foreground flex size-16 items-center justify-center rounded-2xl">
                <InboxIcon class="size-7" />
            </span>
        </div>
    }
}

fn tool_slot_of() -> impl IntoView {
    view! {
        <span class=TOOL_SLOT>
            <span
                data-loop="slot"
                aria-hidden="true"
                class="bg-primary/10 absolute inset-0 rounded-xl opacity-0"
            />
            <PlusIcon class="size-4 opacity-60" />
        </span>
    }
}

#[component]
fn ToolsArt() -> impl IntoView {
    let slots = move || {
        let slots = TOOL_SLOTS.iter().map(|_| tool_slot_of());
        slots.collect_view()
    };
    view! { <div class="flex h-full w-full items-center justify-center gap-3">{slots}</div> }
}

fn agent_slot_of(slot: u32) -> AnyView {
    if slot == 0 {
        return view! {
            <span data-loop="ghost" class="opacity-30">
                <MeshTile seed="Planner" class="size-14 rounded-xl" />
            </span>
        }
        .into_any();
    }
    view! {
        <span class=AGENT_SLOT>
            <PlusIcon class="size-4 opacity-60" />
        </span>
    }
    .into_any()
}

#[component]
fn AgentsArt() -> impl IntoView {
    let slots = move || {
        let slots = AGENT_SLOTS.iter().copied().map(agent_slot_of);
        slots.collect_view()
    };
    view! { <div class="flex h-full w-full items-center justify-center gap-3">{slots}</div> }
}

fn art_of(scene_id: SceneId) -> AnyView {
    match scene_id {
        SceneId::Runs => view! { <RunsArt /> }.into_any(),
        SceneId::Inbox => view! { <InboxArt /> }.into_any(),
        SceneId::Tools => view! { <ToolsArt /> }.into_any(),
        SceneId::Agents => view! { <AgentsArt /> }.into_any(),
    }
}

/// The drawing of a scene, its calm loops playing only while `is_playing`.
#[component]
pub fn SceneArt(scene_id: SceneId, is_playing: Signal<bool>) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    use_scene_loops(root, loops_of(scene_id), is_playing);
    view! {
        <div node_ref=root aria-hidden="true" class="h-40 w-full max-w-xs">
            {art_of(scene_id)}
        </div>
    }
}
