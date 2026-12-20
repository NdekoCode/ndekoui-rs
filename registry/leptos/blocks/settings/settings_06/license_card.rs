use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, EyeIcon, EyeOffIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn group_at(shown: &[&'static str], index: usize) -> &'static str {
    let Some(group) = shown.get(index) else {
        return MASK;
    };
    group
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

fn reveal_icon_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

fn copy_icon_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

/// The license as the state holds it now, or as it started.
fn live_license_of(state: &LicenseState, start: License) -> License {
    let found = state.licenses.iter().find(|license| license.id == start.id);
    found.copied().unwrap_or(start)
}

/// One drawing of a group, rolling in or out.
#[component]
fn RollingText(
    text: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="inline-block" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}

/// One group of the key: a new text rolls in from below as the old one rolls out above.
#[component]
fn GroupSlot(text: Signal<&'static str>, index: usize) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || roll_of(should_reduce_motion.get(), index));
    let texts = Signal::derive(move || vec![text.get()]);
    let list = use_presence_list(texts, |text: &&'static str| *text, PresenceMode::PopLayout);
    view! {
        <span class="relative inline-flex overflow-hidden">
            <For each=move || list.rows() key=|row| row.key let:row>
                <RollingText text=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// Each group rolls on its own, a beat after the one before: shown, hidden or made anew.
#[component]
fn KeyText(
    groups: Signal<[&'static str; GROUP_COUNT]>,
    is_revealed: Signal<bool>,
) -> impl IntoView {
    let spoken = move || groups.with(|groups| spoken_key_of(groups, is_revealed.get()));
    let shown =
        Memo::new(move |_| groups.with(|groups| shown_groups_of(groups, is_revealed.get())));
    let slots = (0..GROUP_COUNT).map(move |index| {
        let has_dash = index > 0;
        let text = Signal::derive(move || shown.with(|shown| group_at(shown, index)));
        view! {
            {has_dash.then(|| view! { <span class="text-muted-foreground px-0.5">"-"</span> })}
            <GroupSlot text=text index=index />
        }
    });
    view! {
        <span class="flex min-w-0 flex-wrap items-center font-mono text-[13px]">
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true" class="flex flex-wrap items-center">
                {slots.collect_view()}
            </span>
        </span>
    }
}

/// The places in use against the limit, with what is left or what the limit stops.
#[component]
fn SeatMeter(license: Memo<License>, is_fresh: Signal<bool>) -> impl IntoView {
    let label = license.get_untracked().meter_label;
    let tone = Memo::new(move |_| license.with(|license| tone_of(license.used, license.limit)));
    let used = Signal::derive(move || license.with(|license| f64::from(license.used)));
    let limit = move || license.with(|license| license.limit);
    let used_text = move || license.with(|license| license.used.to_string());
    let limit_text = move || limit().to_string();
    let spoken_value = move || license.with(spoken_value_of);
    let fill_style = move || license.with(fill_style_of);
    let fill_class = move || cn(&[FILL, fill_tone_of(tone.get())]);
    let note = Signal::derive(move || {
        let fresh = is_fresh.get();
        license.with(|license| meter_note_of(license, fresh))
    });
    let note_class = move || cn(&["text-xs text-pretty", note_tone_of(tone.get())]);
    view! {
        <div class="flex flex-col gap-1.5">
            <p class="flex items-baseline justify-between gap-3 text-xs">
                <span class="text-muted-foreground">{label}</span>
                <span class="tabular-nums">
                    <MotionNumber value=used />
                    <span class="text-muted-foreground">" of " {limit}</span>
                </span>
            </p>
            <div
                role="meter"
                aria-label=label
                aria-valuemin="0"
                aria-valuemax=limit_text
                aria-valuenow=used_text
                aria-valuetext=spoken_value
                class="bg-foreground/10 h-1.5 overflow-hidden rounded-full"
            >
                <span style=fill_style class=fill_class />
            </div>
            <p class=note_class>
                <Swap swap_key=note>{move || note.get()}</Swap>
            </p>
        </div>
    }
}

/// Asks before a new key replaces the old one: Escape keeps the key.
#[component]
fn RegenerateConfirm(
    license: Memo<License>,
    pressed: Signal<Option<&'static str>>,
    on_keep: Callback<()>,
    on_confirm: Callback<LicenseId>,
) -> impl IntoView {
    let start = license.get_untracked();
    let id = start.id;
    let group_label = format!("Regenerate the key for {}", start.product);
    let holders_line = move || license.with(holders_line_of);
    let confirm_key = format!("confirm-{}", id.value());
    let confirm_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(confirm_key.as_str());
        pressed_solid_of(is_pressed).to_string()
    });
    let keep_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.run(());
    };
    view! {
        <div
            role="group"
            aria-label=group_label
            on:keydown=keep_on_escape
            class="bg-destructive/[0.06] flex flex-col gap-3 rounded-lg p-3"
        >
            <p class="text-[13px] text-pretty">
                <span class="font-medium">"The old key stops working at once."</span>
                " "
                {holders_line}
            </p>
            <div class="flex flex-wrap justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-keep-key=id.value()
                    on_click=move |_| on_keep.run(())
                >
                    "Keep this key"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Sm
                    on_click=move |_| on_confirm.run(id)
                    class=confirm_class
                >
                    "Regenerate key"
                </Button>
            </div>
        </div>
    }
}

fn pressed_class_of(pressed: Option<&str>, key: &str) -> String {
    let is_pressed = pressed == Some(key);
    cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
}

/// One license: its product, its key hidden in the middle, the places in use, and a Regenerate
/// that asks first, in place.
#[component]
pub fn LicenseCard(
    start: License,
    state: Signal<LicenseState>,
    pressed: Signal<Option<&'static str>>,
    on_reveal: Callback<LicenseId>,
    on_copy: Callback<License>,
    on_regenerate: Callback<LicenseId>,
    on_keep: Callback<()>,
    on_confirm: Callback<LicenseId>,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let id = start.id;
    let product = start.product;
    let license = Memo::new(move |_| state.with(|state| live_license_of(state, start)));
    let groups = Signal::derive(move || license.with(|license| license.groups));
    let is_revealed = Signal::derive(move || state.with(|state| state.revealed_ids.contains(&id)));
    let is_copied = Signal::derive(move || state.with(|state| state.copied_id == Some(id)));
    let is_confirming = Signal::derive(move || state.with(|state| state.confirming_id == Some(id)));
    let is_regenerating =
        Signal::derive(move || state.with(|state| state.regenerating_id == Some(id)));
    let is_fresh = Signal::derive(move || state.with(|state| state.fresh_ids.contains(&id)));
    let term_line = Signal::derive(move || {
        let fresh = is_fresh.get();
        license.with(|license| term_line_of(license, fresh))
    });
    let reveal_label = move || reveal_label_of(is_revealed.get(), product);
    let copy_label = move || copy_label_of(is_copied.get(), product);
    let reveal_key = format!("reveal-{}", id.value());
    let copy_key = format!("copy-{}", id.value());
    let regenerate_key = format!("regenerate-{}", id.value());
    let reveal_class = Signal::derive(move || pressed_class_of(pressed.get(), &reveal_key));
    let copy_class = Signal::derive(move || pressed_class_of(pressed.get(), &copy_key));
    let regenerate_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(regenerate_key.as_str());
        pressed_quiet_of(is_pressed).to_string()
    });
    let reveal_swap = Signal::derive(move || is_revealed.get().to_string());
    let copy_swap = Signal::derive(move || is_copied.get().to_string());
    let regenerate_state = Signal::derive(move || regenerate_state_of(is_regenerating.get()));
    let is_expanded = move || is_confirming.get().to_string();
    let article_class = cn(&[SURFACE, "flex flex-col gap-4 p-4 @xl:p-5"]);
    view! {
        <article aria-labelledby=labelled_by class=article_class>
            <header class="flex items-start gap-3">
                <CompanyMark seed=product size=CompanyMarkSize::Lg />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h3 id=title_id class="text-sm font-medium">
                        {product}
                    </h3>
                    <p class="text-muted-foreground text-xs">{start.plan}</p>
                </div>
                <Badge variant=status_variant_of(start.status)>{start.status_label}</Badge>
            </header>
            <div class="flex flex-col gap-2">
                <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1">
                    <KeyText groups=groups is_revealed=is_revealed />
                    <span class="ms-auto flex shrink-0 items-center">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label=reveal_label
                            on_click=move |_| on_reveal.run(id)
                            class=reveal_class
                        >
                            <Swap swap_key=reveal_swap>{move || reveal_icon_of(is_revealed.get())}</Swap>
                        </Button>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label=copy_label
                            on_click=move |_| on_copy.run(license.get_untracked())
                            class=copy_class
                        >
                            <Swap swap_key=copy_swap>{move || copy_icon_of(is_copied.get())}</Swap>
                        </Button>
                    </span>
                </div>
                <p class="text-muted-foreground flex text-xs">
                    <Swap swap_key=term_line>{move || term_line.get()}</Swap>
                </p>
            </div>
            <SeatMeter license=license is_fresh=is_fresh />
            <div class="flex flex-col gap-3">
                <div class="flex justify-end">
                    <MorphButton
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        attr:data-regenerate=id.value()
                        attr:aria-expanded=is_expanded
                        state=regenerate_state
                        labels=regenerate_labels()
                        on_click=move |_| on_regenerate.run(id)
                        class=regenerate_class
                    />
                </div>
                <Fold open=is_confirming>
                    <RegenerateConfirm
                        license=license
                        pressed=pressed
                        on_keep=on_keep
                        on_confirm=on_confirm
                    />
                </Fold>
            </div>
        </article>
    }
}
