use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, FileTextIcon, ReceiptIcon, UploadIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
}

/// A titled part of the form, with an optional note beside the title.
#[component]
fn Section(
    #[prop(into)] title: ViewFn,
    #[prop(into, optional)] aside: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let aside = aside.map(|aside| aside.run());

    view! {
        <div class="flex flex-col gap-2">
            <div class="flex min-h-5 items-center justify-between gap-3">
                {title.run()}
                {aside}
            </div>
            {children()}
        </div>
    }
}

#[component]
fn ToolTile(tool: AgentTool) -> impl IntoView {
    if let Some(brand) = tool.brand {
        return view! { <BrandTile brand=brand size=BrandTileSize::Lg /> }.into_any();
    }
    view! {
        <span aria-hidden="true" class=TILE>
            <ReceiptIcon class="size-4" />
        </span>
    }
    .into_any()
}

#[component]
fn ToolRow(
    tool: AgentTool,
    #[prop(into)] is_on: Signal<bool>,
    on_action: Callback<BuilderAction>,
) -> impl IntoView {
    let set_on = Callback::new(move |is_on: bool| {
        on_action.run(BuilderAction::ToolSet { id: tool.id, is_on });
    });

    view! {
        <li class="flex items-center gap-3 py-2">
            <ToolTile tool=tool />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="text-[13px] leading-5 font-medium">{tool.name}</p>
                <p class="text-muted-foreground text-xs">{tool.allows}</p>
            </div>
            <Switch checked=is_on on_checked_change=set_on attr:aria-label=tool.name />
        </li>
    }
}

#[component]
fn FileRow(
    #[prop(into)] file: Signal<LiveFile>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let first = file.get_untracked();
    let id = first.id;
    let name = first.name;
    let progress_label = format!("Uploading {name}");
    let remove_label = format!("Remove {name}");
    let progress = Memo::new(move |_| file.with(|file| file.progress));
    let is_done = Memo::new(move |_| file.with(is_indexed));
    let is_uploading = Signal::derive(move || !is_done.get());
    let shows_check = move || is_done.get();
    let value_now = move || progress.get().to_string();
    let fill = move || fill_of(progress.get());
    let state_key = Signal::derive(move || is_done.get().to_string());
    let state_word = move || file.with(file_state_of);

    view! {
        <div class="flex items-center gap-3 px-1 py-1.5">
            <span aria-hidden="true" class=TILE>
                <FileTextIcon class="size-4" />
            </span>
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="flex items-baseline gap-2">
                    <span class="truncate text-[13px]">{name}</span>
                    <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                        {first.size}
                    </span>
                </p>
                <Fold open=is_uploading>
                    <div
                        role="progressbar"
                        aria-label=progress_label
                        aria-valuemin="0"
                        aria-valuemax="100"
                        aria-valuenow=value_now
                        class=PROGRESS
                    >
                        <div style=fill class=PROGRESS_FILL></div>
                    </div>
                </Fold>
            </div>
            <span class=FILE_STATE>
                <Swap swap_key=state_key>
                    <span class="flex items-center gap-1">
                        <Show when=shows_check>
                            <CheckIcon class="text-success-foreground size-3.5" />
                        </Show>
                        {state_word}
                    </span>
                </Swap>
            </span>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=move |_| on_remove.run(id)
                class="text-muted-foreground"
            >
                <XIcon />
            </Button>
        </div>
    }
}

/// One file's row, folding in as it comes and out as it goes.
#[component]
fn FileItem(
    fallback: LiveFile,
    list: PresenceList<&'static str, LiveFile>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let key = fallback.id;
    let file = Memo::new(move |_| {
        let found = item_in(&list, &key);
        found.unwrap_or(fallback)
    });

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <FileRow file=file on_remove=on_remove />
        </li>
    }
}

