use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArchiveIcon, DownloadIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::text_pattern::is_email_shaped;
use ndekoui_dioxus::time::wait_ms;
use ndekoui_dioxus::toast::{
    self, PromiseToasts, ToastAction, ToastContent, ToastOptions, ToastResult,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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
fn Tile(title: &'static str, line: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div {
                h2 { class: "text-sm font-medium", "{title}" }
                p { class: "text-muted-foreground mt-0.5 text-[13px] text-pretty",
                    "{line}"
                }
            }
            div { class: "mt-auto", {children} }
        }
    }
}

/// An invite form: a valid address raises a success toast, an invalid one
/// a message under the field.
#[component]
pub fn InviteTile() -> Element {
    let field_id = use_id();
    let error_id = use_id();
    let mut email = use_signal(|| INVITE_EMAIL.to_string());
    let mut is_invalid = use_signal(|| false);
    let send = move |event: FormEvent| {
        event.prevent_default();
        let typed = email.peek().clone();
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
    let invalid = is_invalid();
    rsx! {
        Tile {
            title: "Success",
            line: "The invite lands in an inbox the sender cannot see, so a toast confirms it",
            form {
                onsubmit: send,
                novalidate: true,
                class: "flex flex-col gap-1.5",
                Label { r#for: field_id.clone(), "Email address" }
                div { class: "flex gap-2",
                    Input {
                        id: field_id,
                        r#type: "email",
                        value: "{email}",
                        on_value_change: move |next: String| email.set(next),
                        aria_invalid: "{invalid}",
                        aria_describedby: error_id.clone(),
                    }
                    Button { r#type: "submit", "Send invite" }
                }
                p {
                    id: error_id,
                    aria_live: "polite",
                    class: "text-destructive-ink text-xs",
                    if invalid {
                        "{INVALID_HINT}"
                    }
                }
            }
        }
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
pub fn EstimateTile() -> Element {
    rsx! {
        Tile {
            title: "Error with its reason",
            line: "A failure says what went wrong in words and offers the way back",
            div { class: "flex items-center gap-2",
                span { class: "text-muted-foreground w-16 shrink-0 text-[13px]", "Estimate" }
                span { class: "min-w-0 flex-1 text-[13px] font-medium tabular-nums",
                    "{ESTIMATE_VALUE}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| show_save_failure(),
                    "Save"
                }
            }
        }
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

fn export_glyph_of(is_exporting: bool) -> Element {
    if is_exporting {
        return rsx! {
            LoaderIcon { class: "animate-spin" }
        };
    }
    rsx! {
        DownloadIcon {}
    }
}

fn preparing_title() -> Element {
    let text = format!("Preparing the {REPORT_NAME}");
    rsx! {
        MorphText { text }
    }
}

fn ready_title() -> Element {
    let text = format!("{REPORT_NAME} is ready");
    rsx! {
        MorphText { text }
    }
}

/// An export that takes a moment: one toast shows it running, then
/// becomes its result.
#[component]
pub fn ExportTile() -> Element {
    let mut is_exporting = use_signal(|| false);
    let start_export = move |_: MouseEvent| {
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
    let exporting = is_exporting();
    let swap_key = exporting.to_string();
    let label = export_label_of(exporting);
    rsx! {
        Tile {
            title: "Loading, then the result",
            line: "One toast follows the work and becomes its outcome when it ends",
            Button {
                variant: ButtonVariant::Outline,
                disabled: exporting,
                onclick: start_export,
                Swap { swap_key, {export_glyph_of(exporting)} }
                AnimatedSize { axis: SizeAxis::Width,
                    MorphText { text: label }
                }
            }
        }
    }
}

/// The task row, or once archived the note that restores it: the row
/// folds closed as it leaves, the note fades in its place.
#[component]
fn TaskPane(
    is_archived: bool,
    presence: PresenceRow,
    on_archive: EventHandler<MouseEvent>,
    on_restore: EventHandler<MouseEvent>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = task_motion_of(is_archived, should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    if is_archived {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "hairline-border border-foreground/20 text-muted-foreground flex h-10 items-center justify-between gap-2 rounded-lg border-dashed ps-3 pe-1 text-[13px]",
                    span { class: "truncate", "{ARCHIVABLE_TASK.key} is archived" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: on_restore,
                        RotateCcwIcon {}
                        "Restore"
                    }
                }
            }
        };
    }
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "hairline-ring ring-border flex h-10 items-center gap-2.5 rounded-lg ps-3 pe-1",
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{ARCHIVABLE_TASK.key}"
                }
                span { class: "min-w-0 flex-1 truncate text-[13px]", "{ARCHIVABLE_TASK.title}" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: on_archive,
                    ArchiveIcon {}
                    "Archive"
                }
            }
        }
    }
}

/// The archived note only fades; the task row folds open and closed, or
/// only fades under reduced motion.
fn task_motion_of(is_archived: bool, should_reduce_motion: bool) -> PresenceMotion {
    if is_archived {
        return fade_presence();
    }
    height_presence_of(should_reduce_motion)
}

fn restore_task(is_archived: Signal<bool>) {
    let mut archived = is_archived;
    archived.set(false);
}

/// A task archived at once, with an undo toast that brings it back.
#[component]
pub fn ArchiveTile() -> Element {
    let mut is_archived = use_signal(|| false);
    let archive = move |_: MouseEvent| {
        is_archived.set(true);
        let description = format!("{} {}", ARCHIVABLE_TASK.key, ARCHIVABLE_TASK.title);
        let undo = ToastAction::new("Undo", move |_| restore_task(is_archived));
        let options = ToastOptions::new().description(description).action(undo);
        toast::message("Task archived", options);
    };
    let archived = is_archived();
    let swap = use_swap(&archived, |archived: &bool| *archived);
    let panes = swap.rows();
    rsx! {
        Tile {
            title: "Undo",
            line: "A reversible action runs at once and keeps a way back for a few seconds",
            AnimatedSize {
                for pane in panes {
                    TaskPane {
                        key: "{pane.key}",
                        is_archived: pane.item,
                        presence: pane.presence,
                        on_archive: archive,
                        on_restore: move |_| restore_task(is_archived),
                    }
                }
            }
        }
    }
}
