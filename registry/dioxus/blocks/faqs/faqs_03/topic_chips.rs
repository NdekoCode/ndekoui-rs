use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{TOPICS, Topic};
use super::session::is_pressed_on;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const ITEM: &str = "h-7 gap-1.5 rounded-md px-2.5 text-xs";

fn topic_of(value: &str) -> Option<&'static str> {
    let topic = TOPICS.iter().find(|candidate| candidate.id == value);
    topic.map(|topic| topic.id)
}

fn empty_dim_of(count: usize) -> &'static str {
    if count == 0 {
        return "opacity-50";
    }
    ""
}

fn topic_item_of(item: &'static Topic, count: usize, pressed: Option<&'static str>) -> Element {
    let is_pressed = is_pressed_on(pressed, "topic-", item.id);
    let pressed_look = pressed_quiet_of(is_pressed);
    let class = cn(&[ITEM, pressed_look]);
    let dim = empty_dim_of(count);
    let count_class = cn(&["text-muted-foreground", dim]);
    let value = count as f64;
    rsx! {
        ToggleGroupItem { key: "{item.id}", value: item.id, class,
            "{item.label}"
            MotionNumber { value, class: count_class }
        }
    }
}

/// The topics, one pressed at a time, each with the count of questions the search leaves in it.
#[component]
pub fn TopicChips(
    topic: &'static str,
    counts: Vec<usize>,
    pressed: Option<&'static str>,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let pressed_values = vec![topic.to_string()];
    let change_topic = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let Some(picked) = topic_of(next) else {
            return;
        };
        on_pick.call(picked);
    };
    let items = TOPICS.iter().zip(counts);
    rsx! {
        div { class: "relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0",
            ToggleGroup {
                aria_label: "Topics",
                value: pressed_values,
                on_value_change: change_topic,
                travel: true,
                size: ToggleSize::Sm,
                indicator_class: THUMB,
                class: "bg-foreground/[0.05] rounded-lg p-0.5",
                for (item, count) in items {
                    {topic_item_of(item, count, pressed)}
                }
            }
        }
    }
}
