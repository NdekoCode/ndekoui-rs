use leptos::prelude::*;
use ndekoui_leptos::icons::{ArchiveIcon, DownloadIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::text_pattern::is_email_shaped;
use ndekoui_leptos::time::wait_ms;
use ndekoui_leptos::toast::{
    self, PromiseToasts, ToastAction, ToastContent, ToastOptions, ToastResult,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

use super::data::{
    ARCHIVABLE_TASK, ESTIMATE_VALUE, EXPORT_DURATION_MS, INVITE_EMAIL, REPORT_NAME,
    REPORT_RECIPIENT, TEAM_NAME,
};
use super::motion_parts::{MorphText, Swap, fade_presence, height_presence_of};

const INVALID_HINT: &str = "Enter an email address such as name@example.com";

/// A card that names one kind of toast and holds the control that raises
/// it.
#[component]
fn Tile(title: &'static str, line: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div>
                <h2 class="text-sm font-medium">{title}</h2>
                <p class="text-muted-foreground mt-0.5 text-[13px] text-pretty">{line}</p>
            </div>
            <div class="mt-auto">{children()}</div>
        </section>
    }
}

/// An invite form: a valid address raises a success toast, an invalid one
/// a message under the field.
#[component]
pub fn InviteTile() -> impl IntoView {
    let field_id = use_id();
    let error_id = use_id();
    let email = RwSignal::new(INVITE_EMAIL.to_string());
    let is_invalid = RwSignal::new(false);
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let typed = email.get_untracked();
        let trimmed = typed.trim();
        let is_email = is_email_shaped(trimmed);
        if !is_email {
            is_invalid.set(true);
            return;
        }
        is_invalid.set(false);
        let description = format!("They can join {TEAM_NAME} from the email");
        let options = ToastOptions::new().description(description);
        let title = format!("Invite sent to {trimmed}");
        toast::success(title, options);
    };
    let value = Signal::derive(move || email.get());
    let change_email = Callback::new(move |next: String| email.set(next));
    let aria_invalid = move || is_invalid.get().to_string();
    let hint = move || {
        let shows_hint = is_invalid.get();
        shows_hint.then_some(INVALID_HINT)
    };
    let label_for = field_id.clone();
    let described_by = error_id.clone();
    view! {
        <Tile
            title="Success"
            line="The invite lands in an inbox the sender cannot see, so a toast confirms it"
        >
            <form on:submit=send novalidate=true class="flex flex-col gap-1.5">
                <Label attr:r#for=label_for>"Email address"</Label>
                <div class="flex gap-2">
                    <Input
                        id=field_id
                        attr:r#type="email"
                        value=value
                        on_value_change=change_email
                        attr:aria-invalid=aria_invalid
                        aria_describedby=described_by
                    />
                    <Button r#type="submit">"Send invite"</Button>
                </div>
                <p id=error_id aria-live="polite" class="text-destructive-ink text-xs">
                    {hint}
                </p>
            </form>
        </Tile>
    }
}

fn save_estimate_again() {
    let title = format!("Estimate saved as {ESTIMATE_VALUE}");
    toast::success(title, ToastOptions::new());
}

fn show_save_failure() {
    let retry = ToastAction::new("Retry", |_| save_estimate_again());
    let options = ToastOptions::new()
        .description(
            "The connection dropped while saving, the value stays in the field until you retry",
        )
        .action(retry);
    toast::error("Couldn’t save the estimate", options);
}

/// A save that fails: the error toast says why and offers a retry.
#[component]
pub fn EstimateTile() -> impl IntoView {
    view! {
        <Tile
            title="Error with its reason"
            line="A failure says what went wrong in words and offers the way back"
        >
            <div class="flex items-center gap-2">
                <span class="text-muted-foreground w-16 shrink-0 text-[13px]">"Estimate"</span>
                <span class="min-w-0 flex-1 text-[13px] font-medium tabular-nums">
                    {ESTIMATE_VALUE}
                </span>
                <Button variant=ButtonVariant::Outline on_click=move |_| show_save_failure()>
                    "Save"
                </Button>
            </div>
        </Tile>
    }
}

async fn wait_for_export() -> Result<(), ()> {
    wait_ms(EXPORT_DURATION_MS).await;
    Ok(())
}

fn export_label_of(is_exporting: bool) -> &'static str {
    if is_exporting {
        return "Exporting";
    }
    "Export report"
}

