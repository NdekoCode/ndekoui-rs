use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, InboxIcon, PlayIcon, PlusIcon};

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

fn bar_class_of(width: &str) -> String {
    format!("bg-foreground/10 h-1.5 rounded-full {width}")
}

fn rise_chip_class_of(offset: &str) -> String {
    format!(
        "chip-3d absolute bottom-[58%] -translate-x-1/2 opacity-0 [--chip:var(--success)] {offset} flex size-[18px] items-center justify-center rounded-full"
    )
}

#[component]
fn RunsArt() -> Element {
    rsx! {
        div { class: "flex h-full w-full flex-col justify-center gap-2.5",
            for (index, width) in RUN_BAR_WIDTHS.iter().copied().enumerate() {
                div { key: "{width}", "data-loop": "row", class: RUN_ROW,
                    span { class: RUN_DOT }
                    span { class: bar_class_of(width) }
                    if index == 0 {
                        span { class: "keycap-3d text-muted-foreground ms-auto flex size-6 shrink-0 items-center justify-center rounded-md",
                            PlayIcon { class: "size-3" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn InboxArt() -> Element {
    rsx! {
        div { class: "relative flex h-full w-full items-center justify-center",
            for offset in RISE_OFFSETS {
                span {
                    key: "{offset}",
                    "data-loop": "rise",
                    class: rise_chip_class_of(offset),
                    CheckIcon { class: "size-3" }
                }
            }
            span { class: "keycap-3d text-muted-foreground flex size-16 items-center justify-center rounded-2xl",
                InboxIcon { class: "size-7" }
            }
        }
    }
}

#[component]
fn ToolsArt() -> Element {
    rsx! {
        div { class: "flex h-full w-full items-center justify-center gap-3",
            for slot in TOOL_SLOTS {
                span { key: "{slot}", class: TOOL_SLOT,
                    span {
                        "data-loop": "slot",
                        "aria-hidden": "true",
                        class: "bg-primary/10 absolute inset-0 rounded-xl opacity-0",
                    }
                    PlusIcon { class: "size-4 opacity-60" }
                }
            }
        }
    }
}

#[component]
fn AgentsArt() -> Element {
    rsx! {
        div { class: "flex h-full w-full items-center justify-center gap-3",
            for slot in AGENT_SLOTS {
                if slot == 0 {
                    span {
                        key: "{slot}",
                        "data-loop": "ghost",
                        class: "opacity-30",
                        MeshTile { seed: "Planner", class: "size-14 rounded-xl" }
                    }
                } else {
                    span { key: "{slot}", class: AGENT_SLOT,
                        PlusIcon { class: "size-4 opacity-60" }
                    }
                }
            }
        }
    }
}

fn art_of(scene_id: SceneId) -> Element {
    match scene_id {
        SceneId::Runs => rsx! {
            RunsArt {}
        },
        SceneId::Inbox => rsx! {
            InboxArt {}
        },
        SceneId::Tools => rsx! {
            ToolsArt {}
        },
        SceneId::Agents => rsx! {
            AgentsArt {}
        },
    }
}

/// The drawing of a scene, its calm loops playing only while `is_playing`.
#[component]
pub fn SceneArt(scene_id: SceneId, is_playing: bool) -> Element {
    let root = use_scene_loops(loops_of(scene_id), is_playing);
    rsx! {
        div {
            "data-ndekoui-scene-loops": root.mark(),
            onmounted: move |event| root.on_mounted(event),
            "aria-hidden": "true",
            class: "h-40 w-full max-w-xs",
            {art_of(scene_id)}
        }
    }
}
