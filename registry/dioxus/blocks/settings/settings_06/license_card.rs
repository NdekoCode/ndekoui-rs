use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, EyeIcon, EyeOffIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{GROUP_COUNT, License, LicenseId, LicenseStatus, NEAR_LIMIT_SHARE, Words};
use super::session::{LicenseState, key_text_of};
use super::settings_frame::SURFACE;

const MASK: &str = "••••";

const ROLL_STAGGER_S: f64 = 0.06;

const ROLL: Transition = Transition::tween(0.28, EASE_OUT_STRONG);

const ROLL_IN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    blur: Some(0.0),
    ..Target::NONE
};

const ROLL_BELOW: Target = Target {
    opacity: Some(0.0),
    blur: Some(4.0),
    css: &[("transform", "translateY(100%)")],
    ..Target::NONE
};

const ROLL_ABOVE: Target = Target {
    opacity: Some(0.0),
    blur: Some(4.0),
    css: &[("transform", "translateY(-100%)")],
    ..Target::NONE
};

const FADE_IN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_OUT: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FILL: &str = "block h-full origin-left rounded-full transition-[transform,background-color] duration-500 ease-(--ease-out-strong) rtl:origin-right";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Calm,
    Near,
}

fn status_variant_of(status: LicenseStatus) -> BadgeVariant {
    match status {
        LicenseStatus::Active => BadgeVariant::Success,
        LicenseStatus::Expiring => BadgeVariant::Warning,
    }
}

fn regenerate_labels() -> MorphLabels {
    MorphLabels::new("Regenerate key", "Regenerating", "Regenerated")
}

fn fill_tone_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Calm => "bg-primary",
        Tone::Near => "bg-warning",
    }
}

fn note_tone_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Calm => "text-muted-foreground",
        Tone::Near => "text-warning-foreground",
    }
}

fn roll_of(should_reduce_motion: bool, index: usize) -> PresenceMotion {
    let step = index as f64;
    let delay = step * ROLL_STAGGER_S;
    if should_reduce_motion {
        return PresenceMotion {
            initial: FADE_OUT,
            animate: FADE_IN,
            exit: FADE_OUT,
            transition: ROLL,
            delay,
            exit_transition: ROLL,
            exit_delay: delay,
        };
    }
    PresenceMotion {
        initial: ROLL_BELOW,
        animate: ROLL_IN,
        exit: ROLL_ABOVE,
        transition: ROLL,
        delay,
        exit_transition: ROLL,
        exit_delay: delay,
    }
}

/// The first and the last groups stay readable, so a hidden key can still be told apart.
fn shown_group_of(
    group: &'static str,
    index: usize,
    count: usize,
    is_revealed: bool,
) -> &'static str {
    let is_first = index == 0;
    let is_last = index + 1 == count;
    let is_end = is_first || is_last;
    if is_revealed || is_end {
        return group;
    }
    MASK
}

