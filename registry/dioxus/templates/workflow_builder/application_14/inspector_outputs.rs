use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, Trash2Icon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::LABEL_RECIPE;

use super::model::{BRANCH_MIN_OUTPUTS, BranchOutput, BranchStep};

const ADD_OUTPUT: &str = "hairline-border text-muted-foreground hover:border-foreground/35 hover:text-foreground focus-visible:ring-ring/25 border-foreground/20 flex h-8 w-full cursor-pointer items-center justify-center gap-1.5 rounded-md border-dashed text-[13px] transition-[color,border-color] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn output_id_of(output: &BranchOutput) -> String {
    output.id.clone()
}

/// The output as the branch holds it now, or as the row first drew it once it has left.
fn live_output_of(outputs: &[BranchOutput], kept: &BranchOutput) -> BranchOutput {
    let found = outputs.iter().find(|output| output.id == kept.id);
    let shown = found.unwrap_or(kept);
    shown.clone()
}

/// The rank a row shows: its place among the outputs, or its place in the list once it has
/// left.
fn rank_of(outputs: &[BranchOutput], id: &str, kept: usize) -> usize {
    let found = outputs.iter().position(|output| output.id == id);
    let Some(index) = found else {
        return kept;
    };
    index + 1
}

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

/// One output of the branch: its name to edit and the button that removes it.
#[component]
fn OutputRow(
    output: BranchOutput,
    rank: usize,
    can_remove: bool,
    on_rename: EventHandler<(String, String)>,
    on_remove: EventHandler<String>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let rename_id = output.id.clone();
    let remove_id = output.id.clone();
    let name_label = format!("Name of output {rank}");
    let remove_label = format!("Remove the output {}", output.label);
    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center gap-1.5 py-1",
                Input {
                    value: output.label.clone(),
                    aria_label: name_label,
                    on_value_change: move |label: String| on_rename.call((rename_id.clone(), label)),
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: remove_label,
                    disabled: !can_remove,
                    onclick: move |_| on_remove.call(remove_id.clone()),
                    class: "text-muted-foreground shrink-0",
                    Trash2Icon {}
                }
            }
        }
    }
}

/// The outputs of a branch as a list to edit. A branch keeps at least two, so the last two
/// cannot be removed.
#[component]
pub fn BranchFields(
    step: BranchStep,
    on_add: EventHandler<()>,
    on_rename: EventHandler<(String, String)>,
    on_remove: EventHandler<String>,
) -> Element {
    let label_id = use_id();
    let rule_id = use_id();
    let mut add_node = use_signal(|| None::<Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let can_remove = step.outputs.len() > BRANCH_MIN_OUTPUTS;
    let list = use_presence_list(&step.outputs, output_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let outputs = step.outputs;
    // The button that was pressed leaves with its row, so the focus goes to the one that adds a
    // row.
    let remove = move |output_id: String| {
        on_remove.call(output_id);
        if let Some(node) = add_node() {
            focus_node(node);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex flex-col gap-0.5",
                span { id: label_id.clone(), class: LABEL_RECIPE, "Outputs" }
                p {
                    id: rule_id.clone(),
                    class: "text-muted-foreground text-xs",
                    "A run takes the output named like its topic, or the last one. A branch keeps at least two"
                }
            }
            ul {
                aria_labelledby: label_id,
                aria_describedby: rule_id,
                class: "-my-1 flex flex-col",
                for (index, row) in rows.into_iter().enumerate() {
                    OutputRow {
                        key: "{row.key}",
                        output: live_output_of(&outputs, &row.item),
                        rank: rank_of(&outputs, &row.key, index + 1),
                        can_remove,
                        on_rename,
                        on_remove: remove,
                        presence: row.presence,
                        motion,
                    }
                }
            }
            button {
                r#type: "button",
                onmounted: move |event| add_node.set(Some(event.data())),
                onclick: move |_| on_add.call(()),
                class: ADD_OUTPUT,
                PlusIcon { class: "size-3.5" }
                "Add an output"
            }
        }
    }
}
