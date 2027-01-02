use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mood {
    Angry,
    Sad,
    Neutral,
    Happy,
    Laughing,
}

#[derive(Clone)]
struct MoodItem {
    value: Mood,
    label: &'static str,
}

const MOODS: &[MoodItem] = &[
    MoodItem {
        value: Mood::Angry,
        label: "Angry",
    },
    MoodItem {
        value: Mood::Sad,
        label: "Sad",
    },
    MoodItem {
        value: Mood::Neutral,
        label: "Neutral",
    },
    MoodItem {
        value: Mood::Happy,
        label: "Happy",
    },
    MoodItem {
        value: Mood::Laughing,
        label: "Laughing",
    },
];

fn mood_option_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme().card)
        .text_color(theme().muted_foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW | Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| {
            look.text_color(theme().primary_ink)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                    BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                        .blur_radius(px(16.0))
                        .spread_radius(px(-8.0)),
                ])
                .ring_color(theme().primary.opacity(0.45))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn mood_text(mood: Mood) -> &'static str {
    match mood {
        Mood::Angry => "angry",
        Mood::Sad => "sad",
        Mood::Neutral => "neutral",
        Mood::Happy => "happy",
        Mood::Laughing => "laughing",
    }
}

fn round_eyes() -> Shapes {
    Shapes::new()
        .shape(
            paint::circle(9.0, 10.0, 1.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current())))
                .attribute("stroke", "none"),
        )
        .shape(
            paint::circle(15.0, 10.0, 1.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current())))
                .attribute("stroke", "none"),
        )
}

fn face_features(mood: Mood) -> Shapes {
    match mood {
        Mood::Angry => Shapes::new()
            .shape(paint::path("M7.75 7.75 10.25 9M16.25 7.75 13.75 9"))
            .shapes(round_eyes())
            .shape(paint::path("M8.75 16.5c1.75-1.6 4.75-1.6 6.5 0")),
        Mood::Sad => Shapes::new()
            .shapes(round_eyes())
            .shape(paint::path("M8.75 16.25c1.75-1.75 4.75-1.75 6.5 0")),
        Mood::Neutral => Shapes::new()
            .shapes(round_eyes())
            .shape(paint::path("M9 15.25h6")),
        Mood::Happy => Shapes::new()
            .shapes(round_eyes())
            .shape(paint::path("M8.5 14.25c1.75 2 5.25 2 7 0")),
        Mood::Laughing => Shapes::new()
            .shape(paint::path(
                "M7.75 10.25c.6-.8 1.9-.8 2.5 0M13.75 10.25c.6-.8 1.9-.8 2.5 0",
            ))
            .shape(paint::path("M8 13.5h8a4 4 0 0 1-8 0Z")),
    }
}

struct MoodFace {
    key: Key,
    mood: Mood,
}

component!(MoodFace);

impl MoodFace {
    #[track_caller]
    pub fn new(mood: Mood) -> Self {
        Self {
            key: Key::here(),
            mood,
        }
    }
}

impl RenderOnce for MoodFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mood, .. } = self;

        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().fill_none(),
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
                Look::new().h(px(20.0)),
                Look::new().w(px(20.0)),
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::circle(12.0, 12.0, 9.25)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shapes(face_features(mood))
    }
}

pub struct Radio17 {
    key: Key,
}

component!(Radio17);
ndekoui_gpui::default_new!(Radio17);

#[allow(dead_code)]
impl Radio17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio17 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("How did it go?"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().gap_1p5())
                    .default_value("neutral")
                    .children(MOODS.iter().map(|mood| {
                        html::label()
                            .key(mood_text(mood.value))
                            .look(mood_option_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(mood_text(mood.value)),
                            )
                            .child(MoodFace::new(mood.value))
                            .child(div().look(Look::new().sr_only()).child(mood.label))
                    })),
            )
    }
}
