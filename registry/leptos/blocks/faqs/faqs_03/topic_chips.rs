use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn topic_item_of(
    item: &'static Topic,
    index: usize,
    counts: Signal<Vec<usize>>,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView + use<> {
    let count = Memo::new(move |_| counts.with(|counts| counts[index]));
    let value = Signal::derive(move || count.get() as f64);
    let class = Signal::derive(move || {
        let is_pressed = is_pressed_on(pressed.get(), "topic-", item.id);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[ITEM, pressed_look])
    });
    let count_class = Signal::derive(move || {
        let dim = empty_dim_of(count.get());
        cn(&["text-muted-foreground", dim])
    });
    view! {
        <ToggleGroupItem value=item.id class=class>
            {item.label}
            <MotionNumber value=value class=count_class />
        </ToggleGroupItem>
    }
}

/// The topics, one pressed at a time, each with the count of questions the search leaves in it.
#[component]
pub fn TopicChips(
    #[prop(into)] topic: Signal<&'static str>,
    #[prop(into)] counts: Signal<Vec<usize>>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let pressed_values = Signal::derive(move || {
        let key = topic.get();
        vec![key.to_string()]
    });
    let change_topic = move |next_values: Vec<String>| {
        let Some(next) = next_values.first() else {
            return;
        };
        let Some(picked) = topic_of(next) else {
            return;
        };
        on_pick.run(picked);
    };
    let items = move || {
        let items = TOPICS.iter().enumerate();
        let views = items.map(|(index, item)| topic_item_of(item, index, counts, pressed));
        views.collect_view()
    };
    view! {
        <div class="relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0">
            <ToggleGroup
                attr:aria-label="Topics"
                value=pressed_values
                on_value_change=change_topic
                travel=true
                size=ToggleSize::Sm
                indicator_class=THUMB
                class="bg-foreground/[0.05] rounded-lg p-0.5"
            >
                {items}
            </ToggleGroup>
        </div>
    }
}
