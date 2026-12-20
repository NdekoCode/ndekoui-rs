use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::WORKSPACE_FACTS;
use super::settings_kit::SettingsRow;

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const HOLD_BUTTON: &str =
    "text-destructive-ink touch-none overflow-hidden select-none [-webkit-touch-callout:none]";

const FILL: &str = "bg-destructive/15 absolute inset-0";

const FADE_FILL: &str = "opacity-0 transition-opacity duration-200";

const FADE_FILL_HOLDING: &str = "opacity-100 duration-[2000ms] ease-linear";

const CLIP_FILL: &str =
    "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong)";

const CLIP_FILL_HOLDING: &str = "[clip-path:inset(0_0_0_0)] duration-[2000ms] ease-linear";

const CONSEQUENCES: &str =
    "bg-foreground/[0.03] hairline-divide-y divide-border flex flex-col rounded-lg text-[13px]";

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

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn is_hold_key(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    HOLD_KEYS.contains(&key.as_str())
}

/// The resting fill and what holding adds to it. Clip-path moves the fill; with reduced motion
/// the fill fades in over the same two seconds, because the theme drops clip-path transitions
/// in that mode.
fn fill_parts_of(should_reduce_motion: bool) -> [&'static str; 2] {
    if should_reduce_motion {
        return [FADE_FILL, FADE_FILL_HOLDING];
    }
    [CLIP_FILL, CLIP_FILL_HOLDING]
}

