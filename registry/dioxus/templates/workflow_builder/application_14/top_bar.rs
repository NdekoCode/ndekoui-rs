use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EllipsisIcon, PlayIcon};
use ndekoui_dioxus::position::Align;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger,
};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use super::data::BRAND;
use super::flow::counts_of;
use super::model::Workflow;
use super::name_field::NameField;
use super::session::{SaveState, SaveStatus};

const MINUTE_MS: f64 = 60_000.0;

/// How often the line "Saved 3 min ago" looks at the time.
const SAVED_TICK_MS: u64 = 15_000;

const PUBLISH_WORDS: [&str; 2] = ["Draft", "Live"];

const SAVE_DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

const TRACK: &str =
    "flex h-3 w-5 shrink-0 items-center rounded-full p-0.5 transition-colors duration-200";

const THUMB: &str = "bg-primary-foreground size-2 rounded-full transition-[translate] duration-200 ease-(--ease-out-strong)";

const COUNTS_LINE: &str = "text-muted-foreground order-last flex w-full min-w-0 items-center gap-3 ps-9.5 text-xs @[40rem]:order-none @[40rem]:w-auto @[40rem]:flex-1 @[40rem]:ps-0";

const SAVE_PRESS: &str = "save";

const RUN_PRESS: &str = "run";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveKind {
    Saving,
    Unsaved,
    Saved,
}

fn save_dot_of(kind: SaveKind) -> &'static str {
    match kind {
        SaveKind::Saving => "bg-info animate-pulse",
        SaveKind::Unsaved => "bg-warning",
        SaveKind::Saved => "bg-success",
    }
}

fn run_labels() -> MorphLabels {
    MorphLabels::new("Test run", "Running", "Test run")
}

fn save_kind_of(save: SaveState, has_unsaved_changes: bool) -> SaveKind {
    if save.status == SaveStatus::Saving {
        return SaveKind::Saving;
    }
    if has_unsaved_changes {
        return SaveKind::Unsaved;
    }
    SaveKind::Saved
}

/// The save the sample data starts from has no time of its own: it reads as two minutes old.
fn saved_line_of(at: Option<f64>, now: f64) -> String {
    let Some(at) = at else {
        return "Saved 2 min ago".to_string();
    };
    let elapsed = now - at;
    let minutes = (elapsed / MINUTE_MS).floor();
    if minutes < 1.0 {
        return "Saved just now".to_string();
    }
    format!("Saved {minutes} min ago")
}

fn save_line_of(kind: SaveKind, at: Option<f64>, now: f64) -> String {
    if kind == SaveKind::Saving {
        return "Saving".to_string();
    }
    if kind == SaveKind::Unsaved {
        return "Unsaved changes".to_string();
    }
    saved_line_of(at, now)
}

fn is_counting_of(kind: SaveKind, at: Option<f64>) -> bool {
    let is_saved = kind == SaveKind::Saved;
    let has_time = at.is_some();
    is_saved && has_time
}

/// Only this line reads the clock, and only once a save of this session has a time to count from.
#[component]
fn SaveMark(save: SaveState, has_unsaved_changes: bool) -> Element {
    let kind = save_kind_of(save, has_unsaved_changes);
    let is_counting = is_counting_of(kind, save.at);
    let now = use_now(SAVED_TICK_MS, is_counting);
    let line = save_line_of(kind, save.at, now());
    let dot_class = cn(&[SAVE_DOT, save_dot_of(kind)]);
    rsx! {
        span { class: "flex shrink-0 items-center gap-1.5",
            span { "aria-hidden": "true", class: dot_class }
            WordRoll { text: line }
        }
    }
}

fn counts_line_of(workflow: &Workflow) -> String {
    let counts = counts_of(workflow);
    let steps = count_of(counts.steps, "step", Some("steps"));
    if counts.branches == 0 {
        return steps;
    }
    let branches = count_of(counts.branches, "branch", Some("branches"));
    format!("{steps}, {branches}")
}

fn publish_word_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Draft"
}

fn track_of(is_live: bool) -> &'static str {
    if is_live {
        return "bg-success";
    }
    "bg-foreground/20"
}

fn thumb_of(is_live: bool) -> &'static str {
    if is_live {
        return "translate-x-2";
    }
    "translate-x-0"
}

