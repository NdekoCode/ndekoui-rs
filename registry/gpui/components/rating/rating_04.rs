use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::rating::{Rating, RatingSize, RatingStep};
use crate::components::ui::segments::{Segment, Segments};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const LEVELS: [&str; 6] = [
    "Not started",
    "Learning",
    "With help",
    "On my own",
    "Can teach it",
    "Sets the standard",
];

const GAP_LIMIT: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Skill {
    name: &'static str,
    own: f64,
    lead: f64,
}

const SKILLS: [Skill; 5] = [
    Skill {
        name: "Reading a floor plan",
        own: 4.0,
        lead: 4.0,
    },
    Skill {
        name: "Estimating the timber",
        own: 3.5,
        lead: 2.0,
    },
    Skill {
        name: "Working at height",
        own: 2.0,
        lead: 3.5,
    },
    Skill {
        name: "Finishing by hand",
        own: 4.5,
        lead: 4.0,
    },
    Skill {
        name: "Talking with clients",
        own: 0.0,
        lead: 3.0,
    },
];

fn views() -> Vec<Segment> {
    vec![
        Segment::new("own", "My view"),
        Segment::new("lead", "Lead's view"),
        Segment::new("gap", "Side by side"),
    ]
}

fn level_of(score: f64) -> &'static str {
    let whole = score.floor() as usize;
    LEVELS.get(whole).copied().unwrap_or(LEVELS[0])
}

fn gap_tone_of(skill: Skill) -> BadgeVariant {
    let gap = (skill.own - skill.lead).abs();
    if gap <= GAP_LIMIT {
        return BadgeVariant::Success;
    }
    BadgeVariant::Warning
}

fn gap_label_of(skill: Skill) -> &'static str {
    let gap = skill.own - skill.lead;
    if gap.abs() <= GAP_LIMIT {
        return "You agree";
    }
    if gap > 0.0 {
        return "Rated higher by you";
    }
    "Rated higher by lead"
}

fn talk_text_of(skills: &[Skill]) -> String {
    let apart = skills
        .iter()
        .filter(|skill| (skill.own - skill.lead).abs() > GAP_LIMIT);
    match apart.count() {
        0 => "Nothing to settle at the review.".to_string(),
        1 => "1 skill to talk about at the review.".to_string(),
        count => format!("{count} skills to talk about at the review."),
    }
}

pub struct Rating04 {
    key: Key,
}

component!(Rating04);
ndekoui_gpui::default_new!(Rating04);

#[allow(dead_code)]
impl Rating04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Rating04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skills = use_signal(window, cx, || SKILLS.to_vec());
        let shown = use_signal(window, cx, || "own".to_string());
        let mode = shown();
        let is_gap = mode == "gap";
        let is_changed = *skills.read() != SKILLS;
        let talk_text = talk_text_of(&skills.read());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Skill review")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Carpentry skills, spring review"),
                    )
                    .child(
                        Segments::new()
                            .label("Whose view")
                            .value(mode.clone())
                            .segments(views())
                            .on_value_change(move |next: String| shown.set(next)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .max_sm(|look| look.gap_3()),
                    )
                    .role(Role::List)
                    .children(
                        skills
                            .cloned()
                            .into_iter()
                            .enumerate()
                            .map(|(index, skill)| {
                                div()
                                    .id(skill.name)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_h_11()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().min_w_40().flex_1().text_size(px(13.0)),
                                            )
                                            .child(skill.name),
                                    )
                                    .map(|parent| {
                                        if is_gap {
                                            return parent
                                                .child(
                                                    Badge::new()
                                                        .variant(gap_tone_of(skill))
                                                        .child(gap_label_of(skill)),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col())
                                                        .child(
                                                            Rating::new()
                                                                .label("Your view")
                                                                .value(skill.own)
                                                                .size(RatingSize::Sm)
                                                                .read_only(true),
                                                        )
                                                        .child(
                                                            Rating::new()
                                                                .label("The lead's view")
                                                                .value(skill.lead)
                                                                .size(RatingSize::Sm)
                                                                .read_only(true),
                                                        ),
                                                );
                                        }
                                        if mode == "lead" {
                                            return parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(level_of(skill.lead)),
                                                )
                                                .child(
                                                    Rating::new()
                                                        .label(skill.name)
                                                        .value(skill.lead)
                                                        .read_only(true),
                                                );
                                        }
                                        parent
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(level_of(skill.own)),
                                            )
                                            .child(
                                                Rating::new()
                                                    .label(skill.name)
                                                    .step(RatingStep::Half)
                                                    .value(skill.own)
                                                    .on_value_change({
                                                        let skills = skills.clone();
                                                        move |next: f64| {
                                                            skills.write()[index].own = next
                                                        }
                                                    }),
                                            )
                                    })
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(talk_text),
                    )
                    .when(is_changed, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| skills.set(SKILLS.to_vec()))
                                .child("Undo my changes"),
                        )
                    }),
            )
    }
}
