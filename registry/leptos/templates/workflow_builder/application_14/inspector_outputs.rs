use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, Trash2Icon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

/// The rank a row shows: its place among the outputs, or the one it had once it has left.
fn rank_of(outputs: &[BranchOutput], id: &str, kept: usize) -> usize {
    let found = outputs.iter().position(|output| output.id == id);
    let Some(index) = found else {
        return kept;
    };
    index + 1
}

fn can_remove_of(step: &BranchStep) -> bool {
    step.outputs.len() > BRANCH_MIN_OUTPUTS
}

fn focus_add(add_ref: NodeRef<html::Button>) {
    let Some(button) = add_ref.get_untracked() else {
        return;
    };
    let _ = button.focus();
}

/// One output of the branch: its name to edit and the button that removes it.
#[component]
fn OutputRow(
    item: BranchOutput,
    outputs: Signal<Vec<BranchOutput>>,
    can_remove: Signal<bool>,
    on_rename: Callback<(String, String)>,
    on_remove: Callback<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let first_rank = outputs.with_untracked(|outputs| rank_of(outputs, &item.id, outputs.len()));
    let id = StoredValue::new(item.id.clone());
    let kept = StoredValue::new(item);
    let output = Memo::new(move |_| {
        kept.with_value(|kept| outputs.with(|outputs| live_output_of(outputs, kept)))
    });
    let rank = Memo::new(move |_| {
        id.with_value(|id| outputs.with(|outputs| rank_of(outputs, id, first_rank)))
    });
    let label = Signal::derive(move || output.with(|output| output.label.clone()));
    let name_label = move || format!("Name of output {}", rank.get());
    let remove_label = move || output.with(|output| format!("Remove the output {}", output.label));
    let is_disabled = Signal::derive(move || !can_remove.get());
    let rename = Callback::new(move |label: String| {
        let output_id = id.get_value();
        on_rename.run((output_id, label));
    });
    let remove = move |_: ev::MouseEvent| {
        let output_id = id.get_value();
        on_remove.run(output_id);
    };
    view! {
        <li class="-mx-1 overflow-hidden px-1" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center gap-1.5 py-1">
                <Input value=label on_value_change=rename attr:aria-label=name_label />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=is_disabled
                    on_click=remove
                    class="text-muted-foreground shrink-0"
                    attr:aria-label=remove_label
                >
                    <Trash2Icon />
                </Button>
            </div>
        </li>
    }
}

/// The outputs of a branch as a list to edit. A branch keeps at least two, so the last two
/// cannot be removed.
#[component]
pub fn BranchFields(
    #[prop(into)] step: Signal<BranchStep>,
    #[prop(into)] on_add: Callback<()>,
    #[prop(into)] on_rename: Callback<(String, String)>,
    #[prop(into)] on_remove: Callback<String>,
) -> impl IntoView {
    let label_id = use_id();
    let rule_id = use_id();
    let add_ref = NodeRef::<html::Button>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let can_remove = Signal::derive(move || step.with(can_remove_of));
    let outputs = Signal::derive(move || step.with(|step| step.outputs.clone()));
    let rows = use_presence_list(outputs, output_id_of, PresenceMode::Sync);
    // The button that was pressed leaves with its row, so the focus goes to the one that adds a
    // row.
    let remove = Callback::new(move |output_id: String| {
        on_remove.run(output_id);
        request_animation_frame(move || focus_add(add_ref));
    });
    let add = move |_: ev::MouseEvent| on_add.run(());
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex flex-col gap-0.5">
                <span id=label_id.clone() class=LABEL_RECIPE>
                    "Outputs"
                </span>
                <p id=rule_id.clone() class="text-muted-foreground text-xs">
                    "A run takes the output named like its topic, or the last one. A branch keeps at least two"
                </p>
            </div>
            <ul aria-labelledby=label_id aria-describedby=rule_id class="-my-1 flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <OutputRow
                        item=row.item
                        outputs=outputs
                        can_remove=can_remove
                        on_rename=on_rename
                        on_remove=remove
                        presence=row.presence
                        motion=motion
                    />
                </For>
            </ul>
            <button node_ref=add_ref type="button" on:click=add class=ADD_OUTPUT>
                <PlusIcon class="size-3.5" />
                "Add an output"
            </button>
        </div>
    }
}
