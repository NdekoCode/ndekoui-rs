use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

pub const SETTINGS_SURFACE: &str = "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "flex min-h-14 flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between sm:gap-6";

const CHOICE: &str =
    "flex cursor-pointer items-start gap-3 px-4 py-3 transition-colors duration-150";

const PICKED_CHOICE: &str = "bg-primary/[0.06]";

const CONSEQUENCES: &str =
    "bg-foreground/[0.03] hairline-divide-y divide-border flex flex-col rounded-lg";

const SAVED_NOTICE_MS: u64 = 1600;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const VIEW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// One value of a select.
#[derive(Clone, Copy, PartialEq)]
pub struct SelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

/// One value of a choice, with the line that explains it.
#[derive(Clone, Copy, PartialEq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn view_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    VIEW_VARIANTS
}

/// The id a control points to with `aria-describedby`, while its error shows.
pub fn described_by_of(has_error: bool, error_id: &str) -> Option<String> {
    if has_error {
        return Some(error_id.to_string());
    }
    None
}

/// A settings page: its title, the line under it, then its sections in one scrolling column.
#[component]
pub fn SettingsPage(
    title: &'static str,
    #[props(into)] line: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "min-h-0 flex-1 overflow-y-auto",
            div { class: "mx-auto flex w-full max-w-[42rem] flex-col gap-8 px-4 py-8 md:py-10",
                div { class: "flex flex-col gap-1",
                    h1 { class: "text-2xl font-semibold text-balance", "{title}" }
                    p { class: "text-muted-foreground text-[13px]", "{line}" }
                }
                {children}
            }
        }
    }
}

/// A titled group of rows on one surface. `line` explains the group under its title.
#[component]
pub fn SettingsSection(
    #[props(into)] title: String,
    #[props(into)] line: Option<String>,
    children: Element,
) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    rsx! {
        section { aria_labelledby: labelled_by, class: "flex flex-col gap-3",
            div { class: "flex flex-col gap-0.5",
                h2 { id: heading_id, class: "text-sm font-medium", "{title}" }
                if let Some(text) = line {
                    p { class: "text-muted-foreground text-xs", "{text}" }
                }
            }
            div { class: SETTINGS_SURFACE, {children} }
        }
    }
}

/// A row of a section: its label and line on the left, its control on the right.
#[component]
fn SettingsRow(
    label: &'static str,
    line: &'static str,
    #[props(into)] label_id: Option<String>,
    #[props(into)] line_id: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: ROW,
            div { class: "flex min-w-0 flex-col gap-0.5",
                p { id: label_id, class: "text-[13px] font-medium", "{label}" }
                p { id: line_id, class: "text-muted-foreground text-xs", "{line}" }
            }
            div { class: "flex shrink-0 items-center gap-2", {children} }
        }
    }
}

fn flag_key_of(flag: &bool) -> bool {
    *flag
}

fn edit_text_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Edit"
}

/// Moves the focus to the field that just mounted, as React's `autoFocus` does.
pub fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

fn stop_editing(mut error: Signal<Option<&'static str>>, mut is_editing: Signal<bool>) {
    error.set(None);
    is_editing.set(false);
}

fn change_draft(mut draft: Signal<String>, mut error: Signal<Option<&'static str>>, next: String) {
    draft.set(next);
    error.set(None);
}

fn cancel_on_escape(
    event: KeyboardEvent,
    error: Signal<Option<&'static str>>,
    is_editing: Signal<bool>,
) {
    if event.key() != Key::Escape {
        return;
    }
    event.prevent_default();
    stop_editing(error, is_editing);
}

/// Checks the trimmed draft; a valid one is saved, the form closes and the button says Saved.
fn save_draft(
    draft: Signal<String>,
    mut error: Signal<Option<&'static str>>,
    mut is_editing: Signal<bool>,
    mut is_saved: Signal<bool>,
    validate: Callback<String, Option<&'static str>>,
    on_save: EventHandler<String>,
) {
    let trimmed = draft.peek().trim().to_string();
    let problem = validate.call(trimmed.clone());
    if let Some(problem) = problem {
        error.set(Some(problem));
        return;
    }
    on_save.call(trimmed);
    is_editing.set(false);
    is_saved.set(true);
}

/// One label of the edit button, entering and leaving as the other one takes its place.
#[component]
fn EditLabelRow(is_saved: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let text = edit_text_of(is_saved);
    rsx! {
        span {
            class: "flex items-center gap-1.5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_saved {
                CheckIcon { class: "text-success-foreground size-3.5" }
            }
            "{text}"
        }
    }
}

