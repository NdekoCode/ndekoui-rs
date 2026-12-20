use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::icons::{ArchiveIcon, ArchiveRestoreIcon, CheckIcon, LoaderIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::switch::Switch;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::parts::segments::{Segment, Segments};
use self::parts::swap::Swap;
use self::parts::team_tile::{TeamTile, TileSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HoldState {
    Idle,
    Holding,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Swatch {
    id: &'static str,
    label: &'static str,
    color: &'static str,
}

const SWATCHES: [Swatch; 5] = [
    Swatch {
        id: "blue",
        label: "Blue",
        color: "var(--info)",
    },
    Swatch {
        id: "indigo",
        label: "Indigo",
        color: "var(--primary)",
    },
    Swatch {
        id: "green",
        label: "Green",
        color: "var(--success)",
    },
    Swatch {
        id: "amber",
        label: "Amber",
        color: "var(--warning)",
    },
    Swatch {
        id: "grey",
        label: "Grey",
        color: "var(--muted-foreground)",
    },
];

const VISIBILITY_SEGMENTS: [Segment; 2] = [("public", "Public"), ("private", "Private")];

const SAVE_DELAY_MS: u64 = 700;
const SAVED_RESET_MS: u64 = 1500;
const HOLD_DURATION_MS: u64 = 1600;
const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const MORPH: Transition = Transition::spring(0.3, 0.0);
const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));
const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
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
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SWATCH_RING: &str =
    "bg-transparent shadow-[0_0_0_1.5px_color-mix(in_oklab,var(--foreground)_35%,transparent)]";

const HOLD_LAYER: &str = "bg-destructive pointer-events-none absolute inset-0 flex items-center justify-center gap-2 rounded-[inherit] text-white";

const HOLD_FILL: &str = "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) group-data-filled/button:[clip-path:inset(0)] group-data-filled/button:duration-[1600ms] group-data-filled/button:ease-linear";

const HOLD_FILL_REDUCED: &str = "opacity-0 transition-opacity duration-200 group-data-filled/button:opacity-100 group-data-filled/button:duration-[1600ms] group-data-filled/button:ease-linear";

const ROW: &str = "grid gap-x-6 gap-y-2 sm:grid-cols-[8rem_minmax(0,1fr)]";

const ROW_LABEL: &str = "text-[13px] font-medium sm:pt-1.5";

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn hold_fill_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return HOLD_FILL_REDUCED;
    }
    HOLD_FILL
}

fn save_label_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "Saving",
        SaveState::Saved => "Saved",
        SaveState::Idle => "Save",
    }
}

fn save_key_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "saving",
        SaveState::Saved => "saved",
        SaveState::Idle => "idle",
    }
}

fn save_glyph_of(state: SaveState) -> Element {
    match state {
        SaveState::Saving => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        SaveState::Saved => rsx! {
            CheckIcon {}
        },
        SaveState::Idle => rsx! {},
    }
}

fn visibility_hint_of(visibility: &str) -> &'static str {
    if visibility == "private" {
        return "Only the people you invite can see and join this team";
    }
    "Anyone in Fernhall can find this team and ask to join"
}

fn approval_hint_of(is_private: bool) -> &'static str {
    if is_private {
        return "Private teams only take people you invite";
    }
    "A manager approves each request before someone joins"
}

fn swatch_by_id(swatch_id: &str) -> Swatch {
    let found = SWATCHES.iter().find(|swatch| swatch.id == swatch_id);
    if let Some(swatch) = found {
        return *swatch;
    }
    SWATCHES[0]
}

fn is_hold_key(key: &str) -> bool {
    HOLD_KEYS.contains(&key)
}

fn filled_of(is_filled: bool) -> Option<&'static str> {
    if is_filled {
        return Some("true");
    }
    None
}

/// One timeout at a time, cleared when the next one starts or when it is
/// cancelled. The timer stops with the component that started it.
#[derive(Clone, Copy, PartialEq)]
struct Schedule {
    timer: CopyValue<Option<Timer>>,
}

impl Schedule {
    fn cancel(self) {
        let mut timer = self.timer;
        let running = timer.take();
        if let Some(running) = running {
            running.clear();
        }
    }

    fn run(self, task: impl FnOnce() + 'static, delay_ms: u64) {
        self.cancel();
        let mut timer = self.timer;
        let started = start_timeout(
            move || {
                timer.set(None);
                task();
            },
            delay_ms,
        );
        timer.set(Some(started));
    }
}

fn use_schedule() -> Schedule {
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    Schedule { timer }
}

