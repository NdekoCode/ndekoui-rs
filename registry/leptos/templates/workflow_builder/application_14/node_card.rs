use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CopyPlusIcon, EllipsisIcon, PencilIcon, Trash2Icon};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::model::{Step, kind_word_of};
use super::name_field::RenameInput;
use super::node_tile::StepTile;
use super::run::{StepRun, StepStatus};
use super::state_mark::{StateMark, state_words_of};

const CARD: &str = "bg-card relative flex h-(--step-height) w-(--step-width) items-center rounded-xl transition-[translate,box-shadow,opacity,scale,background-color] duration-200 ease-(--ease-out-strong)";

/// A step that was just added grows into its place. The others were there already and do not play it.
const ARRIVAL: &str = "starting:scale-95 starting:opacity-0";

const RESTING: &str = "shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A step at work lifts by a pixel, under a hairline of the primary colour.
const LIFTED: &str = "-translate-y-px shadow-[0_4px_10px_-3px_rgb(0_0_0/0.14)]";

/// A note of the run takes the place of the kind with a fade. The kind itself is simply there when
/// the page loads.
const NOTE_FADE: &str = "transition-opacity duration-300 starting:opacity-0";

const RENAMING: &str = "ring-primary/60 gap-2.5 px-2.5 ring-2";

const OVERLINE: &str = "min-w-0 flex-1 truncate text-[11px] leading-4";

const MENU_TRIGGER: &str = "text-muted-foreground absolute end-1.5 bottom-1.5 size-6";

const BUTTON: &str = "focus-visible:ring-ring focus-visible:ring-offset-background flex h-full min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-xl px-2.5 text-start outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

fn is_at_work(status: Option<StepStatus>) -> bool {
    let is_running = status == Some(StepStatus::Running);
    let is_retrying = status == Some(StepStatus::Retrying);
    is_running || is_retrying
}

fn ring_of(is_selected: bool, status: Option<StepStatus>) -> &'static str {
    if is_selected {
        return "ring-primary/60 ring-2";
    }
    if is_at_work(status) {
        return "hairline-ring ring-primary";
    }
    if status == Some(StepStatus::Failed) {
        return "hairline-ring ring-destructive/50";
    }
    if status == Some(StepStatus::Waiting) {
        return "hairline-ring ring-warning/70";
    }
    "hairline-ring ring-border"
}

fn lift_of(status: Option<StepStatus>) -> &'static str {
    if is_at_work(status) {
        return LIFTED;
    }
    RESTING
}

fn note_fade_of(has_note: bool) -> &'static str {
    if has_note {
        return NOTE_FADE;
    }
    ""
}

fn standing_of(status: Option<StepStatus>) -> &'static str {
    if status == Some(StepStatus::Skipped) {
        return "opacity-50";
    }
    "opacity-100"
}

fn arrival_of(is_arrived: bool) -> &'static str {
    if is_arrived {
        return ARRIVAL;
    }
    ""
}