fn shown_groups_of(groups: &[&'static str], is_revealed: bool) -> Vec<&'static str> {
    let count = groups.len();
    groups
        .iter()
        .copied()
        .enumerate()
        .map(|(index, group)| shown_group_of(group, index, count, is_revealed))
        .collect()
}

fn text_key_of(text: &&'static str) -> &'static str {
    text
}

fn spoken_key_of(groups: &[&str], is_revealed: bool) -> String {
    if is_revealed {
        let text = key_text_of(groups);
        return format!("Key {text}");
    }
    let Some(last) = groups.last() else {
        return String::new();
    };
    format!("Key hidden, ends with {last}")
}

fn tone_of(used: u32, limit: u32) -> Tone {
    let used = f64::from(used);
    let limit = f64::from(limit);
    let share = used / limit;
    if share >= NEAR_LIMIT_SHARE {
        return Tone::Near;
    }
    Tone::Calm
}

fn count_of(count: u32, words: Words) -> String {
    if count == 1 {
        return format!("1 {}", words.one);
    }
    format!("{count} {}", words.many)
}

fn meter_note_of(license: &License, is_fresh: bool) -> String {
    let left = license.limit.saturating_sub(license.used);
    let is_full = left == 0;
    let is_untouched = license.used == 0;
    if is_fresh && is_untouched {
        return format!(
            "Every {} signs in again with the new key",
            license.holders.one
        );
    }
    if is_full {
        let all = count_of(license.limit, license.unit);
        return format!(
            "All {all} in use: one more {} cannot start",
            license.holders.one
        );
    }
    let left_count = count_of(left, license.unit);
    format!("{left_count} left")
}

fn fill_style_of(license: &License) -> String {
    let used = f64::from(license.used);
    let limit = f64::from(license.limit);
    let share = used / limit;
    format!("transform: scaleX({share})")
}

fn spoken_value_of(license: &License) -> String {
    format!(
        "{} of {} {} in use",
        license.used, license.limit, license.unit.many
    )
}

fn holders_line_of(license: &License) -> String {
    if license.used == 0 {
        return format!(
            "No {} uses it yet, so none has to sign in again.",
            license.holders.one
        );
    }
    let holders = count_of(license.used, license.holders);
    format!("The {holders} using it ask for the new one.")
}

fn term_line_of(license: &License, is_fresh: bool) -> String {
    if is_fresh {
        return "New key made just now. The old one no longer works".to_string();
    }
    format!("Issued {} · {}", license.issued_on, license.term_line)
}

fn reveal_label_of(is_revealed: bool, product: &str) -> String {
    if is_revealed {
        return format!("Hide the key for {product}");
    }
    format!("Show the key for {product}")
}

fn copy_label_of(is_copied: bool, product: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    format!("Copy the key for {product}")
}

fn regenerate_state_of(is_regenerating: bool) -> MorphState {
    if is_regenerating {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn pressed_class_of(pressed: Option<&str>, key: &str) -> String {
    let is_pressed = pressed == Some(key);
    cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
}

/// One drawing of a group, rolling in or out.
#[component]
fn RollingText(text: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

/// One group of the key: a new text rolls in from below as the old one rolls out above.
#[component]
fn GroupSlot(text: &'static str, index: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = roll_of(should_reduce_motion(), index);
    let texts = vec![text];
    let list = use_presence_list(&texts, text_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        span { class: "relative inline-flex overflow-hidden",
            for row in rows {
                RollingText {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// Each group rolls on its own, a beat after the one before: shown, hidden or made anew.
#[component]
fn KeyText(groups: [&'static str; GROUP_COUNT], is_revealed: bool) -> Element {
    let spoken = spoken_key_of(&groups, is_revealed);
    let shown = shown_groups_of(&groups, is_revealed);
    rsx! {
        span { class: "flex min-w-0 flex-wrap items-center font-mono text-[13px]",
            span { class: "sr-only", "{spoken}" }
            span { "aria-hidden": "true", class: "flex flex-wrap items-center",
                for (index, group) in shown.into_iter().enumerate() {
                    Fragment { key: "group-{index}",
                        if index > 0 {
                            span { class: "text-muted-foreground px-0.5", "-" }
                        }
                        GroupSlot { text: group, index }
                    }
                }
            }
        }
    }
}

/// The places in use against the limit, with what is left or what the limit stops.
#[component]
fn SeatMeter(license: License, is_fresh: bool) -> Element {
    let label = license.meter_label;
    let used = license.used;
    let limit = license.limit;
    let used_value = f64::from(used);
    let tone = tone_of(used, limit);
    let spoken_value = spoken_value_of(&license);
    let fill_style = fill_style_of(&license);
    let fill_class = cn(&[FILL, fill_tone_of(tone)]);
    let note = meter_note_of(&license, is_fresh);
    let note_class = cn(&["text-xs text-pretty", note_tone_of(tone)]);
    rsx! {
        div { class: "flex flex-col gap-1.5",
            p { class: "flex items-baseline justify-between gap-3 text-xs",
                span { class: "text-muted-foreground", "{label}" }
                span { class: "tabular-nums",
                    MotionNumber { value: used_value }
                    span { class: "text-muted-foreground", " of {limit}" }
                }
            }
            div {
                role: "meter",
                "aria-label": label,
                "aria-valuemin": "0",
                "aria-valuemax": "{limit}",
                "aria-valuenow": "{used}",
                "aria-valuetext": spoken_value,
                class: "bg-foreground/10 h-1.5 overflow-hidden rounded-full",
                span { style: fill_style, class: fill_class }
            }
            p { class: note_class,
                Swap { swap_key: note.clone(), "{note}" }
            }
        }
    }
}

/// Asks before a new key replaces the old one: Escape keeps the key.
#[component]
fn RegenerateConfirm(
    license: License,
    #[props(!optional)] pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<LicenseId>,
) -> Element {
    let id = license.id;
    let product = license.product;
    let holders_line = holders_line_of(&license);
    let confirm_key = format!("confirm-{}", id.value());
    let is_confirm_pressed = pressed == Some(confirm_key.as_str());
    let confirm_class = pressed_solid_of(is_confirm_pressed);
    let keep_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.call(());
    };
    rsx! {
        div {
            role: "group",
            "aria-label": "Regenerate the key for {product}",
            onkeydown: keep_on_escape,
            class: "bg-destructive/[0.06] flex flex-col gap-3 rounded-lg p-3",
            p { class: "text-[13px] text-pretty",
                span { class: "font-medium", "The old key stops working at once." }
                " {holders_line}"
            }
            div { class: "flex flex-wrap justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-keep-key": id.value(),
                    onclick: move |_| on_keep.call(()),
                    "Keep this key"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_confirm.call(id),
                    class: confirm_class,
                    "Regenerate key"
                }
            }
        }
    }
}

/// One license: its product, its key hidden in the middle, the places in use, and a Regenerate
/// that asks first, in place.
#[component]
pub fn LicenseCard(
    license: License,
    state: LicenseState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_reveal: EventHandler<LicenseId>,
    on_copy: EventHandler<License>,
    on_regenerate: EventHandler<LicenseId>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<LicenseId>,
) -> Element {
    let title_id = use_id();
    let id = license.id;
    let product = license.product;
    let is_revealed = state.revealed_ids.contains(&id);
    let is_copied = state.copied_id == Some(id);
    let is_confirming = state.confirming_id == Some(id);
    let is_regenerating = state.regenerating_id == Some(id);
    let is_fresh = state.fresh_ids.contains(&id);
    let term_line = term_line_of(&license, is_fresh);
    let reveal_label = reveal_label_of(is_revealed, product);
    let copy_label = copy_label_of(is_copied, product);
    let reveal_key = format!("reveal-{}", id.value());
    let copy_key = format!("copy-{}", id.value());
    let regenerate_key = format!("regenerate-{}", id.value());
    let reveal_class = pressed_class_of(pressed, &reveal_key);
    let copy_class = pressed_class_of(pressed, &copy_key);
    let is_regenerate_pressed = pressed == Some(regenerate_key.as_str());
    let regenerate_class = pressed_quiet_of(is_regenerate_pressed);
    let regenerate_state = regenerate_state_of(is_regenerating);
    let article_class = cn(&[SURFACE, "flex flex-col gap-4 p-4 @xl:p-5"]);
    rsx! {
        article { "aria-labelledby": title_id.clone(), class: article_class,
            header { class: "flex items-start gap-3",
                CompanyMark { seed: product, size: CompanyMarkSize::Lg }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    h3 { id: title_id, class: "text-sm font-medium", "{product}" }
                    p { class: "text-muted-foreground text-xs", "{license.plan}" }
                }
                Badge { variant: status_variant_of(license.status), "{license.status_label}" }
            }
            div { class: "flex flex-col gap-2",
                div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1",
                    KeyText { groups: license.groups, is_revealed }
                    span { class: "ms-auto flex shrink-0 items-center",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: reveal_label,
                            onclick: move |_| on_reveal.call(id),
                            class: reveal_class,
                            Swap { swap_key: is_revealed.to_string(),
                                if is_revealed {
                                    EyeOffIcon {}
                                }
                                if !is_revealed {
                                    EyeIcon {}
                                }
                            }
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: copy_label,
                            onclick: move |_| on_copy.call(license),
                            class: copy_class,
                            Swap { swap_key: is_copied.to_string(),
                                if is_copied {
                                    CheckIcon {}
                                }
                                if !is_copied {
                                    CopyIcon {}
                                }
                            }
                        }
                    }
                }
                p { class: "text-muted-foreground flex text-xs",
                    Swap { swap_key: term_line.clone(), "{term_line}" }
                }
            }
            SeatMeter { license, is_fresh }
            div { class: "flex flex-col gap-3",
                div { class: "flex justify-end",
                    MorphButton {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "data-regenerate": id.value(),
                        aria_expanded: "{is_confirming}",
                        state: regenerate_state,
                        labels: regenerate_labels(),
                        onclick: move |_| on_regenerate.call(id),
                        class: regenerate_class,
                    }
                }
                Fold { open: is_confirming,
                    RegenerateConfirm {
                        license,
                        pressed,
                        on_keep,
                        on_confirm,
                    }
                }
            }
        }
    }
}