/// The team's name, saved through Saving and Saved.
#[component]
fn NameField(saved_name: Signal<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let input_id = use_id();
    let mut draft = use_signal(|| saved_name.peek().clone());
    let mut save_state = use_signal(|| SaveState::Idle);
    let schedule = use_schedule();
    let slide = use_layout_slide();
    let state = save_state();
    // The label slides to its new place as the glyph beside it changes.
    slide.follow(save_key_of(state), &morph_of(reduce), reduce);
    let text = draft();
    let trimmed = text.trim().to_string();
    let is_empty = trimmed.is_empty();
    let is_dirty = trimmed != saved_name();
    let can_save = is_dirty && !is_empty;
    let is_busy = state != SaveState::Idle;
    let is_save_disabled = !can_save && !is_busy;
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if !can_save {
            return;
        }
        save_state.set(SaveState::Saving);
        let saved = trimmed.clone();
        let mut name = saved_name;
        let finish_saving = move || {
            name.set(saved);
            save_state.set(SaveState::Saved);
            schedule.run(move || save_state.set(SaveState::Idle), SAVED_RESET_MS);
        };
        schedule.run(finish_saving, SAVE_DELAY_MS);
    };
    let label_for = input_id.clone();
    rsx! {
        form { onsubmit: submit, class: ROW,
            label { r#for: label_for, class: ROW_LABEL, "Name" }
            div { class: "flex gap-2",
                Input {
                    id: input_id,
                    value: text,
                    on_value_change: move |next: String| draft.set(next),
                    aria_invalid: "{is_empty}",
                    class: "flex-1",
                }
                Button {
                    r#type: "submit",
                    variant: ButtonVariant::Outline,
                    disabled: is_save_disabled,
                    Swap { swap_key: save_key_of(state), {save_glyph_of(state)} }
                    span {
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        "{save_label_of(state)}"
                    }
                }
            }
        }
    }
}

/// The colour of the team's tile, as a row of swatches.
#[component]
fn ColourField(swatch_id: Signal<&'static str>) -> Element {
    let label_id = use_id();
    let mut swatch_id = swatch_id;
    let pressed_values = vec![swatch_id().to_string()];
    let change_value = move |next_values: Vec<String>| {
        let Some(next_value) = next_values.first() else {
            return;
        };
        let found = SWATCHES
            .iter()
            .find(|candidate| candidate.id == next_value.as_str());
        if let Some(swatch) = found {
            swatch_id.set(swatch.id);
        }
    };
    let labelled_by = label_id.clone();
    rsx! {
        div { class: ROW,
            p { id: label_id, class: ROW_LABEL, "Colour" }
            ToggleGroup {
                aria_labelledby: labelled_by,
                value: pressed_values,
                on_value_change: change_value,
                travel: true,
                indicator_class: SWATCH_RING,
                class: "gap-1",
                for swatch in SWATCHES {
                    ToggleGroupItem {
                        key: "{swatch.id}",
                        value: swatch.id,
                        aria_label: swatch.label,
                        class: "size-8 min-w-8 rounded-full p-0 hover:bg-transparent data-pressed:bg-transparent",
                        span {
                            aria_hidden: "true",
                            style: "--gem:{swatch.color}",
                            class: "gem-plate block size-5 rounded-full",
                        }
                    }
                }
            }
        }
    }
}

/// One hint of the visibility, entering, at rest or leaving.
#[component]
fn HintRow(visibility: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            class: "text-muted-foreground text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{visibility_hint_of(visibility)}"
        }
    }
}

