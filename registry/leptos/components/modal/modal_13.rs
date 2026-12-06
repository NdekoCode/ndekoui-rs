use std::borrow::Cow;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleCheckIcon, ClockIcon, CreditCardIcon, DownloadIcon, FolderIcon, LayersIcon,
    RotateCcwIcon, Trash2Icon, UsersIcon,
};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::row_variants_of;
use super::parts::people::WORKSPACE_NAME;
use super::parts::swap::Swap;

struct Consequence {
    id: &'static str,
    glyph: fn(&'static str) -> AnyView,
    text: &'static str,
}

fn folder_glyph(class: &'static str) -> AnyView {
    view! { <FolderIcon class=class /> }.into_any()
}

fn users_glyph(class: &'static str) -> AnyView {
    view! { <UsersIcon class=class /> }.into_any()
}

fn clock_glyph(class: &'static str) -> AnyView {
    view! { <ClockIcon class=class /> }.into_any()
}

fn credit_card_glyph(class: &'static str) -> AnyView {
    view! { <CreditCardIcon class=class /> }.into_any()
}

const CONSEQUENCES: [Consequence; 4] = [
    Consequence {
        id: "projects",
        glyph: folder_glyph,
        text: "12 projects and their 1,240 tasks are deleted",
    },
    Consequence {
        id: "members",
        glyph: users_glyph,
        text: "18 members lose access at once",
    },
    Consequence {
        id: "time",
        glyph: clock_glyph,
        text: "Time logs, timesheets and reports are erased",
    },
    Consequence {
        id: "billing",
        glyph: credit_card_glyph,
        text: "The Team plan stops at the end of the billing period",
    },
];

const DELETE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Delete workspace"),
    working: Cow::Borrowed("Deleting"),
    done: Cow::Borrowed("Deleted"),
};

const EXPORT_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Export the data first"),
    working: Cow::Borrowed("Preparing the export"),
    done: Cow::Borrowed("Export sent by e-mail"),
};

const WORKSPACE_GEM: &str = "--gem:var(--primary)";

const CONSEQUENCE_GLYPH: &str = "text-destructive-ink/80 mt-0.5 size-4 shrink-0";

fn shown_state_of(state: ActionState, is_deleted: bool) -> ActionState {
    if is_deleted {
        return ActionState::Done;
    }
    state
}

#[component]
fn WorkspaceCard() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border flex items-center gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <span
                style=WORKSPACE_GEM
                class="gem-plate flex size-10 shrink-0 items-center justify-center rounded-lg"
            >
                <LayersIcon class="size-5" stroke_width=2.0 />
            </span>
            <div class="flex min-w-0 flex-col gap-0.5">
                <div class="flex items-center gap-2">
                    <p class="truncate text-sm font-medium">{WORKSPACE_NAME}</p>
                    <Chip color="var(--primary)">"Team plan"</Chip>
                </div>
                <p class="text-muted-foreground truncate text-xs tabular-nums">
                    "18 members · 12 projects · since March 2024"
                </p>
            </div>
        </div>
    }
}

#[component]
fn ConsequenceList() -> impl IntoView {
    view! {
        <ul
            aria-label="What deleting does"
            class="bg-destructive/[0.05] flex flex-col gap-2.5 rounded-xl p-3.5"
        >
            <For each=move || CONSEQUENCES.iter() key=|consequence| consequence.id let:consequence>
                <li class="flex items-start gap-2.5 text-[13px]">
                    {(consequence.glyph)(CONSEQUENCE_GLYPH)}
                    {consequence.text}
                </li>
            </For>
        </ul>
    }
}