fn holding_part_of(is_holding: bool, holding: &'static str) -> &'static str {
    if is_holding {
        return holding;
    }
    ""
}

fn hold_fill_class_of(is_holding: bool, should_reduce_motion: bool) -> String {
    let [resting, holding] = fill_parts_of(should_reduce_motion);
    let shown_holding = holding_part_of(is_holding, holding);
    let fill = cn(&[resting, shown_holding]);
    cn(&[FILL, &fill])
}

fn hold_label_of(is_holding: bool, label: &'static str) -> &'static str {
    if is_holding {
        return "Keep holding";
    }
    label
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

fn slot_key_of(slot_key: &bool) -> bool {
    *slot_key
}

fn start_hold(mut is_holding: Signal<bool>) {
    let is_held = *is_holding.peek();
    if is_held {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(mut is_holding: Signal<bool>) {
    is_holding.set(false);
}

#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

/// A destructive action that asks for intent: the fill crosses the pill while it is pressed and
/// drains on release.
#[component]
fn HoldButton(label: &'static str, hint: &'static str, on_complete: EventHandler<()>) -> Element {
    let mut is_holding = use_signal(|| false);
    let hint_id = use_id();
    let described_by = hint_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let fill_class = hold_fill_class_of(is_holding(), should_reduce_motion());
    let shown_label = hold_label_of(is_holding(), label);
    let labels = use_swap(&shown_label, label_key_of);
    let rows = labels.rows();
    // The hold completes after two seconds; letting go earlier, or leaving, clears it.
    use_cleanup_effect(move || {
        if !is_holding() {
            return;
        }
        let complete = move || {
            is_holding.set(false);
            on_complete.call(());
        };
        let timer = start_timeout(complete, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if !event.is_auto_repeating() {
            start_hold(is_holding);
        }
    };
    let release_key = move |event: KeyboardEvent| {
        if is_hold_key(&event) {
            stop_hold(is_holding);
        }
    };
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            class: HOLD_BUTTON,
            "aria-describedby": described_by,
            onpointerdown: move |_| start_hold(is_holding),
            onpointerup: move |_| stop_hold(is_holding),
            onpointerleave: move |_| stop_hold(is_holding),
            onpointercancel: move |_| stop_hold(is_holding),
            onkeydown: press_key,
            onkeyup: release_key,
            onblur: move |_| stop_hold(is_holding),
            span { "aria-hidden": "true", class: fill_class }
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex",
                for row in rows {
                    LabelRow {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
        span { id: hint_id, class: "sr-only", "{hint}" }
    }
}

#[component]
fn LineRow(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

#[component]
fn SwappingLine(#[props(into)] text: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = line_variants_of(should_reduce_motion());
    let lines = use_swap(&text, String::clone);
    let rows = lines.rows();
    rsx! {
        span { class: "relative block",
            for row in rows {
                LineRow {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

#[component]
fn SlotRow(
    slot_key: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    content: Callback<bool, Element>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let control = content.call(slot_key);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {control}
        }
    }
}

/// The control of a row, swapped as a whole when its state flips. `content` draws the control
/// for a state, so the leaving one keeps its look.
#[component]
fn SwapSlot(slot_key: bool, content: Callback<bool, Element>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let slots = use_swap(&slot_key, slot_key_of);
    let rows = slots.rows();
    rsx! {
        AnimatedSize { axis: SizeAxis::Width, content_class: "relative flex justify-end",
            for row in rows {
                SlotRow {
                    key: "{row.key}",
                    slot_key: row.item,
                    presence: row.presence,
                    motion,
                    content,
                }
            }
        }
    }
}

fn grouped_of(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn count_of(count: u32, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    let digits = grouped_of(count);
    format!("{digits} {plural}")
}

fn members_label() -> String {
    count_of(WORKSPACE_FACTS.members, "member", "members")
}

fn projects_label() -> String {
    count_of(WORKSPACE_FACTS.projects, "project", "projects")
}

fn tasks_label() -> String {
    count_of(WORKSPACE_FACTS.tasks, "task", "tasks")
}

fn grace_label() -> String {
    count_of(WORKSPACE_FACTS.grace_days, "day", "days")
}

fn access_line_of(members: u32) -> String {
    if members == 1 {
        return "1 member loses access".to_string();
    }
    format!("{} lose access", members_label())
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Archived just now. Everyone can read, nobody can edit or track time";
    }
    "Everyone keeps read access; nobody can edit or track time until you restore it"
}

fn delete_line_of(is_scheduled: bool) -> String {
    if is_scheduled {
        return format!(
            "Deletion scheduled for {}. Until then you can cancel it",
            WORKSPACE_FACTS.deletion_date
        );
    }
    format!(
        "After {}, removes {}, {} and {}",
        grace_label(),
        members_label(),
        projects_label(),
        tasks_label()
    )
}

fn archive_control_of(is_archived: bool, mut archived: Signal<bool>) -> Element {
    if is_archived {
        return rsx! {
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| archived.set(false),
                "Restore workspace"
            }
        };
    }
    rsx! {
        HoldButton {
            label: "Hold to archive",
            hint: "Press and hold for two seconds to archive the workspace",
            on_complete: move |()| archived.set(true),
        }
    }
}

fn delete_control_of(
    is_scheduled: bool,
    mut scheduled: Signal<bool>,
    mut is_dialog_open: Signal<bool>,
    mut typed_name: Signal<String>,
) -> Element {
    if is_scheduled {
        return rsx! {
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| scheduled.set(false),
                "Cancel deletion"
            }
        };
    }
    let open_deletion = move |_: MouseEvent| {
        typed_name.set(String::new());
        is_dialog_open.set(true);
    };
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: open_deletion,
            class: "text-destructive-ink",
            "Delete workspace"
        }
    }
}

fn is_name_typed_of(typed: &str, name: &str) -> bool {
    typed.trim() == name
}

/// Destructive rows apply at once: archive asks for a two-second hold, delete asks for the name.
#[component]
pub fn DangerZone(workspace_name: String) -> Element {
    let is_archived = use_signal(|| false);
    let mut is_deletion_scheduled = use_signal(|| false);
    let mut is_dialog_open = use_signal(|| false);
    let mut typed_name = use_signal(String::new);
    let confirm_field_id = use_id();
    let label_for = confirm_field_id.clone();
    let is_name_typed = is_name_typed_of(&typed_name.read(), &workspace_name);
    let is_name_missing = !is_name_typed;
    let archive_line = archive_line_of(is_archived());
    let delete_line = delete_line_of(is_deletion_scheduled());
    let grace_note = format!(
        "Nothing is removed for {}. After that it cannot be undone.",
        grace_label()
    );
    let access_line = access_line_of(WORKSPACE_FACTS.members);
    let loss_line = format!("{} and {} are deleted", projects_label(), tasks_label());
    let archive_content =
        move |is_archived_now: bool| archive_control_of(is_archived_now, is_archived);
    let delete_content = move |is_scheduled: bool| {
        delete_control_of(
            is_scheduled,
            is_deletion_scheduled,
            is_dialog_open,
            typed_name,
        )
    };
    rsx! {
        SettingsRow {
            label: "Archive workspace",
            line: rsx! {
                SwappingLine { text: archive_line }
            },
            SwapSlot { slot_key: is_archived(), content: archive_content }
        }
        SettingsRow {
            label: "Delete workspace",
            line: rsx! {
                SwappingLine { text: delete_line }
            },
            SwapSlot { slot_key: is_deletion_scheduled(), content: delete_content }
        }
        AlertDialog {
            open: is_dialog_open(),
            on_open_change: move |is_open: bool| is_dialog_open.set(is_open),
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Delete {workspace_name}?" }
                    AlertDialogDescription { "{grace_note}" }
                }
                ul { class: CONSEQUENCES,
                    li { class: "px-3 py-2", "{access_line}" }
                    li { class: "px-3 py-2", "{loss_line}" }
                    li { class: "px-3 py-2", "Timesheets stay downloadable until the end" }
                }
                div { class: "flex flex-col gap-1.5",
                    label {
                        r#for: label_for,
                        class: "text-muted-foreground text-xs",
                        "Type "
                        span { class: "text-foreground font-medium", "{workspace_name}" }
                        " to confirm"
                    }
                    Input {
                        id: confirm_field_id,
                        value: typed_name(),
                        on_value_change: move |name: String| typed_name.set(name),
                        autocomplete: "off",
                        "spellcheck": "false",
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep workspace" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        disabled: is_name_missing,
                        onclick: move |_| is_deletion_scheduled.set(true),
                        "Delete workspace"
                    }
                }
            }
        }
    }
}
