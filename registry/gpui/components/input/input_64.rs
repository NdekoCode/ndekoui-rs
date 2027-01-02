use gpui::Role;
use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::icons::{CheckIcon, CircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

struct Rule {
    label: &'static str,
    is_met_by: fn(&str) -> bool,
}

const MIN_LENGTH: usize = 12;

fn has_min_length(password: &str) -> bool {
    let length = js_length(password);
    length >= MIN_LENGTH
}

fn has_mixed_case(password: &str) -> bool {
    let has_lower = password.chars().any(|letter| letter.is_ascii_lowercase());
    let has_upper = password.chars().any(|letter| letter.is_ascii_uppercase());
    has_lower && has_upper
}

fn has_number(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_digit())
}

fn has_symbol(password: &str) -> bool {
    password
        .chars()
        .any(|letter| !letter.is_ascii_alphanumeric())
}

const RULES: [Rule; 4] = [
    Rule {
        label: "12+ characters",
        is_met_by: has_min_length,
    },
    Rule {
        label: "Upper and lower case",
        is_met_by: has_mixed_case,
    },
    Rule {
        label: "A number",
        is_met_by: has_number,
    },
    Rule {
        label: "A symbol",
        is_met_by: has_symbol,
    },
];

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

fn badge_variant_of(is_met: bool) -> BadgeVariant {
    if is_met {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn badge_ink_of(is_met: bool) -> Look {
    if is_met {
        return Look::new();
    }
    Look::new().text_color(theme().muted_foreground)
}

fn rule_status_of(is_met: bool) -> &'static str {
    if is_met {
        return "met";
    }
    "not met yet"
}

fn met_count_of(password: &str) -> usize {
    let met = RULES.iter().filter(|rule| (rule.is_met_by)(password));
    met.count()
}

fn summary_of(met_count: usize) -> String {
    let total = RULES.len();
    if met_count == total {
        return "Every rule is met".to_string();
    }
    format!("{met_count} of {total} rules met")
}

fn rule_glyph_of(is_met: bool) -> AnyElement {
    if is_met {
        return CheckIcon::new().stroke_width(2.25).into_any_element();
    }
    CircleIcon::new()
        .look(Look::new().opacity(0.6))
        .into_any_element()
}

pub struct Input64 {
    key: Key,
}

component!(Input64);
ndekoui_gpui::default_new!(Input64);

#[allow(dead_code)]
impl Input64 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input64 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let password = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_motion = swap_variants_of(should_reduce_motion());
        let typed = password();
        let met_count = met_count_of(&typed);
        let change_password = move |text: String| password.set(text);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Password"))
                    .child(
                        Input::new()
                            .r#type("password")
                            .placeholder("Choose a password")
                            .value(typed.clone())
                            .on_value_change(change_password),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label("Password rules")
                    .children(RULES.iter().map(|rule| {
                        RuleBadge::new(swap_motion)
                            .key(rule.label)
                            .label(rule.label)
                            .is_met((rule.is_met_by)(&typed))
                    })),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(summary_of(met_count)),
            )
    }
}

struct RuleBadge {
    key: Key,
    label: &'static str,
    is_met: bool,
    motion: PresenceMotion,
}

component!(RuleBadge);

impl RuleBadge {
    #[track_caller]
    pub fn new(motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            is_met: false,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_met(mut self, is_met: bool) -> Self {
        self.is_met = is_met;
        self
    }
}

impl RenderOnce for RuleBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            is_met,
            motion,
            ..
        } = self;

        let ink = badge_ink_of(is_met);
        let look = cn([
            Look::new().transition(Moves::COLORS, 150, Curve::Default),
            ink,
        ]);
        let swap = use_swap(window, cx, &is_met, |is_met: &bool| *is_met);
        let rows = swap.rows();
        // A badge in a line of text stands on its baseline, in the height of that line.
        div().look(Look::new().flex().h_6().items_end()).child(
            Badge::new()
                .look(look)
                .variant(badge_variant_of(is_met))
                .child(
                    div()
                        .look(Look::new().relative().flex())
                        .children(rows.into_iter().map(|row| {
                            GlyphRow::new(row.presence, motion)
                                .key(row.key.to_string())
                                .is_met(row.item)
                        })),
                )
                .child(label)
                .child(
                    div()
                        .look(Look::new().sr_only())
                        .child(format!(", {}", rule_status_of(is_met))),
                ),
        )
    }
}

struct GlyphRow {
    key: Key,
    is_met: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_met: false,
            presence,
            motion,
        }
    }

    pub fn is_met(mut self, is_met: bool) -> Self {
        self.is_met = is_met;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_met,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(rule_glyph_of(is_met))
            .carried(presence)
    }
}