#[component]
fn DeleteWorkspaceContent() -> impl IntoView {
    let typed_name = RwSignal::new(String::new());
    let is_deleted = RwSignal::new(false);
    let deletion = use_timed_action();
    let exporting = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let field_id = use_id();
    let hint_id = use_id();
    let label_for = field_id.clone();
    let described_by = hint_id.clone();
    let is_match = Signal::derive(move || typed_name.with(|name| name.trim() == WORKSPACE_NAME));
    let match_key = Signal::derive(move || is_match.get().to_string());
    let deletion_state = deletion.state();
    let is_delete_disabled = Signal::derive(move || {
        let is_idle = deletion_state.get() == ActionState::Idle;
        is_idle && !is_match.get()
    });
    let is_locked = Signal::derive(move || {
        let is_busy = deletion.is_busy();
        is_busy || is_deleted.get()
    });
    let shown_state =
        Signal::derive(move || shown_state_of(deletion_state.get(), is_deleted.get()));
    let deleted = use_presence(is_deleted, row_variants);
    let value = Signal::derive(move || typed_name.get());
    let change_typed_name = move |value: String| typed_name.set(value);
    let mark_deleted = move || is_deleted.set(true);
    let delete_workspace = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_still_there = !is_deleted.get_untracked();
        let can_delete = is_match.get_untracked() && is_still_there;
        if !can_delete {
            return;
        }
        deletion.run(mark_deleted);
    };
    let export_data = move |_| exporting.run(|| {});
    let restore = move |_| {
        is_deleted.set(false);
        typed_name.set(String::new());
    };
    let title = format!("Delete the {WORKSPACE_NAME} workspace");
    let deleted_text =
        format!("{WORKSPACE_NAME} is deleted. It stays restorable from Settings until 5 December");
    view! {
        <form on:submit=delete_workspace class="flex flex-col gap-4">
            <ModalHeader>
                <ModalTitle>{title}</ModalTitle>
                <ModalDescription>
                    "It goes for everyone in it. Owners can restore it for 30 days, then it is gone for good"
                </ModalDescription>
            </ModalHeader>
            <WorkspaceCard />
            <ConsequenceList />
            <ActionButton
                r#type="button"
                variant=ButtonVariant::Link
                size=ButtonSize::Sm
                state=exporting.state()
                labels=EXPORT_LABELS
                idle_icon=|| view! { <DownloadIcon /> }
                on_click=export_data
                class="-ml-1 self-start px-1"
            />
            <div class="flex flex-col gap-1.5">
                <label for=label_for class="text-[13px]">
                    "Type "
                    <span class="font-medium">{WORKSPACE_NAME}</span>
                    " to confirm"
                </label>
                <div class="relative">
                    <Input
                        id=field_id
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                        value=value
                        disabled=is_locked
                        aria_describedby=described_by
                        attr:placeholder=WORKSPACE_NAME
                        on_value_change=change_typed_name
                        class="pr-9"
                    />
                    <Swap
                        swap_key=match_key
                        class="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2"
                    >
                        <Show when=move || is_match.get()>
                            <CircleCheckIcon class="text-success-foreground size-4" />
                        </Show>
                    </Swap>
                </div>
                <p id=hint_id class="text-muted-foreground text-xs">
                    "The name is case sensitive"
                </p>
            </div>
            <Show when=move || deleted.is_mounted()>
                <div style=move || deleted.style() node_ref=deleted.node()>
                    <div class="bg-foreground/[0.03] flex items-center gap-3 rounded-xl p-3">
                        <p class="min-w-0 flex-1 text-[13px]">{deleted_text.clone()}</p>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=restore>
                            <RotateCcwIcon />
                            "Restore"
                        </Button>
                    </div>
                </div>
            </Show>
            <ModalFooter>
                <ModalCloseButton r#type="button" variant=ButtonVariant::Ghost>
                    "Cancel"
                </ModalCloseButton>
                <ActionButton
                    r#type="submit"
                    variant=ButtonVariant::Destructive
                    state=shown_state
                    labels=DELETE_LABELS
                    idle_icon=|| view! { <Trash2Icon /> }
                    disabled=is_delete_disabled
                />
            </ModalFooter>
        </form>
    }
}

/// Deleting a workspace: what goes with it, an export first, and its name
/// typed to confirm, with a way to restore it after.
#[component]
pub fn Modal13() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open delete workspace" size=ModalSize::Md>
            <DeleteWorkspaceContent />
        </ModalPreview>
    }
}