/// The label of the edit button: Edit, or Saved with a check for a moment after a save.
#[component]
fn EditLabel(is_saved: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let labels = use_swap(&is_saved, flag_key_of);
    let rows = labels.rows();
    rsx! {
        for row in rows {
            EditLabelRow {
                key: "{row.key}",
                is_saved: row.item,
                presence: row.presence,
                motion,
            }
        }
    }
}

/// One view of an inline row, the value or its form, swapped as a whole.
#[component]
fn InlineView(presence: PresenceRow, motion: PresenceMotion, children: Element) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "flex min-w-0 flex-col gap-1.5 sm:items-end",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// A value edited in place: Edit opens a small form, Save checks the draft and closes it, and
/// the button says Saved for a moment. Escape cancels.
#[component]
pub fn InlineTextRow(
    label: &'static str,
    line: &'static str,
    #[props(into)] value: String,
    #[props(default = "text")] input_type: &'static str,
    validate: Callback<String, Option<&'static str>>,
    on_save: EventHandler<String>,
) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut draft = use_signal(|| value.clone());
    let mut error = use_signal(|| None::<&'static str>);
    let mut is_saved = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = view_variants_of(should_reduce_motion());
    let error_id = use_id();
    let current_error = error();
    let has_error = current_error.is_some();
    let error_text = current_error.unwrap_or_default();
    let described_by = described_by_of(has_error, &error_id);
    let current_editing = is_editing();
    let views = use_swap(&current_editing, flag_key_of);
    let rows = views.rows();
    let lower_label = label.to_lowercase();
    let edit_label = format!("Edit {lower_label}");
    // The saved notice reads for a moment, then the button says Edit again.
    use_cleanup_effect(move || {
        if !is_saved() {
            return;
        }
        let timer = start_timeout(move || is_saved.set(false), SAVED_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });
    let saved_value = value.clone();
    let start_editing = move |_: MouseEvent| {
        let shown = saved_value.clone();
        draft.set(shown);
        error.set(None);
        is_saved.set(false);
        is_editing.set(true);
    };
    rsx! {
        div { class: ROW,
            div { class: "flex min-w-0 shrink-0 flex-col gap-0.5",
                p { class: "text-[13px] font-medium", "{label}" }
                p { class: "text-muted-foreground text-xs", "{line}" }
            }
            for row in rows {
                InlineView { key: "{row.key}", presence: row.presence, motion,
                    if row.item {
                        form {
                            onsubmit: move |event: FormEvent| {
                                event.prevent_default();
                                save_draft(draft, error, is_editing, is_saved, validate, on_save);
                            },
                            class: "flex items-center gap-2",
                            Input {
                                r#type: input_type,
                                size: ControlSize::Sm,
                                value: draft(),
                                aria_label: label,
                                aria_invalid: "{has_error}",
                                aria_describedby: described_by.clone(),
                                on_value_change: move |next: String| change_draft(draft, error, next),
                                onkeydown: move |event: KeyboardEvent| cancel_on_escape(event, error, is_editing),
                                onmounted: focus_mounted,
                                class: "w-full sm:w-56",
                            }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| stop_editing(error, is_editing),
                                "Cancel"
                            }
                            Button { r#type: "submit", size: ButtonSize::Sm, "Save" }
                        }
                        if has_error {
                            p {
                                id: error_id.clone(),
                                class: "text-destructive-ink text-xs",
                                "{error_text}"
                            }
                        }
                    } else {
                        div { class: "flex min-w-0 items-center gap-2",
                            span { class: "min-w-0 truncate text-[13px]", "{value}" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                aria_label: edit_label.clone(),
                                onclick: start_editing.clone(),
                                class: "text-muted-foreground",
                                EditLabel { is_saved: is_saved() }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A setting turned on or off by a switch named by its row.
#[component]
pub fn SwitchRow(
    label: &'static str,
    line: &'static str,
    checked: bool,
    on_checked_change: EventHandler<bool>,
) -> Element {
    let label_id = use_id();
    let line_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    rsx! {
        SettingsRow {
            label,
            line,
            label_id,
            line_id,
            Switch {
                checked,
                on_checked_change,
                aria_labelledby: labelled_by,
                aria_describedby: described_by,
            }
        }
    }
}

pub fn select_labels_of(options: &'static [SelectOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

/// A setting picked from a short list, named by its row.
#[component]
pub fn SelectRow(
    label: &'static str,
    line: &'static str,
    value: &'static str,
    options: &'static [SelectOption],
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let label_id = use_id();
    let labelled_by = label_id.clone();
    let picked = Some(value.to_string());
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    rsx! {
        SettingsRow { label, line, label_id,
            Select {
                items: select_labels_of(options),
                value: picked,
                on_value_change: change_value,
                SelectTrigger { aria_labelledby: labelled_by, class: "w-full sm:w-48", SelectValue {} }
                SelectContent {
                    for option in options.iter() {
                        SelectItem { key: "{option.value}", value: option.value, "{option.label}" }
                    }
                }
            }
        }
    }
}

/// The card's look: tinted while its value is the picked one.
fn choice_class_of(option: &ChoiceOption, value: &str) -> String {
    let is_picked = option.value == value;
    if is_picked {
        return cn(&[CHOICE, PICKED_CHOICE]);
    }
    CHOICE.to_string()
}

/// A setting with a few values as cards of one radio group, each with the line that explains it.
#[component]
pub fn ChoiceCards(
    label: &'static str,
    value: &'static str,
    options: &'static [ChoiceOption],
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let change_value = move |next: String| {
        let found = options.iter().find(|option| option.value == next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    let classes = cn(&[SETTINGS_SURFACE, "gap-0"]);
    rsx! {
        RadioGroup {
            value,
            on_value_change: change_value,
            class: classes,
            aria_label: label,
            for option in options.iter() {
                label {
                    key: "{option.value}",
                    class: choice_class_of(option, value),
                    RadioGroupItem { value: option.value, class: "mt-0.5" }
                    span { class: "flex min-w-0 flex-col gap-0.5",
                        span { class: "text-[13px] font-medium", "{option.label}" }
                        span { class: "text-muted-foreground text-xs", "{option.line}" }
                    }
                }
            }
        }
    }
}

fn is_name_typed_of(typed: &str, name: &str) -> bool {
    typed.trim() == name
}

/// A destructive action that asks for the name of what it removes, then schedules the removal
/// with a way to cancel it.
#[component]
pub fn DangerRow(
    label: &'static str,
    line: &'static str,
    #[props(into)] dialog_title: String,
    action_label: &'static str,
    #[props(into)] object_name: String,
    consequences: &'static [&'static str],
    scheduled_line: &'static str,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut typed_name = use_signal(String::new);
    let mut is_scheduled = use_signal(|| false);
    let confirm_field_id = use_id();
    let label_for = confirm_field_id.clone();
    let is_name_typed = is_name_typed_of(&typed_name.read(), &object_name);
    let is_name_missing = !is_name_typed;
    if is_scheduled() {
        return rsx! {
            SettingsRow { label, line: scheduled_line,
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| is_scheduled.set(false),
                    "Cancel deletion"
                }
            }
        };
    }
    let open_confirmation = move |_: MouseEvent| {
        typed_name.set(String::new());
        is_open.set(true);
    };
    rsx! {
        SettingsRow { label, line,
            Button {
                variant: ButtonVariant::Outline,
                onclick: open_confirmation,
                class: "text-destructive-ink",
                "{action_label}"
            }
            AlertDialog {
                open: is_open(),
                on_open_change: move |next: bool| is_open.set(next),
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "{dialog_title}" }
                        AlertDialogDescription { "This cannot be undone once the grace period ends" }
                    }
                    ul { class: CONSEQUENCES,
                        for consequence in consequences.iter() {
                            li {
                                key: "{consequence}",
                                class: "px-3 py-2 text-[13px]",
                                "{consequence}"
                            }
                        }
                    }
                    div { class: "flex flex-col gap-1.5",
                        label {
                            r#for: label_for,
                            class: "text-muted-foreground text-xs",
                            "Type "
                            span { class: "text-foreground font-medium", "{object_name}" }
                            " to confirm"
                        }
                        Input {
                            id: confirm_field_id,
                            value: typed_name(),
                            on_value_change: move |name: String| typed_name.set(name),
                            autocomplete: "off",
                        }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "Keep it" }
                        AlertDialogAction {
                            variant: ButtonVariant::Destructive,
                            disabled: is_name_missing,
                            onclick: move |_| is_scheduled.set(true),
                            "{action_label}"
                        }
                    }
                }
            }
        }
    }
}
