use dioxus::prelude::*;
use ndekoui_dioxus::icons::MenuIcon;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{PERIODS, PeriodId, period_from_value};
use super::period_data::data_of;

/// The range label of every period, so the widest one holds the width.
fn range_labels() -> Vec<String> {
    let mut labels = Vec::new();
    for period in &PERIODS {
        let data = data_of(period.value);
        labels.push(data.range_label.clone());
    }
    labels
}

fn period_segments() -> Vec<Segment> {
    let mut segments = Vec::new();
    for period in &PERIODS {
        let value = period.value.value();
        segments.push(Segment::new(value, period.label));
    }
    segments
}

/// The title of the page and the range it covers, the replay, and the period a person picks.
#[component]
pub fn PageHeader(
    period: PeriodId,
    can_replay: bool,
    on_period_change: EventHandler<PeriodId>,
    on_replay: EventHandler<()>,
    on_open_menu: EventHandler<()>,
) -> Element {
    let range_label = data_of(period).range_label.clone();
    let change_period = move |value: String| {
        let picked = period_from_value(&value);
        on_period_change.call(picked);
    };
    rsx! {
        header { class: "flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2",
            div { class: "flex min-w-0 flex-1 items-center gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    "data-menu-open": "true",
                    aria_label: "Open the sections",
                    aria_haspopup: "dialog",
                    onclick: move |_| on_open_menu.call(()),
                    class: "text-muted-foreground @3xl:hidden",
                    MenuIcon {}
                }
                div { class: "flex min-w-0 flex-col ps-1 leading-tight",
                    h1 { class: "text-sm font-medium", "Marketing" }
                    p { class: "text-muted-foreground text-xs",
                        WordRoll { text: range_label, labels: range_labels() }
                    }
                }
                Badge { variant: BadgeVariant::Secondary, "Illustrative data" }
            }
            div { class: "flex items-center gap-2",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| on_replay.call(()),
                    label: "Replay",
                }
                Segments {
                    value: period.value(),
                    segments: period_segments(),
                    on_value_change: change_period,
                    label: "Period",
                }
            }
        }
    }
}
