use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive,
};

use crate::components::ui::avatar::Avatar;

use super::data::{STORIES, Story};

const TAB: &str = "group/tab focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col gap-2.5 rounded-lg px-1 pt-1 pb-0.5 text-start outline-none focus-visible:ring-[3px]";

const NAME: &str = "text-muted-foreground group-hover/tab:text-foreground group-data-active/tab:text-foreground hidden truncate text-[13px] font-medium transition-colors duration-150 @xl:block";

const FILL: &str = "absolute inset-0 origin-left rounded-full transition-[scale,background-color] duration-300 ease-(--ease-out-strong)";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    Past,
    Current,
    Ahead,
}

fn progress_of(index: usize, active_index: usize) -> Progress {
    if index == active_index {
        return Progress::Current;
    }
    if index < active_index {
        return Progress::Past;
    }
    Progress::Ahead
}

fn fill_class_of(progress: Progress) -> &'static str {
    match progress {
        Progress::Past => "scale-x-100 bg-foreground/30",
        Progress::Current => "scale-x-100 bg-primary",
        Progress::Ahead => "scale-x-0 bg-foreground/30",
    }
}

fn is_story_id(value: &str) -> bool {
    STORIES.iter().any(|story| story.id == value)
}

fn index_of(story_id: &str) -> usize {
    let found = STORIES.iter().position(|story| story.id == story_id);
    found.unwrap_or_default()
}

fn tab_label_of(story: &Story) -> String {
    let person = &story.person;
    format!("{}, {}", person.name, person.company)
}

fn bar_class_of(index: usize, active_index: usize) -> String {
    let progress = progress_of(index, active_index);
    let look = fill_class_of(progress);
    cn(&[FILL, look])
}

/// A tab per customer, with a bar under each that is full for the stories already shown.
#[component]
pub fn PersonTabs(
    active_id: &'static str,
    tab_id_base: String,
    panel_id: String,
    on_pick: EventHandler<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let active_index = index_of(active_id);
    let pick_tab = move |value: String| {
        if is_story_id(&value) {
            on_pick.call(value);
        }
    };
    rsx! {
        TabsPrimitive { value: active_id, on_value_change: pick_tab, class,
            TabsListPrimitive {
                activate_on_focus: true,
                aria_label: "Choose a customer",
                class: "grid grid-cols-4 gap-2",
                for (index, story) in STORIES.iter().enumerate() {
                    TabsTabPrimitive {
                        key: "{story.id}",
                        value: story.id,
                        id: tab_id_of(&tab_id_base, story.id),
                        aria_controls: "{panel_id}",
                        aria_label: tab_label_of(story),
                        class: TAB,
                        span { class: "flex min-w-0 items-center gap-2",
                            Avatar { seed: story.person.name, class: "size-6" }
                            span { class: NAME, "{story.person.name}" }
                        }
                        span { class: "bg-foreground/10 relative h-0.5 overflow-hidden rounded-full",
                            span { class: bar_class_of(index, active_index) }
                        }
                    }
                }
            }
        }
    }
}

pub fn tab_id_of(base: &str, story_id: &str) -> String {
    format!("{base}-tab-{story_id}")
}
