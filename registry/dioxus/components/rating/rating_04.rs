use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::rating::{Rating, RatingSize, RatingStep};
use crate::components::ui::segments::{Segment, Segments};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

#[component]
pub fn Rating04() -> Element {
    let mut skills = use_signal(|| SKILLS.to_vec());
    let mut shown = use_signal(|| "own".to_string());
    let mode = shown();
    let is_gap = mode == "gap";
    let is_changed = *skills.read() != SKILLS;
    let talk_text = talk_text_of(&skills.read());
    rsx! {
        section { aria_label: "Skill review", class: CARD,
            div { class: "flex flex-wrap items-center justify-between gap-3",
                h3 { class: "text-sm font-medium", "Carpentry skills, spring review" }
                Segments {
                    label: "Whose view",
                    value: mode.clone(),
                    segments: views(),
                    on_value_change: move |next: String| shown.set(next),
                }
            }
            ul { class: "flex flex-col gap-1 max-sm:gap-3",
                for (index , skill) in skills.cloned().into_iter().enumerate() {
                    li { key: "{skill.name}", class: "flex min-h-11 flex-wrap items-center gap-x-3 gap-y-1",
                        span { class: "min-w-40 flex-1 text-[13px]", "{skill.name}" }
                        if is_gap {
                            Badge { variant: gap_tone_of(skill), "{gap_label_of(skill)}" }
                            div { class: "flex flex-col",
                                Rating { label: "Your view", value: skill.own, size: RatingSize::Sm, read_only: true }
                                Rating { label: "The lead's view", value: skill.lead, size: RatingSize::Sm, read_only: true }
                            }
                        } else if mode == "lead" {
                            span { class: "text-muted-foreground text-xs", "{level_of(skill.lead)}" }
                            Rating { label: skill.name, value: skill.lead, read_only: true }
                        } else {
                            span { class: "text-muted-foreground text-xs", "{level_of(skill.own)}" }
                            Rating {
                                label: skill.name,
                                step: RatingStep::Half,
                                value: skill.own,
                                on_value_change: move |next: f64| skills.write()[index].own = next,
                            }
                        }
                    }
                }
            }
            div { class: "flex min-h-9 items-center justify-between gap-3",
                p { "aria-live": "polite", class: "text-muted-foreground text-xs", "{talk_text}" }
                if is_changed {
                    Button { variant: ButtonVariant::Ghost, onclick: move |_| skills.set(SKILLS.to_vec()),
                        "Undo my changes"
                    }
                }
            }
        }
    }
}
