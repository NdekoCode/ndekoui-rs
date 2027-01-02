use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, EyeIcon, EyeOffIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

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
use super::settings_frame::surface_look;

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

fn fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 500, Curve::OutStrong)
}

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

fn fill_tone_of(tone: Tone) -> Look {
    match tone {
        Tone::Calm => Look::new().bg(theme().primary),
        Tone::Near => Look::new().bg(theme().warning),
    }
}

fn note_tone_of(tone: Tone) -> Look {
    match tone {
        Tone::Calm => Look::new().text_color(theme().muted_foreground),
        Tone::Near => Look::new().text_color(theme().warning_foreground),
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

fn fill_style_of(license: &License) -> Look {
    let used = f64::from(license.used);
    let limit = f64::from(license.limit);
    let share = used / limit;
    Look::new().scale_x(share as f32)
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

fn pressed_look_of(pressed: Option<&str>, key: &str) -> Look {
    let is_pressed = pressed == Some(key);
    cn([
        Look::new().text_color(theme().muted_foreground),
        pressed_quiet_of(is_pressed),
    ])
}

struct RollingText {
    key: Key,
    text: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(RollingText);

impl RollingText {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: "",
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for RollingText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}

struct GroupSlot {
    key: Key,
    text: &'static str,
    index: usize,
}

component!(GroupSlot);

impl GroupSlot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
            index: 0,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for GroupSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, index, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = roll_of(should_reduce_motion(), index);
        let texts = vec![text];
        let list = use_presence_list(window, cx, &texts, text_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        div()
            .look(Look::new().relative().flex().overflow_hidden())
            .children(rows.into_iter().map(|row| {
                RollingText::new(row.presence, motion)
                    .key(row.key)
                    .text(row.item)
            }))
    }
}

struct KeyText {
    key: Key,
    groups: [&'static str; GROUP_COUNT],
    is_revealed: bool,
}

component!(KeyText);

impl KeyText {
    #[track_caller]
    pub fn new(groups: [&'static str; GROUP_COUNT]) -> Self {
        Self {
            key: Key::here(),
            groups,
            is_revealed: false,
        }
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }
}

impl RenderOnce for KeyText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            groups,
            is_revealed,
            ..
        } = self;

        let spoken = spoken_key_of(&groups, is_revealed);
        let shown = shown_groups_of(&groups, is_revealed);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .font_family(MONO)
                    .text_size(px(13.0)),
            )
            .child(div().look(Look::new().sr_only()).child(spoken))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center())
                    .data("aria-hidden", true)
                    .children(shown.into_iter().enumerate().flat_map(|(index, group)| {
                        Roots::new()
                            .when(index > 0, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_0p5(),
                                        )
                                        .child("-"),
                                )
                            })
                            .child(
                                GroupSlot::new()
                                    .key(format!("group-{index}"))
                                    .text(group)
                                    .index(index),
                            )
                    })),
            )
    }
}

struct SeatMeter {
    key: Key,
    license: License,
    is_fresh: bool,
}

component!(SeatMeter);

impl SeatMeter {
    #[track_caller]
    pub fn new(license: License) -> Self {
        Self {
            key: Key::here(),
            license,
            is_fresh: false,
        }
    }

    pub fn is_fresh(mut self, is_fresh: bool) -> Self {
        self.is_fresh = is_fresh;
        self
    }
}

impl RenderOnce for SeatMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            license, is_fresh, ..
        } = self;

        let label = license.meter_label;
        let used = license.used;
        let limit = license.limit;
        let used_value = f64::from(used);
        let tone = tone_of(used, limit);
        let spoken_value = spoken_value_of(&license);
        let fill_style = fill_style_of(&license);
        let own_fill_look = cn([fill_look(), fill_tone_of(tone)]);
        let note = meter_note_of(&license, is_fresh);
        let note_look = cn([
            Look::new().text_xs().line_height(rems(1.0)),
            note_tone_of(tone),
        ]);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(label),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().tabular())
                            .child(MotionNumber::new().value(used_value))
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(" of {limit}")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.1))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Meter)
                    .aria_label(label)
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value((limit) as f64)
                    .aria_numeric_value((used) as f64)
                    .aria_value(spoken_value)
                    .child(div().look(cn([fill_style, own_fill_look]))),
            )
            .child(
                div().look(note_look).child(
                    Swap::new()
                        .swap_key(note.clone())
                        .content(move || note.clone()),
                ),
            )
    }
}

struct RegenerateConfirm {
    key: Key,
    license: License,
    pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<LicenseId>,
}

component!(RegenerateConfirm);