fn overline_tone_of(status: Option<StepStatus>) -> &'static str {
    if status == Some(StepStatus::Failed) {
        return "text-destructive-ink";
    }
    if status == Some(StepStatus::Waiting) {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn status_of(step_run: Option<&StepRun>) -> Option<StepStatus> {
    let step_run = step_run?;
    Some(step_run.status)
}

fn note_of(step_run: Option<&StepRun>) -> Option<String> {
    let step_run = step_run?;
    step_run.note.clone()
}

/// The note of the run, else the kind of the step.
fn overline_of(step: &Step, note: Option<String>) -> String {
    if let Some(note) = note {
        return note;
    }
    let kind = kind_word_of(step.kind());
    kind.to_string()
}

/// "Tool: Find the order, step 4 of 10, Refund branch, done in 0.7s".
fn name_of(
    step: &Step,
    position: usize,
    total: usize,
    branch_label: Option<&str>,
    step_run: Option<&StepRun>,
) -> String {
    let kind = kind_word_of(step.kind());
    let title = format!("{kind}: {}", step.name());
    let place = format!("step {position} of {total}");
    let mut parts = vec![title, place];
    if let Some(label) = branch_label {
        parts.push(format!("{label} branch"));
    }
    let state = state_words_of(step_run);
    parts.push(state);
    parts.join(", ")
}

fn is_remove_key(key: &str) -> bool {
    let is_delete = key == "Delete";
    let is_backspace = key == "Backspace";
    is_delete || is_backspace
}

fn is_focus_visible(event: &ev::FocusEvent) -> bool {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    let matched = element.matches(":focus-visible");
    matched.unwrap_or_default()
}

fn focus_pressed(event: &ev::MouseEvent) {
    let target = event.current_target();
    let control = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
    let Some(control) = control else {
        return;
    };
    let _ = control.focus();
}

/// The actions of a step. After one of them the focus goes where the action leads: the field, the
/// copy, the step before.
#[component]
fn NodeMenu(
    #[prop(into)] name: Signal<String>,
    on_rename: Callback<()>,
    on_duplicate: Callback<()>,
    on_remove: Callback<()>,
) -> impl IntoView {
    let trigger_label = move || format!("Actions for {}", name.get());
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&look, MENU_TRIGGER]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=trigger_label class=trigger_class>
                <EllipsisIcon class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuItem on_click=move |_| on_rename.run(())>
                    <PencilIcon />
                    "Rename"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=move |_| on_duplicate.run(())>
                    <CopyPlusIcon />
                    "Duplicate"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_| on_remove.run(())
                >
                    <Trash2Icon />
                    "Delete"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// One step of the flow on the canvas: its picture, its kind or the note of the last run, its name,
/// its state in the run and its menu. F2 renames it where it stands, Delete removes it.
#[component]
pub fn NodeCard(
    #[prop(into)] step: Signal<Step>,
    #[prop(into)] position: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
    #[prop(into)] branch_label: Signal<Option<String>>,
    #[prop(into)] step_run: Signal<Option<StepRun>>,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_arrived: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] is_renaming: Signal<bool>,
    on_select: Callback<(String, bool)>,
    on_reveal: Callback<String>,
    on_remove: Callback<String>,
    on_duplicate: Callback<String>,
    on_start_rename: Callback<String>,
    on_settle_rename: Callback<(String, Option<String>, bool)>,
) -> impl IntoView {
    let id_of = move || step.with_untracked(|step| step.id().to_string());
    let is_renaming = Memo::new(move |_| is_renaming.get());
    let status = Memo::new(move |_| step_run.with(|step_run| status_of(step_run.as_ref())));
    let note = Memo::new(move |_| step_run.with(|step_run| note_of(step_run.as_ref())));
    let overline = Memo::new(move |_| {
        let current_note = note.get();
        step.with(|step| overline_of(step, current_note))
    });
    let kind_word = move || step.with(|step| kind_word_of(step.kind()));
    let name = Signal::derive(move || step.with(|step| step.name().to_string()));
    let label = move || {
        let current = step.get();
        let current_run = step_run.get();
        let current_label = branch_label.get();
        let current_position = position.get();
        let current_total = total.get();
        name_of(
            &current,
            current_position,
            current_total,
            current_label.as_deref(),
            current_run.as_ref(),
        )
    };
    let pressed_state = move || is_selected.get().to_string();
    let card_class = move || {
        let current_status = status.get();
        let ring = ring_of(is_selected.get(), current_status);
        let lift = lift_of(current_status);
        let standing = standing_of(current_status);
        let arrival = arrival_of(is_arrived.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[CARD, ring, lift, standing, arrival, pressed])
    };
    let overline_class = move || {
        let tone = overline_tone_of(status.get());
        let has_note = note.with(Option::is_some);
        let fade = note_fade_of(has_note);
        cn(&[OVERLINE, tone, fade])
    };
    // React keys the line by its text: a new note is a new element, which fades in again.
    let overline_view = move || {
        let text = overline.get();
        view! { <span class=overline_class>{text}</span> }
    };
    // A click from the keyboard carries no press of a pointer: that is how Enter and Space are told
    // apart from a tap.
    let select = move |event: ev::MouseEvent| {
        let is_from_keyboard = event.detail() == 0;
        focus_pressed(&event);
        on_select.run((id_of(), is_from_keyboard));
    };
    // A step reached with the keyboard may sit outside the frame: the canvas brings it into view. A
    // press of a pointer never moves it.
    let reveal_from_keys = move |event: ev::FocusEvent| {
        if is_focus_visible(&event) {
            on_reveal.run(id_of());
        }
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if is_remove_key(&key) {
            event.prevent_default();
            on_remove.run(id_of());
            return;
        }
        if key == "F2" {
            event.prevent_default();
            on_start_rename.run(id_of());
        }
    };
    let settle = Callback::new(move |(next, is_from_key): (Option<String>, bool)| {
        on_settle_rename.run((id_of(), next, is_from_key));
    });
    let start_rename = Callback::new(move |_: ()| on_start_rename.run(id_of()));
    let duplicate = Callback::new(move |_: ()| on_duplicate.run(id_of()));
    let remove = Callback::new(move |_: ()| on_remove.run(id_of()));
    let content = move || {
        if is_renaming.get() {
            let current_name = step.with_untracked(|step| step.name().to_string());
            let rename_label = format!("Name of the step {current_name}");
            let renaming_class = cn(&[CARD, RENAMING]);
            return view! {
                <div data-solid="true" class=renaming_class>
                    <StepTile step=step />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="text-muted-foreground text-[11px] leading-4">{kind_word}</span>
                        <RenameInput
                            value=current_name
                            label=rename_label
                            on_settle=settle
                            class="-mx-1 h-5 font-medium"
                        />
                    </span>
                </div>
            }
            .into_any();
        }
        view! {
            <div data-solid="true" class=card_class>
                <button
                    type="button"
                    data-node=id_of
                    aria-label=label
                    aria-pressed=pressed_state
                    aria-keyshortcuts="F2 Delete"
                    on:click=select
                    on:focus=reveal_from_keys
                    on:keydown=handle_keys
                    class=BUTTON
                >
                    <StepTile step=step />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="flex h-4 items-center gap-1.5">
                            {overline_view}
                            <StateMark step_run=step_run />
                        </span>
                        <span class="truncate pe-6 text-[13px] leading-5 font-medium">{name}</span>
                    </span>
                </button>
                <NodeMenu
                    name=name
                    on_rename=start_rename
                    on_duplicate=duplicate
                    on_remove=remove
                />
            </div>
        }
        .into_any()
    };
    view! { {content} }
}
