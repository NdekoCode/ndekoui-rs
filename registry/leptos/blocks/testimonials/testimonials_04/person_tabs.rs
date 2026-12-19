use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::tabs::{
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

fn person_tab_of(
    (index, story): (usize, &'static Story),
    active_id: Signal<&'static str>,
    tab_id_base: StoredValue<String>,
    panel_id: StoredValue<String>,
) -> impl IntoView {
    let person = &story.person;
    let label = format!("{}, {}", person.name, person.company);
    let tab_id = tab_id_base.with_value(|base| tab_id_of(base, story.id));
    let fill_class = move || {
        let active_index = index_of(active_id.get());
        let progress = progress_of(index, active_index);
        let look = fill_class_of(progress);
        cn(&[FILL, look])
    };
    view! {
        <TabsTabPrimitive
            value=story.id
            id=tab_id
            class=TAB
            attr:aria-controls=panel_id.get_value()
            attr:aria-label=label
        >
            <span class="flex min-w-0 items-center gap-2">
                <Avatar seed=person.name class="size-6" />
                <span class=NAME>{person.name}</span>
            </span>
            <span class="bg-foreground/10 relative h-0.5 overflow-hidden rounded-full">
                <span class=fill_class />
            </span>
        </TabsTabPrimitive>
    }
}

/// A tab per customer, with a bar under each that is full for the stories already shown.
#[component]
pub fn PersonTabs(
    #[prop(into)] active_id: Signal<&'static str>,
    tab_id_base: String,
    panel_id: String,
    #[prop(into)] on_pick: Callback<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let tab_id_base = StoredValue::new(tab_id_base);
    let panel_id = StoredValue::new(panel_id);
    let value = Signal::derive(move || active_id.get().to_string());
    let pick_tab = move |value: String| {
        if is_story_id(&value) {
            on_pick.run(value);
        }
    };
    let tabs = move || {
        let tabs = STORIES
            .iter()
            .enumerate()
            .map(|entry| person_tab_of(entry, active_id, tab_id_base, panel_id));
        tabs.collect_view()
    };
    view! {
        <TabsPrimitive value=value on_value_change=pick_tab class=class>
            <TabsListPrimitive
                activate_on_focus=true
                attr:aria-label="Choose a customer"
                class="grid grid-cols-4 gap-2"
            >
                {tabs}
            </TabsListPrimitive>
        </TabsPrimitive>
    }
}

pub fn tab_id_of(base: &str, story_id: &str) -> String {
    format!("{base}-tab-{story_id}")
}