fn export_glyph_of(is_exporting: bool) -> AnyView {
    if is_exporting {
        return view! { <LoaderIcon class="animate-spin" /> }.into_any();
    }
    view! { <DownloadIcon /> }.into_any()
}

fn preparing_title() -> impl IntoView {
    let text = format!("Preparing the {REPORT_NAME}");
    view! { <MorphText text=text /> }
}

fn ready_title() -> impl IntoView {
    let text = format!("{REPORT_NAME} is ready");
    view! { <MorphText text=text /> }
}

/// An export that takes a moment: one toast shows it running, then
/// becomes its result.
#[component]
pub fn ExportTile() -> impl IntoView {
    let is_exporting = RwSignal::new(false);
    let start_export = move |_: leptos::ev::MouseEvent| {
        is_exporting.set(true);
        let loading = ToastContent::view(preparing_title);
        let ready = ToastContent::view(ready_title);
        let description = format!("Sent to {REPORT_RECIPIENT} as a PDF");
        let success = ToastResult::new(ready).description(description);
        let toasts = PromiseToasts::new()
            .loading(loading)
            .success(success)
            .finally(move || is_exporting.set(false));
        toast::promise(wait_for_export(), toasts);
    };
    let swap_key = Signal::derive(move || is_exporting.get().to_string());
    let label = Signal::derive(move || {
        let current = is_exporting.get();
        let label = export_label_of(current);
        label.to_string()
    });
    view! {
        <Tile
            title="Loading, then the result"
            line="One toast follows the work and becomes its outcome when it ends"
        >
            <Button variant=ButtonVariant::Outline disabled=is_exporting on_click=start_export>
                <Swap swap_key=swap_key>{move || export_glyph_of(is_exporting.get())}</Swap>
                <AnimatedSize axis=SizeAxis::Width>
                    <MorphText text=label />
                </AnimatedSize>
            </Button>
        </Tile>
    }
}

/// The task row, or once archived the note that restores it: the row
/// folds closed as it leaves, the note fades in its place.
#[component]
fn TaskPane(
    is_archived: bool,
    presence: PresenceRow,
    on_archive: Callback<leptos::ev::MouseEvent>,
    on_restore: Callback<leptos::ev::MouseEvent>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    if is_archived {
        let presence = use_row_presence(presence, fade_presence());
        return view! {
            <div style=move || presence.style() node_ref=presence.node()>
                <div class="hairline-border border-foreground/20 text-muted-foreground flex h-10 items-center justify-between gap-2 rounded-lg border-dashed ps-3 pe-1 text-[13px]">
                    <span class="truncate">{ARCHIVABLE_TASK.key} " is archived"</span>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=on_restore>
                        <RotateCcwIcon />
                        "Restore"
                    </Button>
                </div>
            </div>
        }
        .into_any();
    }
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="hairline-ring ring-border flex h-10 items-center gap-2.5 rounded-lg ps-3 pe-1">
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {ARCHIVABLE_TASK.key}
                </span>
                <span class="min-w-0 flex-1 truncate text-[13px]">{ARCHIVABLE_TASK.title}</span>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=on_archive>
                    <ArchiveIcon />
                    "Archive"
                </Button>
            </div>
        </div>
    }
    .into_any()
}

/// A task archived at once, with an undo toast that brings it back.
#[component]
pub fn ArchiveTile() -> impl IntoView {
    let is_archived = RwSignal::new(false);
    let restore = Callback::new(move |_: leptos::ev::MouseEvent| is_archived.set(false));
    let archive = Callback::new(move |_: leptos::ev::MouseEvent| {
        is_archived.set(true);
        let description = format!("{} {}", ARCHIVABLE_TASK.key, ARCHIVABLE_TASK.title);
        let undo = ToastAction::new("Undo", move |_| is_archived.set(false));
        let options = ToastOptions::new().description(description).action(undo);
        toast::message("Task archived", options);
    });
    let swap = use_swap(is_archived, |archived: &bool| *archived);
    view! {
        <Tile
            title="Undo"
            line="A reversible action runs at once and keeps a way back for a few seconds"
        >
            <AnimatedSize>
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <TaskPane
                        is_archived=row.item
                        presence=row.presence
                        on_archive=archive
                        on_restore=restore
                    />
                </For>
            </AnimatedSize>
        </Tile>
    }
}
