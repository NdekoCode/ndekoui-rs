use leptos::ev;
use leptos::prelude::*;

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
pub fn Rating04() -> impl IntoView {
    let skills = RwSignal::new(SKILLS.to_vec());
    let shown = RwSignal::new("own".to_string());
    let is_changed = move || skills.with(|skills| *skills != SKILLS);
    let talk_text = move || skills.with(|skills| talk_text_of(skills));
    let rows = SKILLS.into_iter().enumerate().map(move |(index, first)| {
        let name = first.name;
        let skill = Memo::new(move |_| skills.with(|skills| skills[index]));
        let own = MaybeProp::derive(move || Some(skill.get().own));
        let lead = first.lead;
        let gap_tone = Signal::derive(move || gap_tone_of(skill.get()));
        let content = move || match shown.get().as_str() {
            "gap" => view! {
                <Badge variant=gap_tone>{move || gap_label_of(skill.get())}</Badge>
                <div class="flex flex-col">
                    <Rating label="Your view" value=own size=RatingSize::Sm read_only=true />
                    <Rating label="The lead's view" value=lead size=RatingSize::Sm read_only=true />
                </div>
            }
            .into_any(),
            "lead" => view! {
                <span class="text-muted-foreground text-xs">{level_of(lead)}</span>
                <Rating label=name value=lead read_only=true />
            }
            .into_any(),
            _ => view! {
                <span class="text-muted-foreground text-xs">
                    {move || level_of(skill.get().own)}
                </span>
                <Rating
                    label=name
                    step=RatingStep::Half
                    value=own
                    on_value_change=move |next: f64| {
                        skills.update(|skills| skills[index].own = next)
                    }
                />
            }
            .into_any(),
        };
        view! {
            <li class="flex min-h-11 flex-wrap items-center gap-x-3 gap-y-1">
                <span class="min-w-40 flex-1 text-[13px]">{name}</span>
                {content}
            </li>
        }
    });
    view! {
        <section aria-label="Skill review" class=CARD>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <h3 class="text-sm font-medium">"Carpentry skills, spring review"</h3>
                <Segments
                    label="Whose view"
                    value=shown
                    segments=views()
                    on_value_change=move |next: String| shown.set(next)
                />
            </div>
            <ul class="flex flex-col gap-1 max-sm:gap-3">{rows.collect_view()}</ul>
            <div class="flex min-h-9 items-center justify-between gap-3">
                <p aria-live="polite" class="text-muted-foreground text-xs">
                    {talk_text}
                </p>
                <Show when=is_changed>
                    <Button
                        variant=ButtonVariant::Ghost
                        on_click=move |_: ev::MouseEvent| skills.set(SKILLS.to_vec())
                    >
                        "Undo my changes"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