/// The draft's settings: the model, the instructions, the tools it may
/// use and the files it reads.
#[component]
pub fn Configure(
    #[prop(into)] state: Signal<BuilderState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<BuilderAction>,
    on_add_file: Callback<()>,
) -> impl IntoView {
    let instructions_id = use_id();
    let label_for = instructions_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let model_values = Signal::derive(move || {
        let model_id = state.with(|state| state.model_id);
        vec![model_id.value().to_string()]
    });
    let instructions = Signal::derive(move || state.with(|state| state.instructions.clone()));
    let count = Memo::new(move |_| state.with(|state| state.instructions.chars().count()));
    let count_class = move || cn(&[COUNT, count_tone_of(count.get())]);
    let count_line = move || format!("{} of {INSTRUCTIONS_LIMIT} characters", count.get());
    let max_length = INSTRUCTIONS_LIMIT.to_string();
    let files = Memo::new(move |_| state.with(|state| state.files.clone()));
    let has_no_files = move || files.with(Vec::is_empty);
    let list = use_presence_list(files, file_id_of, PresenceMode::Sync);
    let cannot_add_file = Signal::derive(move || {
        let next = state.with(next_sample_file_of);
        next.is_none()
    });
    let add_class = Signal::derive(move || {
        let is_add_pressed = pressed.get() == Some("add-file");
        cn(&["self-start", pressed_quiet_of(is_add_pressed)])
    });
    let change_model = Callback::new(move |next_values: Vec<String>| {
        let Some(picked) = picked_model_of(&next_values) else {
            return;
        };
        on_action.run(BuilderAction::Model(picked));
    });
    let type_instructions = Callback::new(move |text: String| {
        on_action.run(BuilderAction::Instructed(text));
    });
    let remove_file = Callback::new(move |id: &'static str| {
        on_action.run(BuilderAction::FileRemoved(id));
    });
    // Built inside the group, so each item finds it.
    let model_items = move || {
        let items = MODELS.iter().map(|model| {
            view! {
                <ToggleGroupItem value=model.id.value() class=MODEL_ITEM>
                    <BrandTile brand=model.brand />
                    <span class="flex min-w-0 flex-col leading-tight">
                        <span class="text-foreground truncate text-[13px]">{model.name}</span>
                        <span class="text-muted-foreground truncate text-[11px] font-normal">
                            {model.hint}
                        </span>
                    </span>
                </ToggleGroupItem>
            }
        });
        items.collect_view()
    };
    let tool_rows = move || {
        let rows = TOOLS.iter().map(|tool| {
            let id = tool.id;
            let is_on = Memo::new(move |_| state.with(|state| state.tools.is_on(id)));
            view! { <ToolRow tool=*tool is_on=is_on on_action=on_action /> }
        });
        rows.collect_view()
    };
    let instructions_label = move || {
        view! { <Label attr:r#for=label_for.clone()>"Instructions"</Label> }
    };
    let count_note = move || {
        view! { <span class=count_class>{count_line}</span> }
    };

    view! {
        <div class="flex flex-col gap-6">
            <Section
                title=|| view! { <h2 class="text-[13px] font-medium">"Model"</h2> }
                aside=|| view! { <Badge variant=BadgeVariant::Secondary>"Illustrative hints"</Badge> }
            >
                <ToggleGroup
                    attr:aria-label="Model"
                    value=model_values
                    on_value_change=change_model
                    travel=true
                    indicator_class=THUMB
                    class=MODEL_GROUP
                >
                    {model_items}
                </ToggleGroup>
            </Section>

            <Section title=instructions_label aside=count_note>
                <Textarea
                    attr:id=instructions_id
                    attr:maxlength=max_length
                    value=instructions
                    on_value_change=type_instructions
                    class="min-h-24"
                />
            </Section>

            <Section title=|| view! { <h2 class="text-[13px] font-medium">"What it may use"</h2> }>
                <ul class="flex flex-col">{tool_rows}</ul>
            </Section>

            <Section title=|| view! { <h2 class="text-[13px] font-medium">"Knowledge"</h2> }>
                <Show when=has_no_files>
                    <p class="text-muted-foreground text-[13px]">
                        "No file yet. The agent answers from its instructions alone."
                    </p>
                </Show>
                <ul class="-mx-1 flex flex-col">
                    <For each=move || list.rows() key=|row| row.key let:row>
                        <FileItem
                            fallback=row.item
                            list=list
                            presence=row.presence
                            motion=motion
                            on_remove=remove_file
                        />
                    </For>
                </ul>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=cannot_add_file
                    on_click=move |_| on_add_file.run(())
                    class=add_class
                >
                    <UploadIcon />
                    "Add a sample file"
                </Button>
            </Section>
        </div>
    }
}
