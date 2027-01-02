use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{Timeline, TimelineContent, TimelineDate, TimelineItem};

use super::parts::dates::stamp_label_of;

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Done,
    Notice,
    Warning,
}

#[derive(Clone)]
struct LogEntry {
    at: &'static str,
    message: &'static str,
    tone: Tone,
}

const WAREHOUSE_LOG: [LogEntry; 4] = [
    LogEntry {
        at: "2026-11-12T10:55:00",
        message: "Pallet BS-20418 put away in rack 01-B.",
        tone: Tone::Done,
    },
    LogEntry {
        at: "2026-11-12T10:50:00",
        message: "Cold room door left open for more than two minutes.",
        tone: Tone::Warning,
    },
    LogEntry {
        at: "2026-11-12T10:45:00",
        message: "Dock 2 scanner back online after a restart.",
        tone: Tone::Done,
    },
    LogEntry {
        at: "2026-11-12T10:40:00",
        message: "Stock count started for aisle 02.",
        tone: Tone::Notice,
    },
];

fn log_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(28.0))
        .rounded(theme().radius_xl)
        .py_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn log_row_look() -> Look {
    Look::new().flex_row().gap_2p5().px_4().py_2p5().group_data(
        "timeline",
        "orientation=vertical",
        |look| look.ml_0().not_last(|look| look.pb_2p5()),
    )
}

fn tone_dot_of(tone: Tone) -> Look {
    match tone {
        Tone::Done => Look::new().bg(theme().success),
        Tone::Notice => Look::new().bg(theme().info),
        Tone::Warning => Look::new().bg(theme().warning),
    }
}

fn tone_word_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Done => "Done",
        Tone::Notice => "Notice",
        Tone::Warning => "Warning",
    }
}

struct ToneDot {
    key: Key,
    tone: Tone,
}

component!(ToneDot);

impl ToneDot {
    #[track_caller]
    pub fn new(tone: Tone) -> Self {
        Self {
            key: Key::here(),
            tone,
        }
    }
}

impl RenderOnce for ToneDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, .. } = self;

        let color = tone_dot_of(tone);
        let looks = cn([Look::new().size_1p5().rounded_full(), color]);
        div()
            .look(Look::new().flex().h_5().flex_shrink_0().items_center())
            .data("aria-hidden", true)
            .child(div().look(looks))
    }
}

fn entry_of(entry: &'static LogEntry, step: u32) -> AnyElement {
    let word = tone_word_of(entry.tone);
    let stamp = stamp_label_of(entry.at);
    TimelineItem::new()
        .key(entry.at)
        .look(log_row_look())
        .step(step)
        .role(Role::ListItem)
        .child(ToneDot::new(entry.tone))
        .child(
            TimelineContent::new()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .line_height(rems(1.25)),
                )
                .child(div().look(Look::new().sr_only()).child(format!("{word}: ")))
                .child(entry.message)
                .child(
                    TimelineDate::new()
                        .look(Look::new().mt_1().mb_0())
                        .child(stamp),
                ),
        )
        .into_any_element()
}

pub struct Timeline09 {
    key: Key,
}

component!(Timeline09);
ndekoui_gpui::default_new!(Timeline09);

#[allow(dead_code)]
impl Timeline09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .look(log_card_look())
            .role(Role::List)
            .aria_label("Brightmoor Supply warehouse log")
            .children(
                WAREHOUSE_LOG
                    .iter()
                    .zip(1u32..)
                    .map(|(entry, step)| entry_of(entry, step)),
            )
    }
}
