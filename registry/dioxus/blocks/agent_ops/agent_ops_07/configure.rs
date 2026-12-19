use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, FileTextIcon, ReceiptIcon, UploadIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{AgentTool, INSTRUCTIONS_LIMIT, MODELS, ModelId, TOOLS};
use super::session::{BuilderAction, BuilderState, LiveFile, is_indexed, next_sample_file_of};

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const MODEL_GROUP: &str =
    "bg-foreground/[0.04] grid w-full grid-cols-2 gap-1 rounded-xl p-1 @xl:grid-cols-4";

const MODEL_ITEM: &str = "h-auto min-w-0 justify-start gap-2 rounded-lg px-2 py-2 text-start";

const COUNT: &str = "text-xs tabular-nums transition-colors duration-200";

const TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const PROGRESS: &str = "bg-foreground/[0.06] mt-1 h-1 overflow-hidden rounded-full";

const PROGRESS_FILL: &str = "bg-primary h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)";

const FILE_STATE: &str =
    "text-muted-foreground flex w-[4.5rem] shrink-0 justify-end text-xs tabular-nums";

/// The count turns to the warning tone in the last tenth of the room.
const NEAR_LIMIT: usize = INSTRUCTIONS_LIMIT * 9 / 10;

fn count_tone_of(count: usize) -> &'static str {
    let is_near_limit = count >= NEAR_LIMIT;
    if is_near_limit {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn fill_of(progress: u32) -> String {
    let share = f64::from(progress) / 100.0;
    format!("transform:scaleX({share})")
}

fn file_state_of(file: &LiveFile) -> String {
    if is_indexed(file) {
        return String::from("Indexed");
    }
    format!("{}%", file.progress)
}

/// The look of a quiet control the demonstration presses.
fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

/// The model a change presses: the first of `next_values`, when it is one
/// of the models.
fn picked_model_of(next_values: &[String]) -> Option<ModelId> {
    let next_value = next_values.first()?;
    let model = MODELS
        .iter()
        .find(|candidate| candidate.id.value() == next_value.as_str())?;
    Some(model.id)
}

fn file_id_of(file: &LiveFile) -> &'static str {
    file.id
}

/// A titled part of the form, with an optional note beside the title.
#[component]
fn Section(title: Element, aside: Option<Element>, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex min-h-5 items-center justify-between gap-3",
                {title}
                {aside}
            }
            {children}
        }
    }
}

#[component]
fn ToolTile(tool: AgentTool) -> Element {
    if let Some(brand) = tool.brand {
        return rsx! {
            BrandTile { brand, size: BrandTileSize::Lg }
        };
    }
    rsx! {
        span { "aria-hidden": "true", class: TILE,
            ReceiptIcon { class: "size-4" }
        }
    }
}

#[component]
fn ToolRow(tool: AgentTool, is_on: bool, on_action: EventHandler<BuilderAction>) -> Element {
    let set_on = move |is_on: bool| {
        on_action.call(BuilderAction::ToolSet { id: tool.id, is_on });
    };

    rsx! {
        li { class: "flex items-center gap-3 py-2",
            ToolTile { tool }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "text-[13px] leading-5 font-medium", "{tool.name}" }
                p { class: "text-muted-foreground text-xs", "{tool.allows}" }
            }
            Switch {
                checked: is_on,
                on_checked_change: set_on,
                aria_label: tool.name,
            }
        }
    }
}

#[component]
fn FileRow(file: LiveFile, on_remove: EventHandler<&'static str>) -> Element {
    let is_done = is_indexed(&file);
    let is_uploading = !is_done;
    let state_word = file_state_of(&file);
    let state_key = is_done.to_string();
    let fill = fill_of(file.progress);
    let progress_label = format!("Uploading {}", file.name);
    let remove_label = format!("Remove {}", file.name);
    let id = file.id;

    rsx! {
        div { class: "flex items-center gap-3 px-1 py-1.5",
            span { "aria-hidden": "true", class: TILE,
                FileTextIcon { class: "size-4" }
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "flex items-baseline gap-2",
                    span { class: "truncate text-[13px]", "{file.name}" }
                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                        "{file.size}"
                    }
                }
                Fold { open: is_uploading,
                    div {
                        role: "progressbar",
                        aria_label: progress_label,
                        aria_valuemin: "0",
                        aria_valuemax: "100",
                        aria_valuenow: "{file.progress}",
                        class: PROGRESS,
                        div { style: fill, class: PROGRESS_FILL }
                    }
                }
            }
            span { class: FILE_STATE,
                Swap { swap_key: state_key,
                    span { class: "flex items-center gap-1",
                        if is_done {
                            CheckIcon { class: "text-success-foreground size-3.5" }
                        }
                        "{state_word}"
                    }
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: move |_| on_remove.call(id),
                class: "text-muted-foreground",
                XIcon {}
            }
        }
    }
}

