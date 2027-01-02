use gpui::Role;
use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, EyeIcon, EyeOffIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

struct Requirement {
    is_met_by: fn(&str) -> bool,
    label: &'static str,
}

fn has_eight_characters(password: &str) -> bool {
    let length = js_length(password);
    length >= 8
}

fn has_number(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_digit())
}

fn has_lowercase(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_lowercase())
}

fn has_uppercase(password: &str) -> bool {
    password.chars().any(|letter| letter.is_ascii_uppercase())
}

const REQUIREMENTS: [Requirement; 4] = [
    Requirement {
        is_met_by: has_eight_characters,
        label: "At least 8 characters",
    },
    Requirement {
        is_met_by: has_number,
        label: "At least 1 number",
    },
    Requirement {
        is_met_by: has_lowercase,
        label: "At least 1 lowercase letter",
    },
    Requirement {
        is_met_by: has_uppercase,
        label: "At least 1 uppercase letter",
    },
];

const MAX_SCORE: usize = REQUIREMENTS.len();

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn strength_fill_look() -> Look {
    Look::new()
        .h_full()
        .w_full()
        .rounded_full()
        .using(|look, vars| look.translate_x(-vars.px("strength-remaining")))
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
}

fn strength_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.08))
        .mt_3()
        .mb_4()
        .h_1()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn requirement_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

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

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn requirement_status_of(is_met: bool) -> &'static str {
    if is_met {
        return "met";
    }
    "not met"
}

fn requirement_ink_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new()
}

fn strength_tone_of(score: usize) -> Look {
    if score == 0 {
        return Look::new().bg(transparent_black());
    }
    if score <= 2 {
        return Look::new().bg(theme().destructive);
    }
    if score == 3 {
        return Look::new().bg(theme().warning);
    }
    Look::new().bg(theme().success)
}

fn strength_label_of(score: usize) -> &'static str {
    if score == 0 {
        return "Enter a password";
    }
    if score <= 2 {
        return "Weak password";
    }
    if score == 3 {
        return "Medium password";
    }
    "Strong password"
}

fn score_of(password: &str) -> usize {
    let met = REQUIREMENTS
        .iter()
        .filter(|requirement| (requirement.is_met_by)(password));
    met.count()
}

fn fill_style_of(score: usize) -> Look {
    let strength_ratio = score as f64 / MAX_SCORE as f64;
    let strength_percent = strength_ratio * 100.0;
    let strength_remaining = 100.0 - strength_percent;
    Look::new().var(
        "strength-remaining",
        relative(strength_remaining as f32 / 100.0),
    )
}

fn visibility_glyph_of(is_visible: bool) -> AnyElement {
    if is_visible {
        return EyeOffIcon::new()
            .look(Look::new().size_4())
            .into_any_element();
    }
    EyeIcon::new().look(Look::new().size_4()).into_any_element()
}

fn requirement_glyph_of(is_met: bool) -> AnyElement {
    if is_met {
        return CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element();
    }
    XIcon::new()
        .look(Look::new().text_color(theme().muted_foreground).size_4())
        .into_any_element()
}

pub struct Input52 {
    key: Key,
}

component!(Input52);
ndekoui_gpui::default_new!(Input52);

#[allow(dead_code)]
impl Input52 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input52 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let password = use_signal(window, cx, String::new);
        let is_visible = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_motion = swap_variants_of(should_reduce_motion());
        let typed = password();
        let visible = is_visible();
        let score = score_of(&typed);
        let strength_label = strength_label_of(score);
        let glyphs = use_swap(window, cx, &visible, |is_visible: &bool| *is_visible);
        let glyph_rows = glyphs.rows();
        let labels = use_swap(window, cx, &strength_label, |label: &&'static str| *label);
        let label_rows = labels.rows();
        let fill_look = cn([strength_fill_look(), strength_tone_of(score)]);
        let fill_style = fill_style_of(score);
        let change_password = move |text: String| password.set(text);
        let toggle_visibility = move |_| is_visible.toggle();
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Password"))
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                Input::new()
                                    .look(Look::new().pr_8())
                                    .id(input_id)
                                    .r#type(input_type_of(visible))
                                    .placeholder("Choose a password")
                                    .value(typed.clone())
                                    .on_value_change(change_password),
                            )
                            .child(
                                html::button()
                                    .look(field_button_look())
                                    .on_click(toggle_visibility)
                                    .aria_label("Show password")
                                    .aria_pressed(visible)
                                    .children(glyph_rows.into_iter().map(|row| {
                                        SwapRow::new(row.presence, swap_motion)
                                            .key(row.key.to_string())
                                            .look(Look::new().flex())
                                            .child(visibility_glyph_of(row.item))
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(strength_track_look())
                    .role(Role::ProgressIndicator)
                    .aria_numeric_value((score) as f64)
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value((MAX_SCORE) as f64)
                    .aria_label("Password strength")
                    .child(div().look(cn([fill_look, fill_style]))),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .mb_2()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("{strength_label}. Must contain:")),
                    )
                    .child(
                        html::inline()
                            .look(Look::new())
                            .data("aria-hidden", true)
                            .child(div().look(Look::new().relative().flex()).children(
                                label_rows.into_iter().map(|row| {
                                    SwapRow::new(row.presence, swap_motion)
                                        .key(row.key)
                                        .look(Look::new().flex())
                                        .child(row.item.to_string())
                                }),
                            ))
                            .child(". Must contain:"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .aria_label("Password requirements")
                    .children(REQUIREMENTS.iter().map(|requirement| {
                        RequirementRow::new(swap_motion)
                            .key(requirement.label)
                            .label(requirement.label)
                            .is_met((requirement.is_met_by)(&typed))
                    })),
            )
    }
}

struct RequirementRow {
    key: Key,
    label: &'static str,
    is_met: bool,
    motion: PresenceMotion,
}

component!(RequirementRow);

impl RequirementRow {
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

impl RenderOnce for RequirementRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            is_met,
            motion,
            ..
        } = self;

        let swap = use_swap(window, cx, &is_met, |is_met: &bool| *is_met);
        let rows = swap.rows();
        let label_look = cn([requirement_label_look(), requirement_ink_of(is_met)]);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .children(rows.into_iter().map(|row| {
                        SwapRow::new(row.presence, motion)
                            .key(row.key.to_string())
                            .look(Look::new().flex())
                            .child(requirement_glyph_of(row.item))
                    })),
            )
            .child(
                div().look(label_look).child(label).child(
                    div()
                        .look(Look::new().sr_only())
                        .child(format!(", requirement {}", requirement_status_of(is_met))),
                ),
            )
    }
}

struct SwapRow {
    key: Key,
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            presence,
            motion,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SwapRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .children(children)
            .carried(presence)
    }
}
