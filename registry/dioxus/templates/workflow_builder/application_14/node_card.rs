use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CopyPlusIcon, EllipsisIcon, PencilIcon, Trash2Icon};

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

/// Whether the element that holds the focus took it from the keyboard.
const KEYBOARD_FOCUS: &str = r#"
const element = document.activeElement;
return element !== null && element.matches(":focus-visible");
"#;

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

async fn is_keyboard_focus() -> bool {
    let answer = document::eval(KEYBOARD_FOCUS).join::<bool>().await;
    answer.unwrap_or(false)
}

fn focus_button(button: Option<Rc<MountedData>>) {
    let Some(button) = button else {
        return;
    };
    spawn(async move {
        let _ = button.set_focus(true).await;
    });
}

/// The actions of a step. After one of them the focus goes where the action leads: the field, the
/// copy, the step before.
#[component]
fn NodeMenu(
    name: String,
    on_rename: EventHandler<()>,
    on_duplicate: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let trigger_label = format!("Actions for {name}");
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&look, MENU_TRIGGER]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: trigger_label,
                EllipsisIcon { class: "size-3.5" }
            }
            DropdownMenuContent { class: "w-44",
                DropdownMenuItem { onclick: move |_| on_rename.call(()),
                    PencilIcon {}
                    "Rename"
                }
                DropdownMenuItem { onclick: move |_| on_duplicate.call(()),
                    CopyPlusIcon {}
                    "Duplicate"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| on_remove.call(()),
                    Trash2Icon {}
                    "Delete"
                }
            }
        }
    }
}

/// One step of the flow on the canvas: its picture, its kind or the note of the last run, its name,
/// its state in the run and its menu. F2 renames it where it stands, Delete removes it.
#[component]
pub fn NodeCard(
    step: Step,
    position: usize,
    total: usize,
    branch_label: Option<String>,
    step_run: Option<StepRun>,
    is_selected: bool,
    is_arrived: bool,
    is_pressed: bool,
    is_renaming: bool,
    on_select: EventHandler<(String, bool)>,
    on_reveal: EventHandler<String>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_start_rename: EventHandler<String>,
    on_settle_rename: EventHandler<(String, Option<String>, bool)>,
) -> Element {
    let mut button = use_signal(|| None::<Rc<MountedData>>);
    let id = step.id().to_string();
    let kind_word = kind_word_of(step.kind());
    let name = step.name().to_string();
    if is_renaming {
        let rename_label = format!("Name of the step {name}");
        let renaming_class = cn(&[CARD, RENAMING]);
        let settled_id = id.clone();
        return rsx! {
            div { "data-solid": "true", class: renaming_class,
                StepTile { step: step.clone() }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-muted-foreground text-[11px] leading-4", "{kind_word}" }
                    RenameInput {
                        value: name.clone(),
                        label: rename_label,
                        on_settle: move |(next, is_from_key): (Option<String>, bool)| {
                            on_settle_rename.call((settled_id.clone(), next, is_from_key));
                        },
                        class: "-mx-1 h-5 font-medium",
                    }
                }
            }
        };
    }
    let status = status_of(step_run.as_ref());
    let note = note_of(step_run.as_ref());
    let has_note = note.is_some();
    let overline = overline_of(&step, note);
    let label = name_of(
        &step,
        position,
        total,
        branch_label.as_deref(),
        step_run.as_ref(),
    );
    let card_class = cn(&[
        CARD,
        ring_of(is_selected, status),
        lift_of(status),
        standing_of(status),
        arrival_of(is_arrived),
        pressed_quiet_of(is_pressed),
    ]);
    let overline_class = cn(&[OVERLINE, overline_tone_of(status), note_fade_of(has_note)]);
    // React keys the line by its text: a keyed list of one, so a new note mounts a new element,
    // which fades in again.
    let overlines = std::iter::once(overline);
    let select_id = id.clone();
    let reveal_id = id.clone();
    let keys_id = id.clone();
    let rename_id = id.clone();
    let duplicate_id = id.clone();
    let remove_id = id.clone();
    rsx! {
        div { "data-solid": "true", class: card_class,
            button {
                r#type: "button",
                "data-node": id,
                aria_label: label,
                aria_pressed: "{is_selected}",
                "aria-keyshortcuts": "F2 Delete",
                onmounted: move |event: MountedEvent| button.set(Some(event.data())),
                // A click from the keyboard carries no point of a pointer: that is how Enter and
                // Space are told apart from a tap.
                onclick: move |event: MouseEvent| {
                    let point = event.client_coordinates();
                    let is_from_keyboard = point.x == 0.0 && point.y == 0.0;
                    focus_button(button());
                    on_select.call((select_id.clone(), is_from_keyboard));
                },
                // A step reached with the keyboard may sit outside the frame: the canvas brings it
                // into view. A press of a pointer never moves it.
                onfocus: move |_| {
                    let id = reveal_id.clone();
                    spawn(async move {
                        if is_keyboard_focus().await {
                            on_reveal.call(id);
                        }
                    });
                },
                onkeydown: move |event: KeyboardEvent| {
                    let key = event.key().to_string();
                    if is_remove_key(&key) {
                        event.prevent_default();
                        on_remove.call(keys_id.clone());
                        return;
                    }
                    if key == "F2" {
                        event.prevent_default();
                        on_start_rename.call(keys_id.clone());
                    }
                },
                class: BUTTON,
                StepTile { step: step.clone() }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "flex h-4 items-center gap-1.5",
                        for text in overlines {
                            span { key: "{text}", class: overline_class.clone(), "{text}" }
                        }
                        StateMark { step_run: step_run.clone() }
                    }
                    span { class: "truncate pe-6 text-[13px] leading-5 font-medium",
                        "{name}"
                    }
                }
            }
            NodeMenu {
                name: name.clone(),
                on_rename: move |_| on_start_rename.call(rename_id.clone()),
                on_duplicate: move |_| on_duplicate.call(duplicate_id.clone()),
                on_remove: move |_| on_remove.call(remove_id.clone()),
            }
        }
    }
}