/// One file's row, folding in as it comes and out as it goes.
#[component]
fn FileItem(
    file: LiveFile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FileRow { file, on_remove }
        }
    }
}

/// The draft's settings: the model, the instructions, the tools it may
/// use and the files it reads.
#[component]
pub fn Configure(
    state: BuilderState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<BuilderAction>,
    on_add_file: EventHandler<()>,
) -> Element {
    let instructions_id = use_id();
    let label_for = instructions_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let model_values = vec![state.model_id.value().to_string()];
    let count = state.instructions.chars().count();
    let count_class = cn(&[COUNT, count_tone_of(count)]);
    let has_no_files = state.files.is_empty();
    let next_file = next_sample_file_of(&state);
    let cannot_add_file = next_file.is_none();
    let list = use_presence_list(&state.files, file_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let is_add_pressed = pressed == Some("add-file");
    let add_class = cn(&["self-start", pressed_quiet_of(is_add_pressed)]);
    let tools = state.tools;
    let change_model = move |next_values: Vec<String>| {
        let Some(picked) = picked_model_of(&next_values) else {
            return;
        };
        on_action.call(BuilderAction::Model(picked));
    };
    let remove_file = move |id: &'static str| on_action.call(BuilderAction::FileRemoved(id));

    rsx! {
        div { class: "flex flex-col gap-6",
            Section {
                title: rsx! {
                    h2 { class: "text-[13px] font-medium", "Model" }
                },
                aside: rsx! {
                    Badge { variant: BadgeVariant::Secondary, "Illustrative hints" }
                },
                ToggleGroup {
                    aria_label: "Model",
                    value: model_values,
                    on_value_change: change_model,
                    travel: true,
                    indicator_class: THUMB,
                    class: MODEL_GROUP,
                    for model in MODELS.iter().copied() {
                        ToggleGroupItem {
                            key: "{model.name}",
                            value: model.id.value(),
                            class: MODEL_ITEM,
                            BrandTile { brand: model.brand }
                            span { class: "flex min-w-0 flex-col leading-tight",
                                span { class: "text-foreground truncate text-[13px]",
                                    "{model.name}"
                                }
                                span { class: "text-muted-foreground truncate text-[11px] font-normal",
                                    "{model.hint}"
                                }
                            }
                        }
                    }
                }
            }

            Section {
                title: rsx! {
                    Label { r#for: label_for, "Instructions" }
                },
                aside: rsx! {
                    span { class: count_class, "{count} of {INSTRUCTIONS_LIMIT} characters" }
                },
                Textarea {
                    id: instructions_id,
                    maxlength: "{INSTRUCTIONS_LIMIT}",
                    value: state.instructions.clone(),
                    on_value_change: move |text: String| on_action.call(BuilderAction::Instructed(text)),
                    class: "min-h-24",
                }
            }

            Section {
                title: rsx! {
                    h2 { class: "text-[13px] font-medium", "What it may use" }
                },
                ul { class: "flex flex-col",
                    for tool in TOOLS.iter().copied() {
                        ToolRow {
                            key: "{tool.name}",
                            tool,
                            is_on: tools.is_on(tool.id),
                            on_action,
                        }
                    }
                }
            }

            Section {
                title: rsx! {
                    h2 { class: "text-[13px] font-medium", "Knowledge" }
                },
                if has_no_files {
                    p { class: "text-muted-foreground text-[13px]",
                        "No file yet. The agent answers from its instructions alone."
                    }
                }
                ul { class: "-mx-1 flex flex-col",
                    for row in rows {
                        FileItem {
                            key: "{row.key}",
                            file: row.item,
                            presence: row.presence,
                            motion,
                            on_remove: remove_file,
                        }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: cannot_add_file,
                    onclick: move |_| on_add_file.call(()),
                    class: add_class,
                    UploadIcon {}
                    "Add a sample file"
                }
            }
        }
    }
}
