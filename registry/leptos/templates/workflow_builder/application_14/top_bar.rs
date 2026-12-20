use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EllipsisIcon, PlayIcon};
use ndekoui_leptos::position::Align;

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
fn SaveMark(
    #[prop(into)] save: Signal<SaveState>,
    #[prop(into)] has_unsaved_changes: Signal<bool>,
) -> impl IntoView {
    let kind = Memo::new(move |_| save_kind_of(save.get(), has_unsaved_changes.get()));
    let is_counting = Signal::derive(move || is_counting_of(kind.get(), save.get().at));
    let now = use_now(SAVED_TICK_MS, is_counting);
    let line = Signal::derive(move || save_line_of(kind.get(), save.get().at, now.get()));
    let dot_class = move || cn(&[SAVE_DOT, save_dot_of(kind.get())]);
    view! {
        <span class="flex shrink-0 items-center gap-1.5">
            <span aria-hidden="true" class=dot_class></span>
            <WordRoll text=line />
        </span>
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
fn PublishSwitch(
    #[prop(into)] is_live: Signal<bool>,
    on_publish: Callback<bool>,
    class: &'static str,
) -> impl IntoView {
    let word = Signal::derive(move || publish_word_of(is_live.get()).to_string());
    let checked = move || is_live.get().to_string();
    let label = move || format!("{}, publish the workflow", word.get());
    let publish = move |_: ev::MouseEvent| on_publish.run(!is_live.get_untracked());
    let track_class = move || cn(&[TRACK, track_of(is_live.get())]);
    let thumb_class = move || cn(&[THUMB, thumb_of(is_live.get())]);
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            role="switch"
            attr:aria-checked=checked
            attr:aria-label=label
            on_click=publish
            class=class
        >
            <span aria-hidden="true" class=track_class>
                <span class=thumb_class></span>
            </span>
            <WordRoll text=word labels=publish_labels() />
        </Button>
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
    #[prop(into)] workflow: Signal<Workflow>,
    #[prop(into)] save: Signal<SaveState>,
    #[prop(into)] has_unsaved_changes: Signal<bool>,
    #[prop(into)] is_live: Signal<bool>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_rename: Callback<String>,
    on_save: Callback<()>,
    on_publish: Callback<bool>,
    on_run: Callback<()>,
) -> impl IntoView {
    let can_save = Signal::derive(move || can_save_of(save.get(), has_unsaved_changes.get()));
    let cannot_save = Signal::derive(move || !can_save.get());
    let is_save_pressed = move || pressed.get() == Some(SAVE_PRESS);
    let name = Signal::derive(move || workflow.with(|workflow| workflow.name.clone()));
    let counts_line = Signal::derive(move || workflow.with(counts_line_of));
    let save_class = Signal::derive(move || {
        let quiet = pressed_quiet_of(is_save_pressed());
        cn(&["hidden @[40rem]:inline-flex", quiet])
    });
    let more_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let more_class = Signal::derive(move || {
        let quiet = pressed_quiet_of(is_save_pressed());
        cn(&[&more_look, "text-muted-foreground @[40rem]:hidden", quiet])
    });
    let run_state = Signal::derive(move || run_state_of(is_running.get()));
    let run_class = Signal::derive(move || {
        let is_run_pressed = pressed.get() == Some(RUN_PRESS);
        pressed_solid_of(is_run_pressed).to_string()
    });
    let save_now = move |_: ev::MouseEvent| on_save.run(());
    let save_from_menu = move |_: ev::MouseEvent| on_save.run(());
    let run = move |_: ev::MouseEvent| on_run.run(());
    view! {
        <header class="@container shrink-0 px-3 py-2">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                <div class="flex min-w-0 flex-1 items-center gap-2.5 @[40rem]:max-w-[45%] @[40rem]:flex-none">
                    <CompanyMark seed=BRAND.name size=CompanyMarkSize::Lg title=BRAND.name />
                    <h1 class="flex min-w-0 text-sm">
                        <NameField
                            value=name
                            label="Workflow name"
                            action="Rename the workflow"
                            on_rename=on_rename
                        />
                    </h1>
                </div>
                <p class=COUNTS_LINE>
                    <span class="min-w-0 truncate tabular-nums">
                        <WordRoll text=counts_line />
                    </span>
                    <SaveMark save=save has_unsaved_changes=has_unsaved_changes />
                </p>
                <div class="flex shrink-0 items-center gap-1.5">
                    <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=cannot_save
                        on_click=save_now
                        class=save_class
                    >
                        "Save"
                    </Button>
                    <PublishSwitch
                        is_live=is_live
                        on_publish=on_publish
                        class="hidden @[40rem]:inline-flex"
                    />
                    <DropdownMenu>
                        <DropdownMenuTrigger attr:aria-label="More actions" class=more_class>
                            <EllipsisIcon />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-48">
                            <DropdownMenuItem disabled=cannot_save on_click=save_from_menu>
                                "Save"
                            </DropdownMenuItem>
                            <DropdownMenuCheckboxItem checked=is_live on_checked_change=on_publish>
                                "Live"
                            </DropdownMenuCheckboxItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=run_state
                        labels=run_labels()
                        idle_icon=|| view! { <PlayIcon /> }
                        on_click=run
                        class=run_class
                    />
                </div>
            </div>
        </header>
    }
}