fn publish_labels() -> Vec<String> {
    let words = PUBLISH_WORDS.map(String::from);
    Vec::from(words)
}

/// A button that is a switch: it reads Draft, a press makes it read Live, and the tool bar confirms
/// it in words.
#[component]
fn PublishSwitch(is_live: bool, on_publish: EventHandler<bool>, class: &'static str) -> Element {
    let word = publish_word_of(is_live);
    let label = format!("{word}, publish the workflow");
    let track_class = cn(&[TRACK, track_of(is_live)]);
    let thumb_class = cn(&[THUMB, thumb_of(is_live)]);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            role: "switch",
            "aria-checked": "{is_live}",
            aria_label: label,
            onclick: move |_| on_publish.call(!is_live),
            class,
            span { "aria-hidden": "true", class: track_class,
                span { class: thumb_class }
            }
            WordRoll { text: word, labels: publish_labels() }
        }
    }
}

fn run_state_of(is_running: bool) -> MorphState {
    if is_running {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn can_save_of(save: SaveState, has_unsaved_changes: bool) -> bool {
    let is_saving = save.status == SaveStatus::Saving;
    has_unsaved_changes && !is_saving
}

/// Under 640px of its own width, Save and Publish go into one menu and the counts move to a line
/// of their own.
#[component]
pub fn TopBar(
    workflow: Workflow,
    save: SaveState,
    has_unsaved_changes: bool,
    is_live: bool,
    is_running: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_rename: EventHandler<String>,
    on_save: EventHandler<()>,
    on_publish: EventHandler<bool>,
    on_run: EventHandler<()>,
) -> Element {
    let can_save = can_save_of(save, has_unsaved_changes);
    let is_save_pressed = pressed == Some(SAVE_PRESS);
    let quiet = pressed_quiet_of(is_save_pressed);
    let save_class = cn(&["hidden @[40rem]:inline-flex", quiet]);
    let more_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let more_class = cn(&[&more_look, "text-muted-foreground @[40rem]:hidden", quiet]);
    let is_run_pressed = pressed == Some(RUN_PRESS);
    let run_class = pressed_solid_of(is_run_pressed);
    let counts_line = counts_line_of(&workflow);
    let run_state = run_state_of(is_running);
    rsx! {
        header { class: "@container shrink-0 px-3 py-2",
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                div { class: "flex min-w-0 flex-1 items-center gap-2.5 @[40rem]:max-w-[45%] @[40rem]:flex-none",
                    CompanyMark {
                        seed: BRAND.name,
                        size: CompanyMarkSize::Lg,
                        title: BRAND.name,
                    }
                    h1 { class: "flex min-w-0 text-sm",
                        NameField {
                            value: workflow.name.clone(),
                            label: "Workflow name",
                            action: "Rename the workflow",
                            on_rename,
                        }
                    }
                }
                p { class: COUNTS_LINE,
                    span { class: "min-w-0 truncate tabular-nums",
                        WordRoll { text: counts_line }
                    }
                    SaveMark { save, has_unsaved_changes }
                }
                div { class: "flex shrink-0 items-center gap-1.5",
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay,
                        label: "Replay",
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: !can_save,
                        onclick: move |_| on_save.call(()),
                        class: save_class,
                        "Save"
                    }
                    PublishSwitch {
                        is_live,
                        on_publish,
                        class: "hidden @[40rem]:inline-flex",
                    }
                    DropdownMenu {
                        DropdownMenuTrigger { aria_label: "More actions", class: more_class, EllipsisIcon {} }
                        DropdownMenuContent { align: Align::End, class: "w-48",
                            DropdownMenuItem {
                                disabled: !can_save,
                                onclick: move |_| on_save.call(()),
                                "Save"
                            }
                            DropdownMenuCheckboxItem {
                                checked: is_live,
                                on_checked_change: move |checked: bool| on_publish.call(checked),
                                "Live"
                            }
                        }
                    }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: run_state,
                        labels: run_labels(),
                        idle_icon: rsx! {
                            PlayIcon {}
                        },
                        onclick: move |_| on_run.call(()),
                        class: run_class,
                    }
                }
            }
        }
    }
}