/// Who can find the team, with what that means below.
#[component]
fn VisibilityField(visibility: Signal<&'static str>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_id = use_id();
    let mut visibility = visibility;
    let motion = blur_of(should_reduce_motion());
    let current = visibility();
    let hints = use_swap(&current, |value: &&'static str| *value);
    let rows = hints.rows();
    rsx! {
        div { class: ROW,
            p { id: label_id, class: ROW_LABEL, "Visibility" }
            div { class: "flex flex-col gap-2",
                Segments {
                    value: current,
                    segments: &VISIBILITY_SEGMENTS,
                    on_value_change: move |value: &'static str| visibility.set(value),
                    label: "Visibility",
                    class: "w-48",
                }
                AnimatedSize {
                    div { class: "relative",
                        for row in rows {
                            HintRow {
                                key: "{row.key}",
                                visibility: row.item,
                                presence: row.presence,
                                motion,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Whether a manager approves each join request; private teams take none.
#[component]
fn ApprovalField(is_private: bool, is_required: Signal<bool>) -> Element {
    let label_id = use_id();
    let hint_id = use_id();
    let mut is_required = is_required;
    let is_on = is_required() && !is_private;
    let labelled_by = label_id.clone();
    rsx! {
        div { class: ROW,
            p { id: label_id, class: ROW_LABEL, "Join requests" }
            div { class: "flex items-start gap-3 sm:pt-1",
                Switch {
                    checked: is_on,
                    disabled: is_private,
                    on_checked_change: move |checked: bool| is_required.set(checked),
                    aria_labelledby: labelled_by,
                    aria_describedby: hint_id.clone(),
                }
                p { id: hint_id, class: "text-muted-foreground text-xs",
                    "{approval_hint_of(is_private)}"
                }
            }
        }
    }
}

/// The label of the hold button, drawn twice: on the button and on the
/// fill that covers it.
#[component]
fn HoldLabel() -> Element {
    rsx! {
        ArchiveIcon {}
        "Hold to archive"
    }
}

/// The hold button and what it does, before the team is archived.
#[component]
fn HoldButton(hold_state: Signal<HoldState>, schedule: Schedule) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut hold_state = hold_state;
    let is_filled = filled_of(hold_state() == HoldState::Holding);
    let fill_class = cn(&[HOLD_LAYER, hold_fill_of(should_reduce_motion())]);
    let mut start_hold = move || {
        if *hold_state.peek() != HoldState::Idle {
            return;
        }
        hold_state.set(HoldState::Holding);
        schedule.run(
            move || hold_state.set(HoldState::Archived),
            HOLD_DURATION_MS,
        );
    };
    let mut cancel_hold = move || {
        if *hold_state.peek() != HoldState::Holding {
            return;
        }
        schedule.cancel();
        hold_state.set(HoldState::Idle);
    };
    let press_pointer = move |event: PointerEvent| {
        let pressed = event.trigger_button();
        let is_main_button = pressed == Some(MouseButton::Primary);
        if is_main_button {
            start_hold();
        }
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if !is_hold_key(&key) {
            return;
        }
        event.prevent_default();
        if !event.is_auto_repeating() {
            start_hold();
        }
    };
    let release_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if is_hold_key(&key) {
            cancel_hold();
        }
    };
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            "data-filled": is_filled,
            onpointerdown: press_pointer,
            onpointerup: move |_| cancel_hold(),
            onpointerleave: move |_| cancel_hold(),
            onpointercancel: move |_| cancel_hold(),
            onkeydown: press_key,
            onkeyup: release_key,
            onblur: move |_| cancel_hold(),
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            class: "touch-manipulation [-webkit-touch-callout:none]",
            HoldLabel {}
            span { aria_hidden: "true", class: fill_class, HoldLabel {} }
        }
        p { class: "text-muted-foreground text-xs",
            "Tasks and time stay readable. Nobody can add to the team"
        }
    }
}

fn archive_content_of(
    is_archived: bool,
    hold_state: Signal<HoldState>,
    schedule: Schedule,
) -> Element {
    if !is_archived {
        return rsx! {
            HoldButton { hold_state, schedule }
        };
    }
    let mut restored = hold_state;
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            p { class: "text-[13px]", "The team is archived" }
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: move |_| restored.set(HoldState::Idle),
                ArchiveRestoreIcon {}
                "Restore"
            }
        }
    }
}

/// The archive control or its archived notice, entering, at rest or
/// leaving.
#[component]
fn ArchiveRow(
    is_archived: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    hold_state: Signal<HoldState>,
    schedule: Schedule,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "flex flex-col items-start gap-2",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {archive_content_of(is_archived, hold_state, schedule)}
        }
    }
}

/// Archiving the team takes a press held until the fill covers the button.
#[component]
fn ArchiveField() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let hold_state = use_signal(|| HoldState::Idle);
    let schedule = use_schedule();
    let motion = blur_of(should_reduce_motion());
    let is_archived = hold_state() == HoldState::Archived;
    let list = use_swap(&is_archived, |archived: &bool| *archived);
    let rows = list.rows();
    rsx! {
        div { class: ROW,
            p { class: ROW_LABEL, "Archive" }
            AnimatedSize {
                div { aria_live: "polite", class: "relative",
                    for row in rows {
                        ArchiveRow {
                            key: "{row.key}",
                            is_archived: row.item,
                            presence: row.presence,
                            motion,
                            hold_state,
                            schedule,
                        }
                    }
                }
            }
        }
    }
}

/// The settings of a team: its name, colour, visibility, join requests,
/// and an archive held down to confirm.
#[component]
pub fn Teams06() -> Element {
    let name = use_signal(|| "Atlas Redesign".to_string());
    let swatch_id = use_signal(|| SWATCHES[0].id);
    let visibility = use_signal(|| "public");
    let is_approval_required = use_signal(|| true);
    let swatch = swatch_by_id(swatch_id());
    let is_private = visibility() == "private";
    let team_name = name();
    let tile_key = format!("{}-{team_name}", swatch.id);
    rsx! {
        section {
            aria_label: "Settings of {team_name}",
            class: "bg-card hairline-ring ring-border flex w-full max-w-[34rem] flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center gap-3",
                Swap { swap_key: tile_key,
                    TeamTile {
                        name: team_name.clone(),
                        color: swatch.color,
                        size: TileSize::Lg,
                    }
                }
                div { class: "min-w-0",
                    h3 { class: "truncate text-sm font-medium", "{team_name}" }
                    p { class: "text-muted-foreground text-xs", "Team settings" }
                }
            }
            NameField { saved_name: name }
            ColourField { swatch_id }
            VisibilityField { visibility }
            ApprovalField { is_private, is_required: is_approval_required }
            ArchiveField {}
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