impl RegenerateConfirm {
    #[track_caller]
    pub fn new(license: License) -> Self {
        Self {
            key: Key::here(),
            license,
            pressed: None,
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(LicenseId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for RegenerateConfirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            license,
            pressed,
            on_keep,
            on_confirm,
            ..
        } = self;

        let id = license.id;
        let product = license.product;
        let holders_line = holders_line_of(&license);
        let confirm_key = format!("confirm-{}", id.value());
        let is_confirm_pressed = pressed == Some(confirm_key.as_str());
        let confirm_look = pressed_solid_of(is_confirm_pressed);
        let keep_on_escape = {
            let on_keep = on_keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_keep.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.06))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Group)
            .aria_label(format!("Regenerate the key for {product}"))
            .on_key_down(keep_on_escape)
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("The old key stops working at once."),
                    )
                    .child(format!(" {holders_line}")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .data(format!("keep-key={}", id.value()), true)
                            .on_click(move |_| on_keep.call(()))
                            .child("Keep this key"),
                    )
                    .child(
                        Button::new()
                            .look(confirm_look)
                            .r#type("button")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_confirm.call(id))
                            .child("Regenerate key"),
                    ),
            )
    }
}

pub struct LicenseCard {
    key: Key,
    license: License,
    state: LicenseState,
    pressed: Option<&'static str>,
    on_reveal: EventHandler<LicenseId>,
    on_copy: EventHandler<License>,
    on_regenerate: EventHandler<LicenseId>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<LicenseId>,
}

component!(LicenseCard);

#[allow(dead_code)]
impl LicenseCard {
    #[track_caller]
    pub fn new(license: License, state: LicenseState) -> Self {
        Self {
            key: Key::here(),
            license,
            state,
            pressed: None,
            on_reveal: Callback::new(|_| {}),
            on_copy: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(LicenseId) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(License) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(LicenseId) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(LicenseId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for LicenseCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            license,
            state,
            pressed,
            on_reveal,
            on_copy,
            on_regenerate,
            on_keep,
            on_confirm,
            ..
        } = self;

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
        let reveal_look = pressed_look_of(pressed, &reveal_key);
        let copy_look = pressed_look_of(pressed, &copy_key);
        let is_regenerate_pressed = pressed == Some(regenerate_key.as_str());
        let regenerate_look = pressed_quiet_of(is_regenerate_pressed);
        let regenerate_state = regenerate_state_of(is_regenerating);
        let article_look = cn([
            surface_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .at_container(px(576.0), |look| look.p_5()),
        ]);
        div()
            .look(article_look)
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(CompanyMark::new().seed(product).size(CompanyMarkSize::Lg))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(product),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(license.plan),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(status_variant_of(license.status))
                            .child(license.status_label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .py_1()
                                    .pl_3()
                                    .pr_1(),
                            )
                            .child(KeyText::new(license.groups).is_revealed(is_revealed))
                            .child(
                                div()
                                    .look(
                                        Look::new().ml_auto().flex().flex_shrink_0().items_center(),
                                    )
                                    .child(
                                        Button::new()
                                            .look(reveal_look)
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(reveal_label)
                                            .on_click({
                                                let id = id.clone();
                                                move |_| on_reveal.call(id)
                                            })
                                            .child(
                                                Swap::new()
                                                    .swap_key(is_revealed.to_string())
                                                    .content(move || {
                                                        Roots::new()
                                                            .when(is_revealed, |parent| {
                                                                parent.child(EyeOffIcon::new())
                                                            })
                                                            .when(!is_revealed, |parent| {
                                                                parent.child(EyeIcon::new())
                                                            })
                                                    }),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .look(copy_look)
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(copy_label)
                                            .on_click({
                                                let license = license.clone();
                                                move |_| on_copy.call(license)
                                            })
                                            .child(
                                                Swap::new()
                                                    .swap_key(is_copied.to_string())
                                                    .content(move || {
                                                        Roots::new()
                                                            .when(is_copied, |parent| {
                                                                parent.child(CheckIcon::new())
                                                            })
                                                            .when(!is_copied, |parent| {
                                                                parent.child(CopyIcon::new())
                                                            })
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(term_line.clone())
                                    .content(move || term_line.clone()),
                            ),
                    ),
            )
            .child(SeatMeter::new(license).is_fresh(is_fresh))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div().look(Look::new().flex().justify_end()).child(
                            MorphButton::new()
                                .look(regenerate_look)
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .data(format!("regenerate={}", id.value()), true)
                                .aria_expanded(is_confirming)
                                .state(regenerate_state)
                                .labels(regenerate_labels())
                                .on_click(move |_| on_regenerate.call(id)),
                        ),
                    )
                    .child(
                        Fold::new().open(is_confirming).child(
                            RegenerateConfirm::new(license)
                                .pressed(pressed)
                                .on_keep(move |event| on_keep.call(event))
                                .on_confirm(move |event| on_confirm.call(event)),
                        ),
                    ),
            )
    }
}
